//! The media of the meme page: `components/meme-embed.tsx` (the representative
//! content and each related video), `components/related-video-list.tsx`, and
//! the contents as `getKoreanMediaSnapshot` (lib/korean-media-snapshot.server.ts)
//! checks them. What the players do in the browser is `ui/embed.js`: the
//! YouTube facade, the oEmbed check of a social post, and TikTok's
//! "unplayable" message.

use maud::{Markup, html};
use serde::Deserialize;
use url::Url;

use crate::pages::content_depth::{SourceRow, is_context_source_url};
use crate::pages::kit::{self, Icon};
use crate::pages::labels;
use crate::pages::meme_card::{self, CardContent};
use crate::pages::video_audit::{AUDIT, Audit};
use crate::routes::public::js;
use crate::routes::public::meme_delivery::{
    PreviewContent, normalize_source_url, source_platform, url_key,
};

use super::edition_copy;

const HERO_IMAGE: &str =
    "aspect-[4/3] w-full rounded-[16px] object-cover lg:aspect-auto lg:h-[420px] lg:max-h-[420px]";
const LINK_BUTTON: &str = "mt-3 inline-flex min-h-11 items-center gap-1.5 rounded-full border border-border bg-surface px-4 text-base font-semibold text-foreground transition-colors hover:border-accent hover:text-accent";
const ART_WIDTHS: [u32; 3] = [600, 900, 1200];
/// A page is for reading: more players than this would outweigh its text.
const MAX_OTHER_SCENES: usize = 3;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_excluded_representative_yields_to_an_eligible_scene_with_a_caption() {
        let excluded = MediaContent {
            kind: Some("embed".into()),
            platform: Some("YouTube Shorts".into()),
            url: Some("https://www.youtube.com/shorts/abcdefghijk".into()),
            moderation_status: Some("approved".into()),
            availability: Some("live".into()),
            ..MediaContent::default()
        };
        let alternate = MediaContent {
            url: Some("https://youtu.be/q2valid0001".into()),
            caption: Some("  ".into()),
            ..excluded.clone()
        };
        let audit = crate::pages::video_audit::fixture();
        assert!(scene_video_with(&[&excluded], Some(&excluded), &audit).is_none());
        let scene = scene_video_with(&[&excluded, &alternate], Some(&excluded), &audit).unwrap();
        let rendered = scene_with(
            &Scene {
                content: scene,
                title: "밈",
                short_id: "q2meme01",
                channel: None,
                locale: "ko",
            },
            &audit,
        )
        .into_string();
        assert!(rendered.contains("data-youtube=\"q2valid0001\""));
        assert!(!rendered.contains("abcdefghijk"));
        assert!(rendered.contains("공식 제목</span>"));
        assert!(rendered.contains("방송사</span>"));
        assert!(rendered.contains("hqdefault.jpg 480w"));

        // A caption that opens with the channel names the channel once.
        let named = MediaContent {
            caption: Some("방송사 무대 장면".into()),
            ..alternate.clone()
        };
        let scene = scene_video_with(&[&named], Some(&named), &audit).unwrap();
        let rendered = scene_with(
            &Scene {
                content: scene,
                title: "밈",
                short_id: "q2meme01",
                channel: None,
                locale: "ko",
            },
            &audit,
        )
        .into_string();
        assert!(rendered.contains("방송사 무대 장면</span>"));
        assert_eq!(rendered.matches("방송사").count(), 1);
        assert!(!rendered.contains(r#"<span aria-hidden="true">·</span>"#));
    }
}

/// A `meme_contents` row (`*`), the columns the page reads.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct MediaContent {
    pub id: Option<String>,
    pub meme_id: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub platform: Option<String>,
    pub content_id: Option<String>,
    pub url: Option<String>,
    pub thumbnail_url: Option<String>,
    pub availability: Option<String>,
    pub caption: Option<String>,
    pub moderation_status: Option<String>,
    pub is_representative: Option<bool>,
    pub manual_video_verified: Option<bool>,
    pub created_at: Option<String>,
}

impl MediaContent {
    /// `validContent` of the media snapshot.
    pub fn is_valid(&self, meme_id: &str) -> bool {
        self.id.is_some()
            && self.meme_id.as_deref() == Some(meme_id)
            && matches!(
                self.kind.as_deref(),
                Some("image" | "video" | "audio" | "text" | "embed")
            )
            && matches!(
                self.availability.as_deref(),
                Some("live" | "dead" | "region_blocked" | "unchecked")
            )
            && self.moderation_status.as_deref() == Some("approved")
            && self.is_representative.is_some()
            && self.manual_video_verified.is_some()
    }

    pub fn preview(&self) -> PreviewContent {
        PreviewContent {
            kind: self.kind.clone(),
            thumbnail_url: self.thumbnail_url.clone(),
            is_representative: self.is_representative,
            platform: self.platform.clone(),
            url: self.url.clone(),
            content_id: self.content_id.clone(),
            availability: self.availability.clone(),
            moderation_status: self.moderation_status.clone(),
            manual_video_verified: self.manual_video_verified,
        }
    }

