//! `GET /api/cron/goods-refresh`: searches Coupang for each 밈 상품 meme and
//! replaces its kept products (`crate::goods::refresh`), then lets /goods
//! and the meme pages read the new rows.

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::Response;

use crate::AppState;
use crate::auth::{AuthRejection, CronAuthorized};
use crate::routes::request;

pub async fn run(
    guard: Result<CronAuthorized, AuthRejection>,
    State(state): State<AppState>,
) -> Response {
    if guard.is_err() {
        return request::json(
            StatusCode::UNAUTHORIZED,
            r#"{"ok":false,"error":"unauthorized"}"#,
        );
    }
    let Some(report) = crate::goods::refresh(&state).await else {
        return request::json(
            StatusCode::SERVICE_UNAVAILABLE,
            r#"{"ok":false,"error":"coupang_not_configured"}"#,
        );
    };
    state.pages.freshness.expire();
    request::json(
        StatusCode::OK,
        format!(
            r#"{{"ok":true,"updated":{},"limited":{}}}"#,
            report.updated, report.limited
        ),
    )
}
