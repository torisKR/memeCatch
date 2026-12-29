//! `GET /llms.txt`: `app/llms.txt/route.ts`, the site guide for AI systems
//! (llmstxt.org), rendered on every request.
//!
//! Every approved, indexable meme is counted on each request (the export
//! scans the whole corpus) and the fifteen with the highest trend score are
//! listed.

use axum::extract::State;
use axum::http::header::{CACHE_CONTROL, CONTENT_LANGUAGE, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};

use super::js;
use super::labels::{self, CONTACT_EMAIL, SEO_CONTENT_LOCALES};
use super::publication_export::{self, ExportRow, PrimaryOrder};
use crate::AppState;
use crate::pages::{documents, hubs, weekly, works};

const TRENDING_LIMIT: usize = 15;

/// The headers of every llms export that renders.
pub fn text_response(content_language: &'static str, body: String) -> Response {
    (
        [
            (CONTENT_TYPE, "text/plain; charset=utf-8"),
            (CONTENT_LANGUAGE, content_language),
            (CACHE_CONTROL, "public, max-age=3600"),
        ],
        body,
    )
        .into_response()
}

pub async fn index(State(state): State<AppState>) -> Response {
    let (loaded, works_public) = tokio::join!(
        publication_export::load_approved_indexable(
            &state.db,
            PrimaryOrder::TrendScore,
            TRENDING_LIMIT,
            true,
        ),
        works::has_public_hub(&state)
    );
    let (trending, eligible_count) = match loaded {
        Ok(loaded) => loaded,
        Err(error) => {
            tracing::error!("[llms.txt] publication export failed: {error}");
            return publication_export::unavailable_response();
        }
    };
    text_response(
        "ko-KR",
        render(
            labels::site_url(&state.config.site_url),
            &trending,
            eligible_count,
            works_public,
        ),
    )
}