    fn card(&self) -> CardContent {
        self.preview()
    }

    fn truthy(value: &Option<String>) -> Option<&str> {
        value.as_deref().filter(|text| !text.is_empty())
    }
}

/// `SocialProvider` and `getSocialProvider`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Provider {
    TikTok,
    Instagram,
    Facebook,
    Threads,
}

impl Provider {
    fn of(platform: Option<&str>, url: Option<&str>) -> Option<Self> {
        let hint = format!(
            "{} {}",
            platform.unwrap_or_default(),
            url.unwrap_or_default()
        )
        .to_lowercase();
        if hint.contains("tiktok") {
            Some(Self::TikTok)
        } else if hint.contains("instagram") {
            Some(Self::Instagram)
        } else if hint.contains("facebook") || hint.contains("fb.watch") {
            Some(Self::Facebook)
        } else if hint.contains("threads") {
            Some(Self::Threads)
        } else {
            None
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::TikTok => "TikTok",
            Self::Instagram => "Instagram",
            Self::Facebook => "Facebook",
            Self::Threads => "Threads",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::TikTok => "tiktok",
            Self::Instagram => "instagram",
            Self::Facebook => "facebook",
            Self::Threads => "threads",
        }
    }

    fn width(self) -> &'static str {
        match self {
            Self::TikTok => "mx-auto w-full max-w-[382px]",
            _ => "mx-auto w-full max-w-[540px]",
        }
    }

    fn height(self) -> &'static str {
        match self {
            Self::TikTok => "h-[min(72svh,680px)]",
            Self::Instagram => "h-[min(72svh,720px)]",
            Self::Threads => "h-[min(72svh,700px)]",
            Self::Facebook => "h-[min(68svh,600px)]",
        }
    }
}

/// `immediateSocialEmbed`: the official player of a TikTok video or an
/// Instagram post, known from its link alone.
fn immediate_embed(provider: Provider, source_url: &str) -> Option<String> {
    let url = Url::parse(source_url).ok()?;
    if url.scheme() != "https" || !url.username().is_empty() || url.password().is_some() {
        return None;
    }
    let path = url.path();
    match (provider, url.host_str()?) {
        (Provider::TikTok, "www.tiktok.com") => {
            let rest = path.strip_prefix("/@")?;
            let (handle, rest) = rest.split_once('/')?;
            let valid_handle = !handle.is_empty()
                && handle
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'));
            let digits: String = rest
                .strip_prefix("video/")?
                .chars()
                .take_while(char::is_ascii_digit)
                .collect();
            (valid_handle && !digits.is_empty()).then(|| {
                format!("https://www.tiktok.com/player/v1/{digits}?description=1&music_info=1")
            })
        }
        (Provider::Instagram, "www.instagram.com") => {
            let mut parts = path.trim_start_matches('/').splitn(3, '/');
            let kind = parts.next()?;
            let code: String = parts
                .next()?
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
                .collect();
            (matches!(kind, "p" | "reel" | "tv") && !code.is_empty())
                .then(|| format!("https://www.instagram.com/{kind}/{code}/embed/captioned/"))
        }
        _ => None,
    }
}

/// `projectOwnedImage`: same-origin editorial art, not a video still.
fn project_image(value: Option<&str>) -> Option<String> {
    let trimmed = js::trim(value?);
    if !trimmed.starts_with('/') || trimmed.starts_with("//") || trimmed.contains("..") {
        return None;
    }
    let path = trimmed.split(['?', '#']).next().unwrap_or_default();
    let still = ["hqdefault", "mqdefault", "sddefault", "ytimg"]
        .iter()
        .any(|word| path.contains(word))
        || path.starts_with("/api/media/meme-thumbs/");
    (!still).then(|| path.to_owned())
}

fn owned_art(path: &str, title: &str, locale: &str) -> Markup {
    html! {
        img src=(format!("{path}?w=1200")) srcset=(ART_WIDTHS.map(|w| format!("{path}?w={w} {w}w")).join(", ")) sizes="(min-width: 1024px) 640px, 100vw" width="1200" height="900" alt=(if locale == "en" { format!("{title} editorial illustration") } else { format!("{title} 상징 일러스트") }) class=(HERO_IMAGE);
    }
}

fn caption(content: Option<&MediaContent>, locale: &str) -> Markup {
    html! {
        @if let Some(caption) = content.and_then(|content| MediaContent::truthy(&content.caption)).filter(|caption| locale != "en" || !crate::pages::i18n::contains_non_english_script(caption)) {
            figcaption class="mt-2 text-sm text-muted" { (caption) }
        }
    }
}

/// What `MemeEmbed` is given.
pub struct Embed<'a> {
    pub content: Option<&'a MediaContent>,
    pub fallback_source_url: Option<&'a str>,
    pub fallback_reason: Option<&'static str>,
    pub embedding_allowed: bool,
    pub title: &'a str,
    pub representative: bool,
    /// The meme's category and year, for the note shown without a player.
    pub category: Option<&'a str>,
    pub origin_year: Option<i32>,
    /// The page's language (`ko` or an edition): the players' copy.
    pub locale: &'static str,
    /// The meme's short id, sent with `meme_video_play` when a still is played.
    pub short_id: Option<&'a str>,
}

