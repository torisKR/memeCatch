//! `GET /news`: retired (02-plan §5.2). Its nine static briefs are not
//! shown any more; the standing tips in `i18n/news.json` move to the guides
//! (L4). The address goes, once and for good, to 「이번 주 밈」.

use axum::response::Response;

pub async fn page() -> Response {
    super::moved("/weekly")
}
