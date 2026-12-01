use maud::{Markup, html};

use super::document::Site;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placement {
    DetailAfterMeaning,
    DetailBeforeRelated,
    WeeklyAfterItem(u8),
    GuideSection(u8),
    WorkAfterList,
    HomeAfterRecent,
}

/// Slot rendering is added when the placement policies are wired up.
pub fn slot(_site: &Site, _placement: Placement, _eligible: bool) -> Markup {
    html! {}
}
