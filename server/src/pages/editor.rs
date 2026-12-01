use maud::{Markup, html};

use super::dates;

pub const NAME: &str = "토리스";
pub const URL: &str = "/about#editor";
pub const GITHUB: &str = "https://github.com/toris-dev";
pub const ROLE: &str = "밈캐치 편집자";

pub fn byline(published: Option<&str>, reviewed: Option<&str>) -> Markup {
    let published = published.and_then(|text| dates::parse(text).map(|date| (text, date)));
    let reviewed = reviewed
        .and_then(|text| dates::parse(text).map(|date| (text, date)))
        .filter(|(_, date)| published.is_none_or(|(_, first)| *date >= first));

    html! {
        p class="flex flex-wrap items-center gap-x-3 gap-y-1 text-sm text-muted" {
            span {
                "글·검수 "
                a href=(URL) class="text-accent-text underline underline-offset-2" { (NAME) }
            }
            @if let Some((text, date)) = published {
                span { "처음 공개 " time datetime=(text) { (dates::korean_date(date)) } }
            }
            @if let Some((text, date)) = reviewed {
                span { "내용 검토 " time datetime=(text) { (dates::korean_date(date)) } }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byline_links_the_editor_and_uses_only_available_dates() {
        let html = byline(Some("2026-07-10"), Some("2026-11-25T16:00:00Z")).into_string();
        assert!(html.contains("글·검수"));
        assert!(html.contains(r#"href="/about#editor""#));
        assert!(html.contains(">토리스</a>"));
        assert!(html.contains(r#"처음 공개 <time datetime="2026-07-10">2026년 7월 10일</time>"#));
        assert!(html.contains(
            r#"내용 검토 <time datetime="2026-11-25T16:00:00Z">2026년 11월 26일</time>"#
        ));

        let html = byline(None, None).into_string();
        assert!(html.contains(">토리스</a>"));
        assert!(!html.contains("<time"));
        assert!(
            !byline(Some("2026-07-10"), Some("2026-07-09"))
                .into_string()
                .contains("내용 검토")
        );
    }
}
