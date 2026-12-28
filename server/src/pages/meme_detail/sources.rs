//! The provenance of the meme page (02 §6.2): the one numbered list of
//! sources, and the editorial block — who wrote and checked the document,
//! when, its corrections, and `components/meme-contribute.tsx` (the folded
//! form that sends a source or an example for review, which
//! `ui/contribute.js` posts to `POST /api/memes/contribution`).

use maud::{Markup, html};
use sqlx::Row;
use time::{OffsetDateTime, UtcOffset};
use url::Url;

use super::MemeDocument;
use crate::db::{Db, DbIdentity, IdentityOptions};
use crate::pages::content_depth::{
    SourceRow, is_public_display_source, public_source_url, source_document_key,
};
use crate::pages::dates;
use crate::pages::documents::editorial::{correction_anchor, corrections_for};
use crate::pages::kit::{self, Icon};
use crate::pages::{editor, weekly};
use crate::routes::public::js;
use crate::routes::public::meme_delivery::{source_platform, url_key};

// DEFINITE_YEAR_PRECISIONS in lib/labels.ts.
const DEFINITE_YEAR_PRECISIONS: [&str; 2] = ["exact", "year"];
/// `ORIGIN_KIND.house_original.user`.
pub const HOUSE_ORIGINAL_LABEL: &str = "밈캐치 자체 제작";
const INPUT: &str = "w-full rounded-xl border border-border bg-surface p-3 text-base placeholder:text-muted focus:border-signal-cyan focus:outline-none focus:ring-4 focus:ring-signal-cyan/20";
const KIND_SELECTED: &str = "border-signal-cyan bg-surface font-semibold text-foreground";
const KIND_IDLE: &str = "border-border text-muted";

/// `sourceLinksWithContent(entries)` then the `unavailableUrls` filter of
/// `resolveMemeDelivery`: the public entries with a valid link, normalized,
/// once per document, minus the links of media that is gone. The caller
/// passes nothing when the reviewed-media lookup failed.
pub fn source_links(
    entries: impl IntoIterator<Item = SourceRow>,
    unavailable: &std::collections::HashSet<String>,
) -> Vec<SourceRow> {
    let mut seen = std::collections::HashSet::new();
    entries
        .into_iter()
        .filter(is_public_display_source)
        .filter_map(|source| {
            let url = public_source_url(source.source_url.as_deref())?;
            let key = source_document_key(&url).into_owned();
            seen.insert(key).then_some(SourceRow {
                source_url: Some(url),
                ..source
            })
        })
        .filter(|source| {
            url_key(source.source_url.as_deref()).is_none_or(|key| !unavailable.contains(&key))
        })
        .collect()
}

/// The year a meme appeared, when it was checked. A guessed year mixes the
/// year of the work with the year of the trend, so it is not shown.
pub fn definite_year(year: Option<i32>, precision: &str) -> Option<i32> {
    year.filter(|_| DEFINITE_YEAR_PRECISIONS.contains(&precision))
}

pub fn origin_year_label(year: Option<i32>, precision: &str) -> Option<String> {
    definite_year(year, precision).map(|year| format!("{year}년생 밈"))
}

/// The host of a link without `www.`: what a source is called when no
/// publisher is stored (never a platform word such as "Web").
pub fn domain(url: &str) -> Option<String> {
    let host = Url::parse(url).ok()?.host_str()?.to_lowercase();
    Some(host.strip_prefix("www.").unwrap_or(&host).to_owned())
}

fn clean(value: &Option<String>) -> Option<&str> {
    value
        .as_deref()
        .map(js::trim)
        .filter(|text| !text.is_empty())
}

pub(super) fn bare_youtube_title(title: &str, domain: &str) -> bool {
    title.eq_ignore_ascii_case(domain)
        || ["youtube.com", "www.youtube.com", "youtu.be"]
            .iter()
            .any(|host| title.eq_ignore_ascii_case(host))
}

