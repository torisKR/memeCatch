//! Shared catalog publication check for administrator actions and browser plans.

use sqlx::{AssertSqlSafe, PgConnection};

use crate::pages::content_depth::{
    DEPTH_COLUMNS, RowDepthInput, content_depth, has_two_sources, has_verified_video,
    is_publishable,
};

const REFUSAL: &str = "공개 조건 미달: ";

pub(super) fn message(error: &sqlx::Error) -> Option<&str> {
    match error {
        sqlx::Error::Protocol(message) if message.starts_with(REFUSAL) => Some(message),
        _ => None,
    }
}

pub(super) async fn refusal(tx: &mut PgConnection, id: &str) -> sqlx::Result<Option<String>> {
    let sql =
        format!("select {DEPTH_COLUMNS} from public.memes m where m.id = $1::uuid for update");
    let row = sqlx::query(AssertSqlSafe(sql))
        .bind(id)
        .fetch_one(tx)
        .await?;
    let fields = RowDepthInput::read(&row)?;
    let input = fields.input();
    if is_publishable(&input) {
        return Ok(None);
    }
    let mut reasons = Vec::new();
    if !has_verified_video(input.contents) {
        reasons.push("영상 없음".to_owned());
    }
    if !has_two_sources(input.sources) {
        reasons.push("출처 2곳 미만".to_owned());
    }
    let depth = content_depth(&input);
    if !depth.is_indexable() {
        reasons.push(format!(
            "설명 부족(산문 {}자·점수 {})",
            depth.prose_chars, depth.score
        ));
    }
    Ok(Some(format!("{REFUSAL}{}", reasons.join(" / "))))
}

pub(super) async fn check_public_catalog(tx: &mut PgConnection, id: &str) -> sqlx::Result<()> {
    let public: bool = sqlx::query_scalar(
        "select exists (select 1 from public.memes where id = $1::uuid           and moderation_status in ('approved', 'limited') and origin_kind is distinct from 'house_original')",
    ).bind(id).fetch_one(&mut *tx).await?;
    if public && let Some(reason) = refusal(tx, id).await? {
        return Err(sqlx::Error::Protocol(reason));
    }
    Ok(())
}