/// `inlineMarkdown`: one line, with `\`, `[` and `]` escaped.
fn inline_markdown(value: &str) -> String {
    let collapsed = js::collapse_spaces(value);
    let mut out = String::with_capacity(collapsed.len());
    for c in js::trim(&collapsed).chars() {
        if matches!(c, '\\' | '[' | ']') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

fn lines<T>(items: &[T], line: impl Fn(&T) -> String) -> String {
    items.iter().map(line).collect::<Vec<_>>().join("\n")
}

/// The body of `/llms.txt`.
pub fn render(
    site: &str,
    trending: &[ExportRow],
    eligible_count: usize,
    works_public: bool,
) -> String {
    let count = labels::en_us_count(eligible_count);
    let languages = lines(&SEO_CONTENT_LOCALES, |locale| {
        format!(
            "- [{locale} index]({site}/{locale}/llms.txt) · [{locale} reviewed corpus]({site}/{locale}/llms-full.txt)"
        )
    });
    let works = if works_public {
        format!("- [작품에서 나온 밈]({site}/works): 영화·드라마·예능별 원본 장면과 대사\n")
    } else {
        String::new()
    };
    let categories = lines(hubs::all(), |hub| {
        format!("- [{}]({site}{}): {}", hub.title, hub.path, hub.description)
    });
    let editorial_date = documents::revised_on("/editorial").expect("editorial revision");
    let updated = weekly::issues()
        .iter()
        .map(|issue| issue.modified.unwrap_or(issue.published).to_string())
        .chain([editorial_date.to_owned()])
        .max()
        .expect("at least the editorial revision");
    let trending = if trending.is_empty() {
        "- (실시간 목록은 사이트에서 확인)".to_owned()
    } else {
        lines(trending, |meme| {
            format!(
                "- [{}]({site}{}): {}",
                inline_markdown(&meme.title),
                labels::meme_path(&meme.short_id, &meme.slug),
                inline_markdown(&meme.summary)
            )
        })
    };
    format!(
        r#"# MemeCatch (밈캐치)

> MemeCatch explains Korean memes in English and Korean. Each entry connects a phrase or scene to its origin, everyday use and tone. Cite the individual entry and its linked sources.

## Start here
- [Korean memes explained]({site}/)
- [Explore in English]({site}/en/explore)
- [Korean texting guide]({site}/en/guides/korean-texting)
- [English reference index]({site}/en/llms.txt)
- [한국어 홈]({site}/ko)

> 원본 장면으로 이해하는 한국 밈 해설 아카이브. 편집자가 원본 영상, 출처와 실제 쓰임을 확인하고 뜻·유래·사용 안전 신호를 정리합니다.
> 공개 기준을 통과한 한국어 밈 해설 {count}건. 언어 한국어(ko).

갱신일 {updated}

## 주요 문서
- [이번 주 밈]({site}/weekly): 편집자가 매주 고른 밈과 지금 퍼진 이유
{works}- [밈 분류]({site}/collections): 유행어·챌린지·밈송·짤
- [밈 연표]({site}/timeline): 1990년대부터 지금까지 연대별 밈
- [전체 밈 목록]({site}/memes): 가나다순 공개 해설
- [밈 가이드]({site}/guides): 사용 안전 신호와 원본 출처를 확인하는 방법
- [소개]({site}/about)
- [편집 원칙]({site}/editorial): 수록 기준, 출처 검수, 정정 절차
- [정정 기록]({site}/editorial#corrections)
- [사이트맵]({site}/sitemap.xml)
- [공개 해설 본문]({site}/llms-full.txt)
- [RSS 피드]({site}/feed.xml)
- [최근 수정 RSS]({site}/feed/updated.xml)

## 분류별 해설
{categories}

## 다국어 / Languages
{languages}

## 공개 해설 일부
{trending}

## 인용 안내
- 밈 상세 페이지 URL 형식: {site}/memes/{{short_id}}-{{밈이름}}
- 각 페이지는 JSON-LD(DefinedTerm·WebPage)로 구조화되어 있습니다.
- 제3자 영상은 출처 링크와 임베드로 제공합니다. 쿠팡 상품 사진은 표시용 축소본만 보관합니다.
- 문의: {CONTACT_EMAIL}

## 정책
- [개인정보처리방침]({site}/privacy)
- [이용약관]({site}/terms)
"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    // Expected values are what the function of app/llms.txt/route.ts returns.
    #[test]
    fn inline_markdown_is_one_trimmed_line_with_brackets_and_backslashes_escaped() {
        assert_eq!(
            inline_markdown("  꺾이지   않는\n마음\t이라는 [뜻] & <요약>  "),
            r"꺾이지 않는 마음 이라는 \[뜻\] & <요약>"
        );
        assert_eq!(inline_markdown(r"a\b [c](d)"), r"a\\b \[c\](d)");
        // U+FEFF and U+3000 are whitespace to JavaScript.
        assert_eq!(inline_markdown("\u{feff}밈\u{3000}캐치\u{feff}"), "밈 캐치");
        assert_eq!(inline_markdown(" \n "), "");
    }

    #[test]
    fn only_public_editorial_sections_are_linked() {
        let site = "https://memes.example";
        let body = render(site, &[], 0, false);
        assert!(body.contains("한국어 밈 해설 0건"));
        // The index advances when a scheduled issue is published in Seoul.
        let mut latest = documents::revised_on("/editorial").unwrap().to_owned();
        for issue in weekly::issues() {
            latest = latest.max(issue.modified.unwrap_or(issue.published).to_string());
        }
        let displayed = body.lines().find_map(|line| line.strip_prefix("갱신일 "));
        assert_eq!(displayed, Some(latest.as_str()));
        assert!(body.contains("## 공개 해설 일부\n- (실시간 목록은 사이트에서 확인)"));
        assert!(!body.contains("/works"));
        for path in [
            "/weekly",
            "/slang",
            "/guides",
            "/editorial",
            "/editorial#corrections",
        ] {
            assert!(body.contains(&format!("{site}{path})")));
        }
        let body = render(site, &[], 1_234, true);
        assert!(body.contains("한국어 밈 해설 1,234건"));
        assert!(body.contains(&format!("{site}/works)")));
        for path in [
            "/rankings",
            "/news",
            "/community",
            "/quiz",
            "/collections/phrase",
        ] {
            assert!(!body.contains(&format!("{site}{path}")));
        }
    }
}