/// `MemeEmbed` for a catalog meme (a house original has its own visual).
pub fn embed(view: &Embed<'_>) -> Markup {
    let content = view.content;
    let platform = source_platform(
        content.and_then(|c| c.platform.as_deref()),
        content.and_then(|c| c.url.as_deref()),
    );
    let playable = !content
        .is_some_and(|c| matches!(c.availability.as_deref(), Some("dead" | "region_blocked")));
    let reason = view
        .fallback_reason
        .or((content.is_some() && !playable).then_some("confirmed_unavailable"));
    let content_id = content.and_then(|c| MediaContent::truthy(&c.content_id));
    let youtube = content.is_some()
        && matches!(platform, Some("youtube" | "youtube_shorts"))
        && content_id.is_some()
        && playable
        && view.embedding_allowed;
    let source_url: Option<&str> = if playable {
        content
            .and_then(|c| c.url.as_deref())
            .or(view.fallback_source_url)
    } else {
        view.fallback_source_url
    };
    let candidate = (playable && view.embedding_allowed)
        .then(|| Provider::of(content.and_then(|c| c.platform.as_deref()), source_url))
        .flatten();
    let unverified_post = candidate == Some(Provider::Instagram)
        && source_url
            .and_then(normalize_source_url)
            .is_some_and(|source| {
                source.platform == "instagram"
                    && Url::parse(&source.canonical_url)
                        .is_ok_and(|url| url.path().starts_with("/p/"))
            })
        && content.and_then(|c| c.manual_video_verified) != Some(true);
    let provider = candidate.filter(|_| !unverified_post);
    let thumbnail = content.and_then(|c| MediaContent::truthy(&c.thumbnail_url));
    let art = thumbnail.and_then(|thumb| meme_card::owned_art_path(Some(thumb)));
    let has_url = content.and_then(|c| MediaContent::truthy(&c.url)).is_some();

    if let (true, Some(image), None, false) = (playable, project_image(thumbnail), &art, has_url) {
        return html! {
            figure {
                img src=(image) alt=(if view.locale == "en" { format!("{} representative image", view.title) } else { format!("{} 대표 이미지", view.title) }) class={(HERO_IMAGE) " border border-border bg-surface-2"};
                (caption(content, view.locale))
            }
        };
    }
    if let (true, Some(path), false) = (playable, &art, has_url) {
        return html! { figure { (owned_art(path, view.title, view.locale)) (caption(content, view.locale)) } };
    }
    if youtube {
        let short = content
            .and_then(|c| c.url.as_deref())
            .is_some_and(|url| url.contains("/shorts/"));
        let copy = edition_copy::player(view.locale);
        let label = if view.representative {
            &copy.representative_video
        } else {
            &copy.related_video
        };
        return html! {
            figure {
                (youtube_facade(&Facade {
                    video_id: content_id.unwrap_or_default(),
                    title: view.title,
                    short,
                    label,
                    play: &copy.play_scene,
                    short_id: view.short_id,
                    eager: false,
                }))
                (caption(content, view.locale))
            }
        };
    }
    if let (Some(provider), Some(source_url)) = (provider, source_url) {
        let poster = content.and_then(|c| meme_card::video_preview(&[c.card()]));
        return html! {
            figure {
                (lite_social(provider, source_url, view.title, poster.as_deref(), view.representative, view.locale))
                (caption(content, view.locale))
            }
        };
    }
    let note = |body: Markup| playback_note(art.as_deref(), view, body);
    if let Some(source_url) = source_url {
        if !view.embedding_allowed {
            return note(html! {
                p class="text-base font-semibold" { (if view.locale == "en" { "View the content at its source." } else { "콘텐츠는 출처에서 확인할 수 있어요." }) }
                p class="mt-1 text-sm leading-relaxed" { (if view.locale == "en" { "This link opens the original website." } else { "외부 링크로 연결해요." }) }
                a href=(source_url) target="_blank" rel="noopener noreferrer" class=(LINK_BUTTON) { (if view.locale == "en" { "View at the source " } else { "출처에서 콘텐츠 보기 " }) span aria-hidden="true" { "↗" } }
            });
        }
        let (headline, detail, link) = if view.locale == "en" {
            if is_context_source_url(source_url) {
                (
                    "Find the original context at the source.",
                    "This reference explains the origin and context without reproducing the original content.",
                    "Read the source for context",
                )
            } else if reason == Some("confirmed_unavailable") {
                (
                    "The original content is currently unavailable.",
                    "The platform removed it or it cannot be accessed, so it is not embedded. The meaning and context remain below.",
                    "Check the source",
                )
            } else {
                (
                    "View the original content at its source.",
                    "To respect copyright, we link to the original rather than reproducing it.",
                    "View the original",
                )
            }
        } else if is_context_source_url(source_url) {
            (
                "원본 맥락은 출처에서 확인할 수 있어요.",
                "이 링크는 원본을 복제하지 않고 유래와 맥락을 설명하는 참고 출처예요.",
                "출처에서 원본 맥락 보기",
            )
        } else if reason == Some("confirmed_unavailable") {
            (
                "원본 콘텐츠는 현재 확인할 수 없어요.",
                "플랫폼에서 내려갔거나 접근할 수 없어 임베드하지 않아요. 뜻과 맥락은 아래 설명에 남아 있어요.",
                "출처 상태 확인하기",
            )
        } else {
            (
                "원본 콘텐츠는 출처에서 볼 수 있어요.",
                "저작권 보호를 위해 원본을 복제하지 않고 링크로 연결해요.",
                "출처에서 원본 보기",
            )
        };
        return note(html! {
            p class="text-base font-semibold" { (headline) }
            p class="mt-1 text-sm leading-relaxed" { (detail) }
            a href=(source_url) target="_blank" rel="noopener noreferrer" class=(LINK_BUTTON) { (link) span aria-hidden="true" { "↗" } }
        });
    }
    let confirmed = reason == Some("confirmed_unavailable");
    note(html! {
        p class="text-base font-semibold" {
            (if view.locale == "en" {
                if confirmed { "The original content is unavailable, but its meaning and context remain here." }
                else { "An original link is not available yet, but its meaning and context remain here." }
            } else if confirmed { "원본 콘텐츠는 현재 확인할 수 없지만, 뜻과 맥락은 여기 남아 있어요." } else { "원본을 아직 연결하지 못했지만, 뜻과 맥락은 여기 남아 있어요." })
        }
        p class="mt-1 text-sm leading-relaxed" {
            (if view.locale == "en" {
                if confirmed { "The platform removed the content or it cannot be accessed. The explanation below preserves the meme's context." }
                else { "There is no playable original link yet. The explanation below preserves the meme's context." }
            } else if confirmed { "플랫폼에서 내려갔거나 접근할 수 없는 콘텐츠예요. 아래 설명이 이 밈의 기록이에요." } else { "아직 재생 가능한 원본 링크가 없는 콘텐츠예요. 아래 설명이 이 밈의 기록이에요." })
        }
    })
}

