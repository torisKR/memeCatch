//! Coupang Partners Open API: product search and Goldbox (today's deals).
//! Each GET is signed with the account's keys: HMAC-SHA256 over the signed
//! date, method, path and query. Links in the answer carry the site's
//! channel id (`subId`), which Coupang needs to credit the site.

use std::time::Duration;

use axum::http::{HeaderName, HeaderValue, StatusCode, header};
use hmac::{Hmac, KeyInit, Mac};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::Sha256;
use time::OffsetDateTime;

use crate::config::CoupangKeys;
use crate::outbound::Outbound;

const ORIGIN: &str = "https://api-gateway.coupang.com";
const BASE: &str = "/v2/providers/affiliate_open_api/apis/openapi/v1";
const TIMEOUT: Duration = Duration::from_secs(20);
const LIMIT: usize = 1024 * 1024;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// Coupang refused for its call limit: stop calling until the next run.
    Limited,
    Failed,
}

/// A product as the pages show it. `url` is Coupang's tracked link.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Product {
    pub id: i64,
    pub name: String,
    pub price: i64,
    pub image: String,
    pub url: String,
    pub rocket: bool,
    /// This site's copy of `image` (`goods/thumb.rs`), when it was made.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumb: Option<String>,
    /// In today's Goldbox.
    #[serde(default)]
    pub deal: bool,
}

/// `/products/search`: up to ten products and the search page's link.
pub async fn search(
    outbound: &Outbound,
    keys: &CoupangKeys,
    keyword: &str,
) -> Result<(Vec<Product>, Option<String>), Error> {
    let data = get(
        outbound,
        keys,
        "/products/search",
        &[("keyword", keyword), ("limit", "10")],
    )
    .await?;
    let landing = data
        .get("landingUrl")
        .and_then(Value::as_str)
        .filter(|url| url.starts_with("https://"))
        .map(str::to_owned);
    Ok((products(data.get("productData")), landing))
}

/// `/products/goldbox`: today's deals.
pub async fn goldbox(outbound: &Outbound, keys: &CoupangKeys) -> Result<Vec<Product>, Error> {
    let data = get(outbound, keys, "/products/goldbox", &[]).await?;
    Ok(products(Some(&data)))
}

async fn get(
    outbound: &Outbound,
    keys: &CoupangKeys,
    endpoint: &str,
    params: &[(&str, &str)],
) -> Result<Value, Error> {
    let path = format!("{BASE}{endpoint}");
    let query = url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs(
            params
                .iter()
                .copied()
                .chain([("subId", keys.sub_id.as_str())]),
        )
        .finish();
    let url = url::Url::parse(&format!("{ORIGIN}{path}?{query}")).map_err(|_| Error::Failed)?;
    let date = signed_date(OffsetDateTime::now_utc());
    let authorization = authorization(keys, &date, "GET", &path, &query);
    let headers = [
        (
            header::AUTHORIZATION,
            HeaderValue::from_str(&authorization).map_err(|_| Error::Failed)?,
        ),
        (
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/json"),
        ),
    ];
    let (status, _, body) = outbound
        .get_read(
            &url,
            &headers as &[(HeaderName, HeaderValue)],
            TIMEOUT,
            LIMIT,
        )
        .await
        .map_err(|_| Error::Failed)?;
    answer(status, &body)
}

fn answer(status: StatusCode, body: &[u8]) -> Result<Value, Error> {
    let text = String::from_utf8_lossy(body);
    let limited = ["limit", "quota", "too many", "throttl", "초과", "제한"]
        .iter()
        .any(|word| text.to_lowercase().contains(word));
    if status == StatusCode::TOO_MANY_REQUESTS || (status == StatusCode::FORBIDDEN && limited) {
        return Err(Error::Limited);
    }
    if status != StatusCode::OK {
        tracing::warn!(%status, "coupang answered with an error");
        return Err(Error::Failed);
    }
    let reply: Value = serde_json::from_slice(body).map_err(|_| Error::Failed)?;
    if reply.get("rCode").and_then(Value::as_str) != Some("0") {
        return Err(Error::Failed);
    }
    reply.get("data").cloned().ok_or(Error::Failed)
}

/// `yyMMddTHHmmssZ` in UTC.
fn signed_date(now: OffsetDateTime) -> String {
    format!(
        "{:02}{:02}{:02}T{:02}{:02}{:02}Z",
        now.year().rem_euclid(100),
        u8::from(now.month()),
        now.day(),
        now.hour(),
        now.minute(),
        now.second()
    )
}

fn authorization(keys: &CoupangKeys, date: &str, method: &str, path: &str, query: &str) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(keys.secret_key.expose().as_bytes())
        .expect("HMAC accepts a key of any length");
    mac.update(format!("{date}{method}{path}{query}").as_bytes());
    let signature = hex::encode(mac.finalize().into_bytes());
    format!(
        "CEA algorithm=HmacSHA256, access-key={}, signed-date={date}, signature={signature}",
        keys.access_key.expose()
    )
}

