//! `GET /slang`: the 유행어·줄임말 hub (02-plan §6.4), drawn by `hubs.rs`.

use axum::extract::{Request, State};
use axum::response::Response;

use super::{hubs, path_and_query};
use crate::AppState;

pub async fn page(State(state): State<AppState>, request: Request) -> Response {
    let hub = hubs::find("phrase").expect("the phrase hub is in collections.json");
    hubs::page(&state, hub, path_and_query(&request)).await
}