/// `PlaybackNote`: the owned art when there is one, the category and year
/// chips, then the message.
fn playback_note(art: Option<&str>, view: &Embed<'_>, body: Markup) -> Markup {
    let category = if view.locale == "en" {
        view.category.and_then(|category| {
            crate::pages::home::copy::copy("en")
                .seo
                .categories
                .get(category)
                .map(String::as_str)
        })
    } else {
        view.category.and_then(labels::category_label)
    };
    html! {
        div class="space-y-3" {
            @if let Some(path) = art { (owned_art(path, view.title, view.locale)) }
            @if category.is_some() || view.origin_year.is_some() {
                div class="flex flex-wrap items-center gap-1.5" {
                    @if let Some(category) = category {
                        span class="inline-flex items-center rounded-full border border-current/30 px-2.5 py-1 text-xs font-bold tracking-tight" { (category) }
                    }
                    @if let Some(year) = view.origin_year {
                        span class="inline-flex items-center rounded-full border border-current/30 px-2.5 py-1 text-xs font-bold tracking-tight" { (year) @if view.locale != "en" { "년" } }
                    }
                }
            }
            div class="max-w-prose text-foreground" { (body) }
        }
    }
}

/// What a YouTube still behind a play button needs.
struct Facade<'a> {
    video_id: &'a str,
    title: &'a str,
    short: bool,
    /// What the player is: "대표 영상", "관련 영상".
    label: &'a str,
    /// The button's visible label.
    play: &'a str,
    short_id: Option<&'a str>,
    /// The first screen's still: fetched at once instead of lazily.
    eager: bool,
}

/// A YouTube video before it is played (02 §6.2): its still and a labelled
/// play button in a box of the video's shape, so nothing moves when the
/// player arrives. `ui/embed.js` puts the player there on a press, laid out
/// at 1280×720 (720×1280 for a Short) and scaled down to the box, so YouTube
/// plays it in HD as the card players do (DESIGN.md §20). No iframe is in the
/// document before the visitor asks for one.
fn youtube_facade(view: &Facade<'_>) -> Markup {
    let id = js::encode_uri_component(view.video_id);
    let full = format!("https://i.ytimg.com/vi/{id}/maxresdefault.jpg");
    let small = format!("https://i.ytimg.com/vi/{id}/hqdefault.jpg");
    let sizes = if view.short {
        "(max-width: 426px) calc(100vw - 32px), 394px"
    } else {
        "(max-width: 768px) calc(100vw - 32px), 736px"
    };
    let box_class = if view.short {
        "mx-auto aspect-[9/16] w-full max-w-[394px]"
    } else {
        "aspect-video w-full"
    };
    html! {
        div class={"relative overflow-hidden rounded-xl border border-border bg-[#141414] " (box_class)} data-youtube-box {
            button type="button" aria-label=(format!("{} {}", view.title, view.play)) class="group absolute inset-0 block h-full w-full focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent" data-youtube=(id) data-youtube-short=[view.short.then_some("")] data-youtube-title=(format!("{} — {}", view.title, view.label)) data-play-short-id=[view.short_id] {
                // maxresdefault is missing for some videos; `ui/embed.js`
                // falls back to the still every video has.
                img src=(full) srcset=[view.eager.then(|| format!("{small} 480w, {full} 1280w"))] sizes=[view.eager.then_some(sizes)] data-still-fallback=(small) alt="" aria-hidden="true" width="1280" height="720" loading=[(!view.eager).then_some("lazy")] fetchpriority=[view.eager.then_some("high")] decoding="async" referrerpolicy="no-referrer" class="h-full w-full object-cover";
                span class="absolute inset-0 flex items-center justify-center bg-black/10 transition-colors group-hover:bg-black/0" {
                    span class="inline-flex min-h-12 items-center gap-2 rounded-full bg-background/90 px-5 text-base font-bold text-foreground shadow-lg transition-transform group-hover:scale-105 motion-reduce:transition-none motion-reduce:group-hover:scale-100" {
                        (kit::icon(Icon::Play, "size-5 text-accent"))
                        (view.play)
                    }
                }
            }
        }
    }
}

