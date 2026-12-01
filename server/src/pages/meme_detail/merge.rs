//! Merged memes (02 §4.4): `data/editorial/2026-12-renewal/merge.json` names
//! each loser and the meme that replaces it. A request for a loser is
//! answered with a 301 to the winner before the loser's row is read.

use std::collections::HashMap;
use std::sync::LazyLock;

use serde::Deserialize;

#[derive(Deserialize)]
struct File {
    merges: Vec<Merge>,
}

#[derive(Deserialize)]
struct Merge {
    loser: String,
    winner: String,
}

/// Loser short id → winner short id.
#[derive(Debug, Default)]
pub struct Merges(HashMap<String, String>);

impl Merges {
    pub fn parse(text: &str) -> serde_json::Result<Self> {
        let file: File = serde_json::from_str(text)?;
        Ok(Self(
            file.merges
                .into_iter()
                .filter(|merge| merge.loser != merge.winner)
                .map(|merge| (merge.loser, merge.winner))
                .collect(),
        ))
    }

    /// The meme that finally replaces `short_id`: a winner that was merged
    /// again is followed, so the visitor is sent once. `None` for a meme
    /// that is not a loser, or for a cycle.
    pub fn winner(&self, short_id: &str) -> Option<&str> {
        let mut current = self.0.get(short_id)?.as_str();
        for _ in 0..self.0.len() {
            match self.0.get(current) {
                Some(next) => current = next,
                None => return Some(current),
            }
        }
        None
    }
}

/// The repository's merge list, read once.
pub fn merges() -> &'static Merges {
    static MERGES: LazyLock<Merges> = LazyLock::new(|| {
        Merges::parse(include_str!(
            "../../../../data/editorial/2026-12-renewal/merge.json"
        ))
        .expect("valid merge.json")
    });
    &MERGES
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_repository_list_parses_and_every_loser_reaches_a_winner() {
        let merges = merges();
        for loser in merges.0.keys() {
            assert!(merges.winner(loser).is_some(), "{loser} is in a cycle");
        }
    }

    #[test]
    fn a_loser_goes_to_its_final_winner_in_one_step() {
        let merges = Merges::parse(
            r#"{"version":1,"decided_at":"2026-12-02","keep_both":[],
                "merges":[{"loser":"aaaa0001","winner":"bbbb0002","reason":"같은 대상"},
                          {"loser":"bbbb0002","winner":"cccc0003","reason":"다시 통합"},
                          {"loser":"self0001","winner":"self0001","reason":"잘못 적음"},
                          {"loser":"loop0001","winner":"loop0002","reason":"순환"},
                          {"loser":"loop0002","winner":"loop0001","reason":"순환"}]}"#,
        )
        .unwrap();
        assert_eq!(merges.winner("aaaa0001"), Some("cccc0003"));
        assert_eq!(merges.winner("bbbb0002"), Some("cccc0003"));
        assert_eq!(merges.winner("cccc0003"), None);
        assert_eq!(merges.winner("self0001"), None);
        assert_eq!(merges.winner("loop0001"), None);
        assert_eq!(
            Merges::parse(r#"{"version":1,"decided_at":null,"merges":[],"keep_both":[]}"#)
                .unwrap()
                .winner("aaaa0001"),
            None
        );
    }
}
