//! The pictures of /goods, served by this site. Coupang's image links
//! (`ads-partners.coupang.com`) are blocked by ad blockers, and they redirect
//! to the full-size original, often over 1 MB. The refresh fetches a new
//! product's picture once, scales it to `SIDE` pixels as a JPEG and keeps it
//! in object storage, where `/api/media/meme-thumbs/goods/{id}.jpg` serves it
//! with the public art's 30-day cache (`routes/media/objects.rs`).
//!
//! shortcut: pictures of products no longer listed stay in storage (a few
//! dozen KB each); delete them by prefix if the list ever grows large.

use std::io::Cursor;
use std::time::Duration;

use axum::body::Bytes;
use axum::http::header::LOCATION;
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{ImageReader, Limits, RgbImage};

use crate::AppState;
use crate::coupang::{Product, is_coupang_image};
use crate::outbound::Outbound;

const BUCKET: &str = "meme-thumbs";
/// The longest side: a card is at most 290 CSS pixels wide.
const SIDE: u32 = 400;
const QUALITY: u8 = 80;
const TIMEOUT: Duration = Duration::from_secs(20);
const LIMIT: usize = 8 * 1024 * 1024;
/// Decoding bound: the server has 256 MB.
const MAX_ALLOC: u64 = 64 * 1024 * 1024;
/// The link, then the CDN it redirects to.
const HOPS: usize = 2;

/// Where the pages find product `id`'s picture.
pub fn path(id: i64) -> String {
    format!("/api/media/{BUCKET}/goods/{id}.jpg")
}

/// Makes and keeps `product`'s picture; whether it is there now.
pub async fn store(state: &AppState, product: &Product) -> bool {
    let Some(original) = fetch(&state.outbound, &product.image).await else {
        tracing::warn!(product = product.id, "goods picture fetch failed");
        return false;
    };
    let jpeg = match tokio::task::spawn_blocking(move || scale(&original)).await {
        Ok(Ok(jpeg)) => jpeg,
        Ok(Err(error)) => {
            tracing::warn!(%error, product = product.id, "goods picture unreadable");
            return false;
        }
        Err(_) => return false,
    };
    let name = format!("goods/{}.jpg", product.id);
    match state
        .storage
        .put(BUCKET, &name, Bytes::from(jpeg), Some("image/jpeg"))
        .await
    {
        Ok(()) => true,
        Err(error) => {
            tracing::warn!(?error, product = product.id, "goods picture not stored");
            false
        }
    }
}

/// The picture's bytes, following Coupang's redirect to its own hosts only.
async fn fetch(outbound: &Outbound, image: &str) -> Option<Vec<u8>> {
    let mut url = url::Url::parse(image).ok()?;
    for _ in 0..HOPS {
        if !is_coupang_image(url.as_str()) {
            return None;
        }
        let (status, headers, body) = outbound.get_read(&url, &[], TIMEOUT, LIMIT).await.ok()?;
        if status.is_success() {
            return Some(body);
        }
        if !status.is_redirection() {
            return None;
        }
        url = url.join(headers.get(LOCATION)?.to_str().ok()?).ok()?;
    }
    None
}

/// At most `SIDE` pixels on its longest side (never enlarged), as a JPEG;
/// JPEG has no transparency, so transparent pixels become white.
fn scale(original: &[u8]) -> Result<Vec<u8>, image::ImageError> {
    let mut reader = ImageReader::new(Cursor::new(original)).with_guessed_format()?;
    let mut limits = Limits::default();
    limits.max_alloc = Some(MAX_ALLOC);
    reader.limits(limits);
    let picture = reader.decode()?;
    let picture = if picture.width() > SIDE || picture.height() > SIDE {
        picture.resize(SIDE, SIDE, FilterType::Triangle)
    } else {
        picture
    };
    let rgba = picture.to_rgba8();
    let white = |channel: u8, alpha: u8| {
        let (channel, alpha) = (u16::from(channel), u16::from(alpha));
        ((channel * alpha + 255 * (255 - alpha)) / 255) as u8
    };
    let rgb = RgbImage::from_fn(rgba.width(), rgba.height(), |x, y| {
        let [r, g, b, a] = rgba.get_pixel(x, y).0;
        image::Rgb([white(r, a), white(g, a), white(b, a)])
    });
    let mut jpeg = Vec::new();
    JpegEncoder::new_with_quality(&mut jpeg, QUALITY).encode_image(&rgb)?;
    Ok(jpeg)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{GenericImageView, ImageFormat, Rgba, RgbaImage};

    fn png(width: u32, height: u32) -> Vec<u8> {
        // Left half red and opaque, right half transparent.
        let picture = RgbaImage::from_fn(width, height, |x, _| {
            if x < width / 2 {
                Rgba([200, 0, 0, 255])
            } else {
                Rgba([0, 0, 0, 0])
            }
        });
        let mut bytes = Vec::new();
        picture
            .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
            .unwrap();
        bytes
    }

    #[test]
    fn a_large_picture_is_scaled_down_to_a_jpeg_on_white() {
        let jpeg = scale(&png(1000, 600)).unwrap();
        let picture = image::load_from_memory_with_format(&jpeg, ImageFormat::Jpeg).unwrap();
        assert_eq!(picture.dimensions(), (400, 240));
        let [r, g, b, _] = picture.get_pixel(390, 120).0;
        assert!(
            r > 240 && g > 240 && b > 240,
            "transparent became {r},{g},{b}"
        );
        let [r, g, _, _] = picture.get_pixel(10, 120).0;
        assert!(r > 150 && g < 60);
        assert!(jpeg.len() < 60_000);
    }

    #[test]
    fn a_small_picture_is_not_enlarged_and_junk_is_refused() {
        let picture =
            image::load_from_memory_with_format(&scale(&png(120, 80)).unwrap(), ImageFormat::Jpeg)
                .unwrap();
        assert_eq!(picture.dimensions(), (120, 80));
        assert!(scale(b"<html>not a picture</html>").is_err());
    }

    #[test]
    fn the_path_is_the_public_art_the_media_route_serves() {
        assert_eq!(path(42), "/api/media/meme-thumbs/goods/42.jpg");
    }
}