/// `true` for a content the publication rule counts as the meme's video
/// (02 §4.2 V): an approved, available YouTube video with a valid id.
fn youtube_scene_id(content: &MediaContent) -> Option<String> {
    youtube_scene_id_with(content, &AUDIT)
}

fn youtube_scene_id_with(content: &MediaContent, audit: &Audit) -> Option<String> {
    crate::pages::content_depth::verified_youtube_id_with(
        content.moderation_status.as_deref(),
        content.availability.as_deref(),
        content.kind.as_deref(),
        content.platform.as_deref(),
        content.content_id.as_deref(),
        content.url.as_deref(),
        audit,
    )
}

fn is_verified_youtube(content: &MediaContent) -> bool {
    youtube_scene_id(content).is_some()
}

/// The video a public document opens with: the representative content when
/// it is a verified YouTube video, else the first such video it may embed.
/// A phrase card or any other picture never stands for a public document.
pub fn scene_video<'a>(
    embeddable: &[&'a MediaContent],
    representative: Option<&'a MediaContent>,
) -> Option<&'a MediaContent> {
    scene_video_with(embeddable, representative, &AUDIT)
}

fn scene_video_with<'a>(
    embeddable: &[&'a MediaContent],
    representative: Option<&'a MediaContent>,
    audit: &Audit,
) -> Option<&'a MediaContent> {
    let plays = |content| youtube_scene_id_with(content, audit).is_some();
    representative
        .filter(|content| plays(content))
        .or_else(|| embeddable.iter().copied().find(|content| plays(content)))
}

/// The channel that published `video`: the stored creator of the public
/// source that links the same video (a reviewed source stores its channel
/// name there).
pub fn channel<'a>(video: &MediaContent, sources: &'a [SourceRow]) -> Option<&'a str> {
    let key = url_key(related_source_url(video).as_deref())?;
    sources
        .iter()
        .find(|source| url_key(source.source_url.as_deref()).as_deref() == Some(key.as_str()))
        .and_then(|source| source.creator_name.as_deref())
        .map(js::trim)
        .filter(|name| !name.is_empty())
}

/// The verified YouTube videos besides the scene: the other scenes.
pub fn other_scenes<'a>(
    embeddable: &[&'a MediaContent],
    scene: &MediaContent,
) -> Vec<&'a MediaContent> {
    let verified: Vec<&MediaContent> = embeddable
        .iter()
        .copied()
        .filter(|content| is_verified_youtube(content))
        .collect();
    select_related(&verified, Some(scene))
}

/// The original scene block: what the scene needs besides its video.
pub struct Scene<'a> {
    pub content: &'a MediaContent,
    pub title: &'a str,
    pub short_id: &'a str,
    /// The channel that published the video, when a source names it.
    pub channel: Option<&'a str>,
    /// `ko` or an edition. An edition leaves out the Korean caption.
    pub locale: &'static str,
}

/// The original scene (02 §6.2): the heading, the still and its play button,
/// then what the scene is, whose channel, and a link to the video itself.
pub fn scene(view: &Scene<'_>) -> Markup {
    scene_with(view, &AUDIT)
}