/// `2026.03.04`, in Seoul: the day a source was collected.
fn dotted_date(at: OffsetDateTime) -> String {
    let day = at.to_offset(UtcOffset::from_hms(9, 0, 0).unwrap_or(UtcOffset::UTC));
    format!(
        "{}.{:02}.{:02}",
        day.year(),
        u8::from(day.month()),
        day.day()
    )
}

/// One entry of the list: link, title, publisher, when it was collected.
pub struct Cited<'a> {
    pub url: &'a str,
    pub title: String,
    pub publisher: String,
    pub captured: Option<&'a str>,
}

/// The sources as the list shows them: `sources` is `delivery.publicSources`
/// (public, valid, once per document). The title falls back to the domain,
/// the publisher is the stored creator, else the domain.
pub fn cited(sources: &[SourceRow], now: OffsetDateTime) -> Vec<Cited<'_>> {
    cited_with(sources, now, &crate::pages::video_audit::AUDIT)
}

fn cited_with<'a>(
    sources: &'a [SourceRow],
    now: OffsetDateTime,
    audit: &crate::pages::video_audit::Audit,
) -> Vec<Cited<'a>> {
    sources
        .iter()
        .filter_map(|source| {
            let url = source.source_url.as_deref()?;
            let domain = domain(url)?;
            let stored_title = clean(&source.title);
            let video = crate::pages::video_audit::url_id(url);
            let metadata = video.as_deref().and_then(|id| audit.details(id));
            let bare = |title: &str| bare_youtube_title(title, &domain);
            let title = stored_title
                .filter(|title| metadata.is_none() || !bare(title))
                .or_else(|| metadata.map(|details| details.title.as_str()))
                .unwrap_or(&domain)
                .to_owned();
            let publisher = clean(&source.creator_name)
                .filter(|name| metadata.is_none() || !bare(name))
                .or_else(|| metadata.map(|details| details.channel.as_str()))
                .unwrap_or(&domain)
                .to_owned();
            Some(Cited {
                url,
                title,
                publisher,
                captured: dates::evidence_timestamp(source.captured_at.as_deref(), now),
            })
        })
        .collect()
}

