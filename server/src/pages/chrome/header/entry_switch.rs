//! The selector may reuse a canonical translation already attested by this
//! document for navigation. It never builds a translated slug or queries
//! the catalogue.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Choice<'a> {
    Entry(&'a str),
    Guide,
}

fn entry_id<'a>(locale: &str, path: &'a str) -> Option<&'a str> {
    let prefix = match locale {
        "ko" => "/memes/",
        "en" => "/en/memes/",
        _ => return None,
    };
    let key = path.strip_prefix(prefix)?;
    let (id, slug) = key.split_once('-')?;
    (!id.is_empty()
        && id.bytes().all(|c| c.is_ascii_alphanumeric())
        && !slug.is_empty()
        && !key.contains(['/', '\\', '?', '#'])
        && !key.bytes().any(|c| c.is_ascii_control()))
    .then_some(id)
}

/// Only change the direct English/Korean toggle on canonical detail pages.
/// A missing or ambiguous alternate goes to a visibly labelled guide index.
pub(super) fn choice<'a>(
    from: &str,
    to: &str,
    path: &str,
    languages: &'a [(String, String)],
) -> Option<Choice<'a>> {
    if !matches!((from, to), ("en", "ko") | ("ko", "en")) {
        return None;
    }
    let id = entry_id(from, path)?;
    let mut matching = languages.iter().filter(|(code, _)| code == to);
    Some(match (matching.next(), matching.next()) {
        (Some((_, href)), None) if entry_id(to, href) == Some(id) => Choice::Entry(href),
        _ => Choice::Guide,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn langs(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn canonical_paths_in_both_directions_without_slug_inference() {
        let ko = "/memes/k1-%ED%95%9C%EA%B8%80";
        let en = "/en/memes/k1-stage-was-on-fire";
        let list = langs(&[("ko", ko), ("x-default", ko), ("en", en)]);
        assert_eq!(choice("ko", "en", ko, &list), Some(Choice::Entry(en)));
        assert_eq!(choice("en", "ko", en, &list), Some(Choice::Entry(ko)));
    }

    #[test]
    fn no_unpaired_guesses_even_with_similar_named_slugs() {
        let ko = "/memes/k1-same";
        let en = "/en/memes/k1-other";
        for list in [
            langs(&[]),
            langs(&[("ko", ko), ("x-default", ko)]),
            langs(&[("ja", en)]),
            langs(&[("en", "/en/memes/k2-same")]),
            langs(&[("en", "/en/guides")]),
            langs(&[("en", "/en/memes/k1-other/export")]),
            langs(&[("en", en), ("en", "/en/memes/k1-different")]),
        ] {
            assert_eq!(choice("ko", "en", ko, &list), Some(Choice::Guide));
        }
        assert_eq!(choice("en", "ko", en, &[]), Some(Choice::Guide));
    }

    #[test]
    fn search_account_submission_and_other_languages_keep_their_routing() {
        for path in [
            "/",
            "/search",
            "/login",
            "/submit",
            "/guides/x",
            "/memes/random",
            "/memes/k1-same/export",
        ] {
            assert_eq!(choice("ko", "en", path, &[]), None, "{path}");
        }
        assert_eq!(choice("ko", "ar", "/memes/k1-same", &[]), None);
        assert_eq!(choice("ko", "ja", "/memes/k1-same", &[]), None);
        assert_eq!(choice("ar", "en", "/memes/k1-same", &[]), None);
    }
}