fn scene_with(view: &Scene<'_>, audit: &Audit) -> Markup {
    let content = view.content;
    let copy = edition_copy::player(view.locale);
    let video_id = youtube_scene_id_with(content, audit).unwrap_or_default();
    let short = source_platform(content.platform.as_deref(), content.url.as_deref())
        == Some("youtube_shorts")
        || content
            .url
            .as_deref()
            .is_some_and(|url| url.contains("/shorts/"));
    let original = related_source_url(content);
    let metadata = audit.details(&video_id);
    let caption = (view.locale == "ko")
        .then(|| MediaContent::truthy(&content.caption))
        .flatten()
        .map(js::trim)
        .filter(|caption| !caption.is_empty())
        .or_else(|| metadata.map(|details| details.title.as_str()))
        .filter(|caption| {
            view.locale != "en" || !crate::pages::i18n::contains_non_english_script(caption)
        });
    // A caption that already opens with the channel names it once.
    // English uses the reviewed English/romanized channel when available,
    // never a guessed translation of a Korean source title or channel.
    let visible_channel = |channel: &&str| {
        view.locale != "en" || !crate::pages::i18n::contains_non_english_script(channel)
    };
    let channel = metadata
        .map(|details| details.channel.as_str())
        .filter(visible_channel)
        .or(view.channel.filter(visible_channel))
        .filter(|channel| !caption.is_some_and(|caption| caption.starts_with(channel)));
    html! {
        section aria-labelledby="meme-scene" data-detail-order="scene" class="space-y-3" {
            h2 id="meme-scene" class="text-lg font-bold [word-break:keep-all]" { (kit::lead(Icon::Play, &copy.scene)) }
            figure {
                (youtube_facade(&Facade {
                    video_id: &video_id,
                    title: view.title,
                    short,
                    label: &copy.representative_video,
                    play: &copy.play_scene,
                    short_id: Some(view.short_id),
                    eager: true,
                }))
                @if caption.is_some() || channel.is_some() || original.is_some() {
                    figcaption class="mt-2 flex flex-wrap items-center gap-x-2 gap-y-1 text-sm text-muted" {
                        @if let Some(caption) = caption {
                            span class="text-foreground [word-break:keep-all]" { (caption) }
                        }
                        @if let Some(channel) = channel {
                            @if caption.is_some() { span aria-hidden="true" { "·" } }
                            span { (channel) }
                        }
                        @if let Some(url) = &original {
                            a href=(url) target="_blank" rel="noopener noreferrer" class="inline-flex min-h-11 items-center gap-1 font-semibold text-accent-text underline underline-offset-2" {
                                (copy.open_original)
                                span aria-hidden="true" { "↗" }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// `LiteSocialEmbed` as the server renders it: the player when the link
/// names it (TikTok, Instagram), else the loading box. `ui/embed.js` checks
/// the post with `/api/oembed` and shows the player or the error.
fn lite_social(
    provider: Provider,
    source_url: &str,
    title: &str,
    poster: Option<&str>,
    representative: bool,
    locale: &str,
) -> Markup {
    let copy = edition_copy::player(locale);
    let open = copy.open(locale == "en", provider.name());
    // `ui/embed.js` writes Korean errors unless the page gives its own.
    let script_copy = (locale != "ko").then(|| {
        serde_json::json!({ "error": copy.error, "unavailable": copy.unavailable, "open": open })
            .to_string()
    });
    let name = provider.name();
    let frame = format!("{} {}", provider.width(), provider.height());
    let tape = html! {
        @if provider == Provider::TikTok {
            div class={"hover-glow-flame " (provider.width()) " rounded-xl border border-border bg-surface p-3 text-sm"} {
                div class="flex items-center gap-2" {
                    span class="font-bold tracking-tight" { (name) }
                    @if !representative { span class="text-muted" { (copy.example) } }
                }
                p class="mt-1.5 leading-relaxed text-muted" { (copy.tiktok_blank_hint) }
                a href=(source_url) target="_blank" rel="noopener noreferrer" class="mt-3 inline-flex min-h-11 w-full items-center justify-center rounded-xl bg-accent-strong px-4 font-bold text-white transition-[filter,transform] hover:brightness-110 active:scale-[0.98] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent motion-reduce:active:scale-100 motion-reduce:transition-none" {
                    (open) " " span aria-hidden="true" { "↗" }
                }
            }
        } @else {
            div class={"hover-glow-flame " (provider.width()) " flex min-h-11 items-center gap-2 rounded-xl border border-border px-3 text-sm"} {
                span class="font-bold tracking-tight" { (name) }
                @if !representative { span class="text-muted" { (copy.example) } }
                a href=(source_url) target="_blank" rel="noopener noreferrer" class="ml-auto inline-flex min-h-11 items-center font-semibold text-muted underline-offset-4 transition-colors hover:text-foreground hover:underline focus-visible:rounded focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent" {
                    (copy.open_post) " " span aria-hidden="true" { "↗" }
                }
            }
        }
    };
    let frame_title = format!(
        "{title} — {name} {}",
        if representative {
            &copy.representative_content
        } else {
            &copy.related_content
        }
    );
    let sandbox = if provider == Provider::Threads {
        "allow-scripts allow-popups"
    } else {
        "allow-scripts allow-same-origin allow-popups allow-popups-to-escape-sandbox allow-presentation"
    };
    html! {
        div class="space-y-2" data-social=(provider.key()) data-social-url=(source_url) data-social-name=(name) data-social-frame=(frame) data-social-title=(frame_title) data-social-sandbox=(sandbox) data-social-copy=[script_copy] {
            (tape)
            @if let Some(player) = immediate_embed(provider, source_url) {
                iframe src=(player) title=(frame_title) sandbox=(sandbox) allow="autoplay; encrypted-media; picture-in-picture; fullscreen" allowfullscreen="" loading="lazy" referrerpolicy="strict-origin-when-cross-origin" class={(frame) " block rounded-2xl border border-border bg-white shadow-sm"} {}
            } @else {
                div role="status" aria-label=(format!("{name} {}", copy.loading)) class={(frame) " relative overflow-hidden rounded-2xl border border-border bg-surface-2"} {
                    @if let Some(poster) = poster {
                        img src=(poster) alt="" aria-hidden="true" class="absolute inset-0 h-full w-full object-cover opacity-45 blur-[1px]";
                    }
                    div aria-hidden="true" class="instrument-grid pointer-events-none absolute inset-0" {}
                    div class="absolute inset-0 animate-pulse bg-background/50 motion-reduce:animate-none" {}
                }
            }
        }
    }
}

/// `relatedVideoSourceUrl`.
fn related_source_url(content: &MediaContent) -> Option<String> {
    if let Some(id) = youtube_scene_id(content) {
        if let Some(source) = content.url.as_deref().and_then(normalize_source_url) {
            return Some(source.canonical_url);
        }
        return Some(
            if source_platform(content.platform.as_deref(), None) == Some("youtube_shorts") {
                format!("https://www.youtube.com/shorts/{id}")
            } else {
                format!("https://www.youtube.com/watch?v={id}")
            },
        );
    }
    let content_id = MediaContent::truthy(&content.content_id);
    if let Some(url) = content.url.as_deref() {
        let normalized = normalize_source_url(url)?;
        return (Some(normalized.external_id.as_str()) == content_id)
            .then_some(normalized.canonical_url);
    }
    let id = content_id.filter(|id| {
        id.len() == 11
            && id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
    })?;
    match source_platform(content.platform.as_deref(), None) {
        Some("youtube_shorts") => Some(format!("https://www.youtube.com/shorts/{id}")),
        Some("youtube") => Some(format!("https://www.youtube.com/watch?v={id}")),
        _ => None,
    }
}

/// The other scenes of a Korean document: `selectRelatedVideos` happens in
/// the caller. Stills until pressed.
pub fn related_videos(contents: &[&MediaContent], title: &str, short_id: &str) -> Markup {
    if contents.is_empty() {
        return html! {};
    }
    let embed_of = |content: &MediaContent| {
        embed(&Embed {
            content: Some(content),
            fallback_source_url: None,
            fallback_reason: None,
            embedding_allowed: true,
            title,
            representative: false,
            category: None,
            origin_year: None,
            locale: "ko",
            short_id: Some(short_id),
        })
    };
    html! {
        section aria-labelledby="related-social-embeds" data-detail-order="other-scenes" class="space-y-3" {
            h2 id="related-social-embeds" class="text-lg font-bold" { (kit::lead(Icon::Film, &edition_copy::player("ko").other_scenes)) }
            div class="grid gap-4" {
                @for content in contents.iter().take(MAX_OTHER_SCENES) { (embed_of(content)) }
            }
        }
    }
}

/// `relatedVideoIdentity`: one playable video, whatever row holds it.
fn related_identity(content: &MediaContent) -> Option<String> {
    if !matches!(content.kind.as_deref(), Some("video" | "embed")) {
        return None;
    }
    let content_id = MediaContent::truthy(&content.content_id)?;
    let normalized = content.url.as_deref().and_then(normalize_source_url);
    if content.url.is_some()
        && normalized
            .as_ref()
            .is_none_or(|n| n.external_id != content_id)
    {
        return None;
    }
    let platform = normalized
        .as_ref()
        .map(|n| n.platform)
        .or_else(|| source_platform(content.platform.as_deref(), content.url.as_deref()));
    let youtube_id = content_id.len() == 11
        && content_id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'));
    match platform {
        Some("youtube" | "youtube_shorts") if youtube_id => Some(format!("youtube:{content_id}")),
        Some(platform @ ("tiktok" | "instagram"))
            if meme_card::social_preview(&[content.card()]).is_some() =>
        {
            Some(match (platform, &normalized) {
                ("instagram", Some(normalized)) => {
                    format!("instagram:{}", normalized.canonical_url)
                }
                _ => format!("{platform}:{content_id}"),
            })
        }
        _ => None,
    }
}

/// The translated document's player: the embeddable videos (by identity,
/// an Instagram post by its canonical address), the representatives when
/// there are any; one only when they are all the same video. The row comes
/// back with its platform resolved, and a YouTube row without a link loses
/// its artwork (the video is what plays).
pub fn main_video(embeddable: &[&MediaContent]) -> Option<MediaContent> {
    let videos: Vec<(&MediaContent, String)> = embeddable
        .iter()
        .filter_map(|content| {
            let identity = related_identity(content)?;
            let source = content.url.as_deref().and_then(normalize_source_url);
            let key = match source {
                Some(source) if source.platform == "instagram" => source.canonical_url,
                _ => identity,
            };
            Some((*content, key))
        })
        .collect();
    let representatives: Vec<&(&MediaContent, String)> = videos
        .iter()
        .filter(|(content, _)| content.is_representative == Some(true))
        .collect();
    let candidates: Vec<&(&MediaContent, String)> = if representatives.is_empty() {
        videos.iter().collect()
    } else {
        representatives
    };
    let (first, key) = candidates.first()?;
    if candidates.iter().any(|(_, other)| other != key) {
        return None;
    }
    let platform = source_platform(first.platform.as_deref(), first.url.as_deref())?;
    let artwork_only = first.url.is_none() && matches!(platform, "youtube" | "youtube_shorts");
    Some(MediaContent {
        platform: Some(platform.to_owned()),
        thumbnail_url: if artwork_only {
            None
        } else {
            first.thumbnail_url.clone()
        },
        ..(*first).clone()
    })
}

/// `selectRelatedVideos(delivery.embeddableContents, representative)`.
pub fn select_related<'a>(
    embeddable: &[&'a MediaContent],
    representative: Option<&MediaContent>,
) -> Vec<&'a MediaContent> {
    let representative_identity = representative.and_then(related_identity);
    let mut seen = std::collections::HashSet::new();
    embeddable
        .iter()
        .copied()
        .filter(|content| {
            if representative.is_some_and(|rep| rep.id == content.id) {
                return false;
            }
            let Some(identity) = related_identity(content) else {
                return false;
            };
            Some(&identity) != representative_identity.as_ref() && seen.insert(identity)
        })
        .collect()
}

/// `canonicalShareImageUrl`: a path of this site, or an https URL on one of
/// its hosts.
fn canonical_share_image(value: &str, site_hosts: &[&str]) -> Option<String> {
    let trimmed = js::trim(value);
    if trimmed.is_empty() || trimmed.starts_with("data:") || trimmed.starts_with("blob:") {
        return None;
    }
    if trimmed.starts_with('/') {
        if trimmed.starts_with("//") || trimmed.contains("..") || trimmed.contains('\\') {
            return None;
        }
        let path = trimmed.split('#').next().unwrap_or_default();
        return (!path.contains("ytimg")).then(|| path.to_owned());
    }
    let url = Url::parse(trimmed).ok()?;
    let host = url.host_str()?.to_lowercase();
    let ip = host.split('.').count() == 4
        && host.split('.').all(|part| {
            !part.is_empty() && part.len() <= 3 && part.bytes().all(|b| b.is_ascii_digit())
        });
    if url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
        || ip
        || host.contains(':')
        || host == "localhost"
        || host.ends_with(".local")
        || !site_hosts.contains(&host.as_str())
    {
        return None;
    }
    let search = url.query().map(|q| format!("?{q}")).unwrap_or_default();
    Some(format!(
        "{}{}{search}",
        url.origin().ascii_serialization(),
        url.path()
    ))
}

/// `canonicalYoutubeThumbnailUrl`.
fn canonical_youtube_thumbnail(value: &str) -> Option<String> {
    let url = Url::parse(js::trim(value)).ok()?;
    if url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
        || url.host_str()?.to_lowercase() != "i.ytimg.com"
    {
        return None;
    }
    let parts: Vec<&str> = url.path().split('/').collect();
    let valid = parts.len() == 4
        && parts[1] == "vi"
        && parts[2].len() == 11
        && parts[2]
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
        && parts[3].strip_suffix(".jpg").is_some_and(|name| {
            !name.is_empty()
                && name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
        });
    if !valid {
        return None;
    }
    let search = url.query().map(|q| format!("?{q}")).unwrap_or_default();
    Some(format!("https://i.ytimg.com{}{search}", url.path()))
}

/// `representativeImageUrl`: the image the share card shows, and when it was
/// stored, for the share card's `?v`. `site_host` is the host of
/// `NEXT_PUBLIC_SITE_URL`.
pub fn share_photo(
    representative: Option<&MediaContent>,
    embedding_allowed: bool,
    lookup_ok: bool,
    site_host: &str,
) -> Option<(String, Option<String>)> {
    let content = representative.filter(|_| lookup_ok && embedding_allowed)?;
    if matches!(
        content.availability.as_deref(),
        Some("dead" | "region_blocked")
    ) || content.moderation_status.as_deref() != Some("approved")
    {
        return None;
    }
    let thumb = content
        .thumbnail_url
        .as_deref()
        .map(js::trim)
        .filter(|t| !t.is_empty());
    let has_url = content
        .url
        .as_deref()
        .is_some_and(|url| !js::trim(url).is_empty());
    let platform = source_platform(content.platform.as_deref(), content.url.as_deref());
    let created = content.created_at.clone();
    if has_url
        && matches!(
            platform,
            Some("youtube" | "youtube_shorts" | "instagram" | "tiktok")
        )
    {
        return meme_card::video_preview(&[content.card()]).map(|url| (url, created));
    }
    let hosts = ["catchmeme.com", "www.catchmeme.com", site_host];
    let owned = (!has_url)
        .then(|| project_image(thumb))
        .flatten()
        .filter(|path| canonical_share_image(path, &hosts).is_some());
    let art = (!has_url)
        .then(|| meme_card::owned_art_path(thumb))
        .flatten()
        .map(|path| format!("{path}?w=1200"));
    let poster = has_url
        .then(|| {
            thumb.and_then(|thumb| {
                canonical_share_image(thumb, &hosts).or_else(|| canonical_youtube_thumbnail(thumb))
            })
        })
        .flatten();
    owned.or(art).or(poster).map(|url| (url, created))
}
