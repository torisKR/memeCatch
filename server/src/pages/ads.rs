use maud::{Markup, html};

use super::document::Site;

pub const CLIENT_ID: &str = "ca-pub-5744832247312120";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Home,
    Detail,
    WeeklyIssue,
    Guide,
    Work,
}

impl Page {
    pub(super) fn allows(self, path: &str) -> bool {
        let prefix = match self {
            Self::Home => return path == "/",
            Self::Detail => "/memes/",
            Self::WeeklyIssue => "/weekly/",
            // New guides need their own review. A single rule controls
            // both the document loader and the in-article placements.
            Self::Guide => {
                return matches!(
                    path,
                    "/guides/usage-signals"
                        | "/guides/before-sending-at-work"
                        | "/guides/korean-meme-eras"
                        | "/guides/checking-meme-sources"
                        | "/guides/short-form-challenge-rights"
                        | "/guides/speaking-about-people"
                        | "/guides/names-inside-communities"
                        | "/guides/remixing-a-caption"
                );
            }
            Self::Work => "/works/",
        };
        path.strip_prefix(prefix)
            .is_some_and(|slug| !slug.is_empty() && !slug.contains('/'))
    }
}

pub(super) fn loader_client(site: &Site) -> Option<&str> {
    site.adsense_client
        .as_deref()
        .filter(|client| site.ads_loader && *client == CLIENT_ID)
}

/// Whether pages carry ad slots today: the loader and `ADS_SLOTS`.
pub(super) fn live(site: &Site) -> bool {
    site.ads_slots && loader_client(site).is_some()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placement {
    DetailAfterMeaning,
    DetailBeforeRelated,
    WeeklyAfterItem(u8),
    GuideSection(u8),
    WorkAfterList,
    HomeAfterRecent,
}

pub fn slot(site: &Site, placement: Placement, eligible: bool) -> Markup {
    let Some(client) = loader_client(site).filter(|_| site.ads_slots && eligible) else {
        return html! {};
    };
    let (placement, inarticle) = match placement {
        Placement::DetailAfterMeaning => ("detail-after-meaning", true),
        Placement::DetailBeforeRelated => ("detail-before-related", false),
        Placement::WeeklyAfterItem(2) => ("weekly-after-item-2", true),
        Placement::WeeklyAfterItem(4) => ("weekly-after-item-4", true),
        Placement::GuideSection(1) => ("guide-section-1", true),
        Placement::GuideSection(2) => ("guide-section-2", true),
        Placement::GuideSection(3) => ("guide-section-3", true),
        Placement::WorkAfterList => ("work-after-list", false),
        Placement::HomeAfterRecent => ("home-after-recent", false),
        Placement::WeeklyAfterItem(_) | Placement::GuideSection(_) => return html! {},
    };
    let slot_id = if inarticle {
        site.adsense_slot_inarticle.as_deref()
    } else {
        site.adsense_slot_display.as_deref()
    };
    let Some(slot_id) =
        slot_id.filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
    else {
        return html! {};
    };

    html! {
        div class="ad-slot" data-ad-placement=(placement) style="min-height:var(--ad-slot-height, 280px)" {
            p class="ad-slot__label" { "광고" }
            ins class="adsbygoogle" style="display:block" data-ad-client=(client)
                data-ad-slot=(slot_id) data-ad-format=(if inarticle { "fluid" } else { "auto" })
                data-ad-layout=[inarticle.then_some("in-article")] data-full-width-responsive="true" {}
        }
    }
}