/// The one list of sources (02 §6.2 "출처"): numbered, each with its title,
/// publisher and when it was collected. Nothing without a source.
pub fn list(meme: &MemeDocument, sources: &[SourceRow], now: OffsetDateTime) -> Markup {
    let items = cited(sources, now);
    let revision = super::revisions::get(meme).filter(|r| r.reference.is_some());
    if items.is_empty() {
        return html! {};
    }
    html! {
        section aria-labelledby="meme-sources" data-detail-order="sources" {
            h2 id="meme-sources" class="text-lg font-bold [word-break:keep-all]" { (kit::lead(Icon::Link, "출처")) }
            @if let Some(reference) = revision.and_then(|r| r.reference.as_ref()) {
                div class="mt-3" data-review-reference {
                    a href=(reference.href) class="font-semibold text-accent-text underline underline-offset-4" target="_blank" rel="noopener noreferrer" {
                        (reference.title) " ↗"
                    }
                    p class="mt-1 text-sm text-muted" { (reference.publisher) " · 맥락 확인 자료" }
                }
            }
            ol class="mt-2 divide-y divide-border" {
                @for (index, item) in items.iter().enumerate() {
                    li class="flex gap-3 py-2" {
                        span aria-hidden="true" class="stat-mono shrink-0 pt-3 text-xs text-muted" { (format!("{:02}", index + 1)) }
                        div class="min-w-0 flex-1" data-track="meme_source_opened" data-track-short-id=(meme.short_id) data-track-platform=(source_platform(None, Some(item.url)).unwrap_or("other")) {
                            @if revision.is_some_and(|r| r.archive_source && r.source == item.url) {
                                p class="mt-2 font-medium" { (item.title) }
                                p class="text-sm text-muted" data-archived-clip { "처음 수집한 쇼츠 · 2026년 12월 27일에 공개 정보를 다시 확인할 수 없어 링크를 뺐습니다." }
                            } @else if meme.is_house_original() && item.url.ends_with(&meme.path()) {
                                p class="mt-2 font-medium" { "밈캐치 제작 카드 · 문구와 그림은 이 글에서 확인할 수 있어요." }
                            } @else {
                                a href=(item.url) target="_blank" rel="noopener noreferrer" class="inline-flex min-h-11 items-center gap-1 font-medium underline decoration-border underline-offset-2 [overflow-wrap:anywhere] hover:decoration-accent" {
                                    (item.title)
                                    span aria-hidden="true" class="text-xs" { "↗" }
                                }
                            }
                            // Both fall back to the domain when nothing names the source: say it once.
                            @let publisher = (item.publisher != item.title).then_some(item.publisher.as_str());
                            @let captured = item.captured.and_then(|text| dates::parse(text).map(|at| (text, at)));
                            @if publisher.is_some() || captured.is_some() {
                                p class="flex flex-wrap items-center gap-x-2 text-sm text-muted" {
                                    @if let Some(publisher) = publisher {
                                        span { (publisher) }
                                    }
                                    @if let Some((text, at)) = captured {
                                        @if publisher.is_some() { span aria-hidden="true" { "·" } }
                                        span { "수집 " time datetime=(text) { (dotted_date(at)) } }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// A row of `get_meme_contributors`.
pub struct Contributor {
    pub nickname: String,
    pub source_count: i64,
    pub example_count: i64,
}

/// `getMemeContributors`: an empty list when the read fails.
pub async fn contributors(db: &Db, meme_id: &str) -> Vec<Contributor> {
    let id = meme_id.to_owned();
    let rows = db
        .with_identity(&DbIdentity::anon(), IdentityOptions::default(), |tx| {
            Box::pin(async move {
                sqlx::query(
                    "select nickname, source_count::bigint as source_count, \
                            example_count::bigint as example_count \
                       from public.get_meme_contributors($1::uuid)",
                )
                .bind(id)
                .fetch_all(tx)
                .await
            })
        })
        .await;
    let Ok(rows) = rows else {
        return Vec::new();
    };
    rows.iter()
        .filter_map(|row| {
            let nickname: Option<String> = row.try_get("nickname").ok()?;
            let count = |name: &str| {
                row.try_get::<Option<i64>, _>(name)
                    .ok()
                    .flatten()
                    .unwrap_or(0)
            };
            nickname
                .filter(|name| !name.is_empty())
                .map(|nickname| Contributor {
                    nickname,
                    source_count: count("source_count"),
                    example_count: count("example_count"),
                })
        })
        .collect()
}

fn contribution_label(contributor: &Contributor) -> String {
    let mut parts = Vec::new();
    if contributor.source_count > 0 {
        parts.push(format!("출처 {}", contributor.source_count));
    }
    if contributor.example_count > 0 {
        parts.push(format!("예문 {}", contributor.example_count));
    }
    parts.join("·")
}

/// What the editorial block shows besides the row.
pub struct Editorial<'a> {
    pub meme: &'a MemeDocument,
    /// The content review date (02 §4.8), already checked against `published_at`.
    pub reviewed: Option<&'a str>,
    pub contributors: &'a [Contributor],
    /// `flags.submissionsOpen`.
    pub submissions_open: bool,
}

/// The editorial block (02 §6.2 "편집 정보"): the byline with the first
/// publication and content review dates, the corrections of this document
/// (only when there are some), where to report a mistake, who helped, and
/// the folded contribution form.
pub fn editorial(view: &Editorial<'_>) -> Markup {
    let meme = view.meme;
    let corrections = corrections_for(&meme.short_id);
    let (report_href, report_label) = if meme.is_house_original() {
        (
            format!("/submit?name={}", js::encode_uri_component(&meme.title)),
            "무단 사용 알리기",
        )
    } else {
        ("/contact".to_owned(), "틀린 곳 알리기")
    };
    html! {
        section aria-labelledby="meme-editorial" data-detail-order="editorial" class="space-y-3 rounded-2xl border border-border bg-surface p-5" {
            h2 id="meme-editorial" class="text-lg font-bold [word-break:keep-all]" { (kit::lead(Icon::PenLine, "편집 정보")) }
            (editor::byline(meme.published_at.as_deref(), view.reviewed))
            @if !view.contributors.is_empty() {
                p class="text-sm text-muted" data-testid="meme-contributors" {
                    span class="font-semibold text-foreground" { "함께 채운 사람" }
                    " "
                    @for (index, contributor) in view.contributors.iter().enumerate() {
                        span {
                            @if index > 0 { ", " }
                            (contributor.nickname)
                            span class="text-muted/80" { " (" (contribution_label(contributor)) ")" }
                        }
                    }
                }
            }
            div class="flex flex-wrap gap-2" {
                // The weekly issues that carried this meme (02 §8.6).
                @for issue in weekly::issues_for(&meme.short_id) {
                    (kit::chip_link(Icon::Newspaper, &format!("/weekly/{}", issue.slug), &format!("이번 주 밈 제{}호", issue.number)))
                }
                @if corrections > 0 {
                    (kit::chip_link(Icon::History, &format!("/editorial#{}", correction_anchor(&meme.short_id)), &format!("정정 기록 {corrections}건")))
                }
                div data-track="correction_report_started" data-track-from="editorial" data-track-short-id=(meme.short_id) {
                    (kit::chip_link(Icon::TriangleAlert, &report_href, report_label))
                }
            }
            (contribute(meme, view.submissions_open))
        }
    }
}

/// `components/meme-contribute.tsx` before anyone touches it: closed, on the
/// source tab, nothing typed, the button disabled. The example fields are a
/// template `ui/contribute.js` swaps in.
fn contribute(meme: &MemeDocument, enabled: bool) -> Markup {
    html! {
        @if enabled {
            details id="contribute" class="scroll-mt-24 rounded-xl border border-border bg-surface-2" data-contribute=(meme.id) data-contribute-short-id=(meme.short_id) data-kind-selected=(KIND_SELECTED) data-kind-idle=(KIND_IDLE) {
                summary class="flex min-h-11 cursor-pointer items-center gap-2 px-4 text-base font-semibold" {
                    (kit::icon(Icon::Plus, "size-4 text-accent-text"))
                    "출처·예문 보태기"
                }
                form class="space-y-3 px-4 pb-4" {
                    fieldset class="flex flex-wrap gap-2" {
                        legend class="sr-only" { "무엇을 보탤까요" }
                        label class={"flex min-h-11 cursor-pointer items-center rounded-full border px-4 text-base " (KIND_SELECTED)} {
                            input type="radio" class="sr-only" name="contribute-kind" checked value="source";
                            "출처 링크"
                        }
                        label class={"flex min-h-11 cursor-pointer items-center rounded-full border px-4 text-base " (KIND_IDLE)} {
                            input type="radio" class="sr-only" name="contribute-kind" value="example";
                            "사용 예문"
                        }
                    }
                    label class="block" data-contribute-field="source" {
                        span class="mb-1 block text-sm font-medium" { "링크" }
                        input type="url" inputmode="url" placeholder="https://" maxlength="500" class=(INPUT) value="" data-contribute-input="sourceUrl";
                    }
                    label class="block" data-contribute-field="source" {
                        span class="mb-1 block text-sm font-medium" { "어떤 자료인가요? (선택)" }
                        input placeholder="예: 처음 퍼진 유튜브 영상, 관련 기사" maxlength="300" class=(INPUT) value="" data-contribute-input="note";
                    }
                    template data-contribute-example {
                        label class="block" data-contribute-field="example" {
                            span class="mb-1 block text-sm font-medium" { "어떤 상황에서 썼나요?" }
                            input placeholder="예: 친구 단톡방에서 시험이 끝났을 때" maxlength="120" class=(INPUT) value="" data-contribute-input="situation";
                        }
                        label class="block" data-contribute-field="example" {
                            span class="mb-1 block text-sm font-medium" { "실제로 쓴 문장" }
                            textarea rows="3" maxlength="500" class={(INPUT) " resize-y"} data-contribute-input="text" {}
                        }
                    }
                    label class="flex min-h-11 items-center gap-2 text-sm" {
                        input type="checkbox" class="switch" data-contribute-input="creditPublic";
                        "반영되면 내 닉네임을 기여자로 표시해 주세요"
                    }
                    button type="submit" disabled class="inline-flex min-h-11 items-center justify-center rounded-full bg-accent-strong px-5 text-base font-semibold text-white disabled:opacity-50" { "검수 요청 보내기" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn youtube_source_aliases_are_one_citation_with_the_audited_title_and_channel() {
        let rows = source_links(
            [
                source(
                    "https://www.youtube.com/watch?v=q2valid0001",
                    Some("youtube.com"),
                ),
                source("https://youtu.be/q2valid0001?t=2", None),
                source("https://www.youtube.com/shorts/q2valid0001", None),
            ],
            &Default::default(),
        );
        let audit = crate::pages::video_audit::fixture();
        let citations = cited_with(&rows, OffsetDateTime::now_utc(), &audit);
        assert_eq!(citations.len(), 1);
        assert_eq!(citations[0].title, "공식 제목");
        assert_eq!(citations[0].publisher, "방송사");
        assert!(!crate::pages::content_depth::has_two_sources(&[
            source("https://www.youtube.com/watch?v=q2valid0001", None),
            source("https://youtu.be/q2valid0001", None),
        ]));
    }

    fn source(url: &str, title: Option<&str>) -> SourceRow {
        SourceRow {
            source_url: Some(url.to_owned()),
            title: title.map(str::to_owned),
            ..SourceRow::default()
        }
    }

    #[test]
    fn source_links_drop_hidden_invalid_repeated_and_unavailable_links() {
        let hidden = SourceRow {
            hidden_from_public: Some(true),
            ..source("https://hidden.example.org/a", None)
        };
        let sources = [
            source("https://news.example.org/a", Some("기사")),
            hidden,
            source("http://127.0.0.1/x", None),
            source("https://news.example.org/a#again", None),
            source("https://namu.wiki/w/x", None),
        ];
        let none = std::collections::HashSet::new();
        let kept: Vec<String> = source_links(sources.clone(), &none)
            .into_iter()
            .filter_map(|source| source.source_url)
            .collect();
        assert_eq!(
            kept,
            ["https://news.example.org/a", "https://namu.wiki/w/x"]
        );
        let gone = std::collections::HashSet::from(["https://namu.wiki/w/x".to_owned()]);
        assert_eq!(source_links(sources, &gone).len(), 1);
    }

    #[test]
    fn a_source_is_named_by_its_publisher_or_its_domain_never_a_platform_word() {
        let rows = [
            SourceRow {
                platform: Some("Web".to_owned()),
                ..source("https://www.news.example.org/a", Some(" 기사 제목 "))
            },
            SourceRow {
                creator_name: Some("공식 채널".to_owned()),
                captured_at: Some("2026-03-04T05:06:07+00:00".to_owned()),
                ..source("https://www.youtube.com/watch?v=abcdefghijk", None)
            },
        ];
        let now = dates::parse("2026-12-01T00:00:00+00:00").unwrap();
        let cited = cited(&rows, now);
        assert_eq!(
            (cited[0].title.as_str(), cited[0].publisher.as_str()),
            ("기사 제목", "news.example.org")
        );
        assert_eq!(
            (cited[1].title.as_str(), cited[1].publisher.as_str()),
            ("youtube.com", "공식 채널")
        );
        assert_eq!(cited[1].captured, Some("2026-03-04T05:06:07+00:00"));
        // The day is Seoul's: late UTC evening is the next morning there.
        let late = dates::parse("2026-03-04T20:06:07+00:00").unwrap();
        assert_eq!(dotted_date(late), "2026.03.05");
    }

    #[test]
    fn the_year_is_an_estimate_unless_its_precision_says_otherwise() {
        assert_eq!(
            origin_year_label(Some(2022), "unknown"),
            None,
            "a guessed year is not shown"
        );
        assert_eq!(
            origin_year_label(Some(2019), "exact").as_deref(),
            Some("2019년생 밈")
        );
        assert_eq!(origin_year_label(None, "year"), None);
    }
}