/// The rows that read as products; an odd row is skipped, not fatal.
fn products(rows: Option<&Value>) -> Vec<Product> {
    let Some(rows) = rows.and_then(Value::as_array) else {
        return Vec::new();
    };
    rows.iter().filter_map(product).collect()
}

fn product(row: &Value) -> Option<Product> {
    let text = |key: &str| row.get(key).and_then(Value::as_str).map(str::to_owned);
    // Goldbox sends prices as 11940.0, search as 11940.
    let price = row.get("productPrice").and_then(Value::as_f64)?;
    let product = Product {
        id: row.get("productId").and_then(Value::as_i64)?,
        name: text("productName")?.trim().to_owned(),
        price: price as i64,
        image: text("productImage")?,
        url: text("productUrl")?,
        rocket: row
            .get("isRocket")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        thumb: None,
        deal: false,
    };
    let valid = product.price > 0
        && price.fract() == 0.0
        && !product.name.is_empty()
        && is_coupang_image(&product.image)
        && product.url.starts_with("https://link.coupang.com/");
    valid.then_some(product)
}

/// The hosts the CSP's img-src allows (`headers.rs`).
pub(crate) fn is_coupang_image(image: &str) -> bool {
    url::Url::parse(image).is_ok_and(|url| {
        url.scheme() == "https"
            && url.host_str().is_some_and(|host| {
                host.ends_with(".coupang.com") || host.ends_with(".coupangcdn.com")
            })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Secret;
    use serde_json::json;

    fn keys() -> CoupangKeys {
        CoupangKeys {
            access_key: Secret::new("test-access"),
            secret_key: Secret::new("test-secret"),
            sub_id: "catchmeme".to_owned(),
        }
    }

    #[test]
    fn the_signature_is_hmac_sha256_over_date_method_path_and_query() {
        let query = "keyword=%EB%B2%84%ED%84%B0%EB%96%A1&limit=10&subId=catchmeme";
        let header = authorization(
            &keys(),
            "251228T120000Z",
            "GET",
            "/v2/providers/affiliate_open_api/apis/openapi/v1/products/search",
            query,
        );
        // Computed with Python's hmac.digest for the same message.
        assert_eq!(
            header,
            "CEA algorithm=HmacSHA256, access-key=test-access, signed-date=251228T120000Z, \
             signature=02ab3ce6802228363ef29835d1c3ed90e6fea3748c9f568eb7838094bcff3594"
        );
    }

    #[test]
    fn the_signed_date_is_two_digit_year_utc() {
        // 2026-12-28 03:04:05 UTC.
        let now = OffsetDateTime::from_unix_timestamp(1_798_427_045).unwrap();
        assert_eq!(signed_date(now), "261228T030405Z");
    }

    #[test]
    fn rows_become_products_and_odd_rows_are_skipped() {
        let rows = json!([
            {"productId": 1, "productName": " 버터떡 6개 ", "productPrice": 9430, "productImage": "https://ads-partners.coupang.com/i.jpg", "productUrl": "https://link.coupang.com/re/AFF?x=1", "isRocket": true},
            {"productId": 2, "productName": "골드박스", "productPrice": 11940.0, "productImage": "https://ads-partners.coupang.com/j.jpg", "productUrl": "https://link.coupang.com/re/AFF?x=2"},
            {"productId": 3, "productName": "남의 링크", "productPrice": 100, "productImage": "https://a/i.jpg", "productUrl": "https://evil.example/x"},
            {"productId": 4, "productName": "가격 없음", "productImage": "https://ads-partners.coupang.com/k.jpg", "productUrl": "https://link.coupang.com/re/y"},
            {"productId": 5, "productName": "소수 가격", "productPrice": 99.5, "productImage": "https://ads-partners.coupang.com/l.jpg", "productUrl": "https://link.coupang.com/re/z"},
            {"productId": 6, "productName": "남의 그림", "productPrice": 100, "productImage": "https://coupang.com.evil.example/i.jpg", "productUrl": "https://link.coupang.com/re/w"}
        ]);
        let products = products(Some(&rows));
        assert_eq!(products.iter().map(|p| p.id).collect::<Vec<_>>(), [1, 2]);
        assert_eq!(products[0].name, "버터떡 6개");
        assert!(products[0].rocket && !products[1].rocket);
        assert_eq!(products[1].price, 11940);
    }

    #[test]
    fn a_limit_answer_stops_and_a_good_answer_gives_its_data() {
        assert_eq!(
            answer(StatusCode::TOO_MANY_REQUESTS, b"{}"),
            Err(Error::Limited)
        );
        assert_eq!(
            answer(StatusCode::FORBIDDEN, "호출 한도 초과".as_bytes()),
            Err(Error::Limited)
        );
        assert_eq!(answer(StatusCode::FORBIDDEN, b"denied"), Err(Error::Failed));
        assert_eq!(
            answer(StatusCode::OK, br#"{"rCode":"1"}"#),
            Err(Error::Failed)
        );
        assert_eq!(
            answer(StatusCode::OK, br#"{"rCode":"0","data":{"a":1}}"#),
            Ok(json!({"a": 1}))
        );
    }
}
