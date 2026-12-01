//! `GET /robots.txt`: `app/robots.txt/route.ts` and `lib/robots.ts`.
//!
//! The text is rendered once at startup from `NEXT_PUBLIC_SITE_URL`.

use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};

const PRIVATE_PATHS: [&str; 7] = [
    "/admin", "/my", "/api/", "/go/", "/auth/", "/submit", "/login",
];
// SEO_CONTENT_LOCALES in lib/i18n-routing.ts.
const SEO_CONTENT_LOCALES: [&str; 4] = ["en", "ja", "zh", "zh-tw"];
const AI_CRAWLER_USER_AGENTS: [&str; 9] = [
    "OAI-SearchBot",
    "ChatGPT-User",
    "Perplexity-User",
    "GPTBot",
    "ClaudeBot",
    "Claude-Web",
    "PerplexityBot",
    "Google-Extended",
    "CCBot",
];
/// `renderRobotsTxt()` for a given raw `NEXT_PUBLIC_SITE_URL` (or its default).
pub fn render(site_url: &str, daum_webmaster_pin: Option<&str>) -> String {
    // SITE_URL in lib/site.ts: `.replace(/\/+$/, "")`.
    let site_url = site_url.trim_end_matches('/');
    // localizedPath(path, locale) is `/<locale><path>` for these paths: none
    // carries a locale prefix and none is "/".
    let disallowed: Vec<String> = PRIVATE_PATHS
        .iter()
        .map(|path| (*path).to_owned())
        .chain(SEO_CONTENT_LOCALES.iter().flat_map(|locale| {
            PRIVATE_PATHS
                .iter()
                .map(move |path| format!("/{locale}{path}"))
        }))
        .collect();

    let mut content = String::new();
    for user_agents in [&["*"][..], &AI_CRAWLER_USER_AGENTS[..]] {
        for agent in user_agents {
            content.push_str(&format!("User-Agent: {agent}\n"));
        }
        content.push_str("Allow: /\n");
        for path in &disallowed {
            content.push_str(&format!("Disallow: {path}\n"));
        }
        content.push('\n');
    }
    content.push_str(&format!("Sitemap: {site_url}/sitemap.xml\n"));
    if let Some(pin) = daum_webmaster_pin {
        content.push_str(&format!("\n#DaumWebMasterTool:{pin}\n"));
    }
    content
}

pub fn response(body: String) -> Response {
    (
        [
            (CONTENT_TYPE, "text/plain; charset=utf-8"),
            (CACHE_CONTROL, "public, max-age=300"),
        ],
        // Always a cache hit, as a prerendered route says.
        [("x-nextjs-cache", "HIT")],
        body,
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    // The body for NEXT_PUBLIC_SITE_URL=http://127.0.0.1:3001.
    const FIXTURE: &str = include_str!("../../../tests/fixtures/robots.txt");

    #[test]
    fn renders_the_base_robots_and_appends_the_optional_pin() {
        assert_eq!(render("http://127.0.0.1:3001", None), FIXTURE);
        assert_eq!(
            render("http://127.0.0.1:3001", Some("test-pin")),
            format!("{FIXTURE}\n#DaumWebMasterTool:test-pin\n")
        );
    }

    #[test]
    fn site_url_loses_its_trailing_slashes_and_keeps_everything_else() {
        let production = FIXTURE.replace("http://127.0.0.1:3001", "https://catchmeme.com");

        assert_eq!(render("https://catchmeme.com", None), production);
        assert_eq!(render("https://catchmeme.com///", None), production);
        // An empty value is not the default: `??` keeps it.
        assert!(render("", None).contains("\nSitemap: /sitemap.xml\n"));
    }
}
