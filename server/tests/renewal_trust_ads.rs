mod common;

use axum::http::StatusCode;
use maud::html;
use memecatch_server::AppState;
use memecatch_server::pages::ads::{self, CLIENT_ID, Page, Placement};
use memecatch_server::pages::document::{self, Head, Site};
use memecatch_server::pages::documents::{self, editorial};
use memecatch_server::pages::editor;
use memecatch_server::pages::json_ld::{self, MemeTerm};
use serde_json::Value;
use time::OffsetDateTime;

use common::{UNUSED_DATABASE_URL, config, database_url, get, spawn_app};

const GUIDE: &str = "/guides/checking-meme-sources";
const SETTINGS: &[(&str, &str)] = &[
    ("NEXT_PUBLIC_ADSENSE_CLIENT", CLIENT_ID),
    ("ADS_LOADER", "on"),
    ("ADS_SLOTS", "on"),
    ("ADSENSE_SLOT_INARTICLE", "111"),
    ("ADSENSE_SLOT_DISPLAY", "222"),
];

fn state(extra: &[(&str, &str)]) -> AppState {
    AppState::new(config(UNUSED_DATABASE_URL, extra)).expect("app state")
}

fn site() -> Site {
    Site {
        url: "https://catchmeme.com".to_owned(),
        posthog_key: None,
        posthog_host: None,
        adsense_client: Some(CLIENT_ID.to_owned()),
        ads_loader: true,
        ads_slots: true,
        adsense_slot_inarticle: Some("111".to_owned()),
        adsense_slot_display: Some("222".to_owned()),
        css_href: String::new(),
        js_href: String::new(),
        page_js: Vec::new(),
        page_css: Vec::new(),
        works_public: Default::default(),
    }
}

fn schema(body: &str, kind: &str) -> Value {
    body.split("<script type=\"application/ld+json\">")
        .skip(1)
        .map(|part| {
            let (json, _) = part.split_once("</script>").expect("JSON script closes");
            serde_json::from_str::<Value>(json).expect("valid JSON-LD")
        })
        .find(|data| data["@type"] == kind)
        .unwrap_or_else(|| panic!("missing {kind} JSON-LD"))
}

fn check_author(body: &str, kind: &str, site: &Site) -> Value {
    let data = schema(body, kind);
    assert!(body.contains(&format!("href=\"{}\"", editor::URL)));
    assert!(body.contains(&format!(">{}</a>", editor::NAME)));
    assert_eq!(data["author"]["@type"], "Person");
    assert_eq!(data["author"]["name"], editor::NAME);
    assert_eq!(data["author"]["url"], site.absolute(editor::URL));
    assert_eq!(data["author"]["sameAs"], editor::GITHUB);
    assert_eq!(data["publisher"]["@type"], "Organization");
    data
}

#[tokio::test]
async fn byline_and_author_everywhere() {
    let site = site();
    let app = spawn_app(config(UNUSED_DATABASE_URL, &[])).await;
    let response = get(app, GUIDE).await;
    assert_eq!(response.status, StatusCode::OK);
    let article = schema(&response.body, "Article");
    assert!(
        article["author"]["url"]
            .as_str()
            .unwrap()
            .ends_with(editor::URL)
    );
    assert_eq!(article["author"]["name"], editor::NAME);
    assert!(response.body.contains(&format!("href=\"{}\"", editor::URL)));

    let term = MemeTerm {
        name: "테스트 밈",
        aliases: &[],
        summary: "뜻",
        description: "장면의 뜻",
        path: "/memes/example1-test",
        category: "phrase",
        published_at: Some("2026-11-20"),
        updated_at: None,
        sources: &[],
        edition: None,
    };
    let now = OffsetDateTime::now_utc();
    let check = |term: &MemeTerm<'_>| {
        let body = html! {
            (editor::byline(term.published_at, term.updated_at))
            (json_ld::meme_web_page(&site, term, now))
        };
        check_author(&body.into_string(), "WebPage", &site)
    };
    let page = check(&term);
    assert_eq!(page["datePublished"], "2026-11-20");
    assert!(page.get("dateModified").is_none());
    let inverted = MemeTerm {
        updated_at: Some("2026-11-19"),
        ..term
    };
    assert!(check(&inverted).get("dateModified").is_none());

    // Weekly and work routes consume the same helpers in the integration branch.
    for path in ["/weekly/2026-w48", "/works/fixture"] {
        let body = html! {
            (editor::byline(Some("2026-11-20"), None))
            (json_ld::article(&site, path, "해설", Some("2026-11-20"), None))
        };
        let article = check_author(&body.into_string(), "Article", &site);
        assert_eq!(article["url"], site.absolute(path));
        assert!(article.get("dateModified").is_none());
    }
}

#[tokio::test]
async fn about_and_editorial_have_no_stale_claims() {
    let app = spawn_app(config(&database_url(), &[])).await;
    for (path, id) in [("/about", "editor"), ("/editorial", "corrections")] {
        let response = get(app, path).await;
        assert_eq!(response.status, StatusCode::OK);
        assert!(response.body.contains(&format!("id=\"{id}\"")));
        for stale in [
            "실시간 밈 사전",
            "누구나 무료로 쓰는 커뮤니티",
            "실시간 조회 데이터",
            "이 판정의 근거",
            "문장 끝에 번호를 붙여",
            "편집자 검수를 거쳐 공개",
            "유행 단계를",
            "편집자가 최근에 확인한 용례",
            "공식 영상과 출처를 대조해",
        ] {
            assert!(!response.body.contains(stale), "{path} contains {stale}");
        }
        if path == "/editorial" {
            assert!(response.body.contains("<tbody><tr"));
            assert!(response.body.contains("제작용 소재"));
            assert!(response.body.contains("CC BY-SA 2.0 KR"));
            assert!(response.body.contains("KMDb"));
            assert!(response.body.contains("문서 끝의 번호가 붙은 출처 목록"));
            // The quoting rule the meme page no longer repeats under each use.
            assert!(response.body.contains("긴 기사 제목은 일부만 인용합니다."));
            assert!(response.body.contains("720p 이상"));
            assert!(response.body.contains("검토일이 있는 문서"));
        } else {
            assert!(response.body.contains(r#"href="/originals""#));
        }
    }
    assert_eq!(editorial::corrections_for("nonexistent"), 0);
    for short_id in ["up3myuuk", "repzdxn4", "fwrmfavf", "fwtxbkva", "u5gw45cb"] {
        assert!(editorial::corrections_for(short_id) > 0);
    }
    for path in [
        "/",
        "/slang",
        "/collections/challenge",
        "/collections/image",
        "/collections/song",
    ] {
        let response = get(app, path).await;
        assert_eq!(response.status, StatusCode::OK);
        for stale in [
            "출처 2곳 대조",
            "공식 영상과 출처 두 곳",
            "공식 채널에서 확인할 수 있는 챌린지만",
            "공식 채널 영상으로 확인할 수 있는 곡만",
            "공식 영상으로 확인할 수 있는 짤만",
        ] {
            assert!(!response.body.contains(stale), "{path} contains {stale}");
        }
    }
    let contact = get(app, "/contact").await;
    assert!(contact.body.contains("id=\"correction\""));
    assert!(contact.body.contains("정정 제보"));
}

#[tokio::test]
async fn search_views_are_noindex_and_privacy_table_can_receive_focus() {
    let app = spawn_app(config(&database_url(), &[])).await;
    for path in ["/search", "/search?q=example", "/en/search?q=example"] {
        let response = get(app, path).await;
        assert_eq!(response.status, StatusCode::OK, "{path}");
        assert!(
            response
                .body
                .contains(r#"name="robots" content="noindex, follow""#),
            "{path}"
        );
    }
    let response = get(app, "/privacy").await;
    assert!(response.body.contains(r#"tabindex="0" role="region""#));
}

#[tokio::test]
async fn revision_dates_match_the_documents_and_article() {
    let app = spawn_app(config(&database_url(), &[])).await;
    for path in [
        "/about",
        "/editorial",
        "/contact",
        "/privacy",
        "/terms",
        "/guides",
        GUIDE,
    ] {
        let date = documents::revised_on(path).expect("document has a public date");
        let response = get(app, path).await;
        assert!(
            response.body.contains(&format!("datetime=\"{date}\"")),
            "{path}"
        );
        if path == GUIDE {
            let article = schema(&response.body, "Article");
            assert_eq!(article["datePublished"], "2026-11-20");
            assert_eq!(article["dateModified"], date);
            assert!(response.body.contains("AI로 합성한 발언인지 확인하기"));
            assert!(response.body.contains("큐레이션할 때 원작자와 출처 남기기"));
        }
    }
    assert_eq!(documents::revised_on("/guides/missing"), None);
    assert_eq!(documents::revised_on("/originals"), None);
}

#[tokio::test]
async fn privacy_discloses_ad_identifiers() {
    let app = spawn_app(config(UNUSED_DATABASE_URL, &[])).await;
    let response = get(app, "/privacy").await;
    assert_eq!(response.status, StatusCode::OK);
    for disclosure in [
        "웹 비콘",
        "IP 주소",
        "기기 식별자",
        "제3자 광고 사업자",
        "쿠키를 배치하거나 읽고",
        "https://policies.google.com/technologies/partner-sites",
        "https://adssettings.google.com",
        "맞춤 광고를 해제",
        "유럽 경제 지역(EEA)·영국·스위스",
        "언제든 다시 열어 바꿀 수 있습니다",
        "meme_video_play",
        "short_id",
        "아동 대상 서비스",
        "PostHog, Inc. (privacy@posthog.com)",
        "미국(US Cloud)",
        "최대 2년",
        "화면 기록은 30일",
        "세션 리플레이",
        "질문과 답변 내용은 보내지 않습니다",
    ] {
        assert!(response.body.contains(disclosure), "{disclosure}");
    }
    assert!(!response.body.contains("Google 애널리틱스"));
    let english = get(
        spawn_app(config(UNUSED_DATABASE_URL, &[])).await,
        "/en/privacy",
    )
    .await;
    assert_eq!(english.status, StatusCode::OK);
    for disclosure in [
        "PostHog, Inc. (US Cloud, United States; privacy@posthog.com)",
        "up to 2 years",
        "session recordings for 30 days",
        // core.js reveals it and labels it from the page's language.
        "data-measurement-toggle",
    ] {
        assert!(english.body.contains(disclosure), "{disclosure}");
    }
    assert!(!english.body.contains("Google Analytics"));
}

#[test]
fn publisher_matches_deployment_and_ads_txt() {
    let publisher = CLIENT_ID.strip_prefix("ca-").unwrap();
    assert_eq!(
        include_str!("../../public/ads.txt").trim(),
        format!("google.com, {publisher}, DIRECT, f08c47fec0942fa0")
    );
    assert!(
        include_str!("../../deploy/build.env")
            .lines()
            .any(|line| line == format!("NEXT_PUBLIC_ADSENSE_CLIENT={CLIENT_ID}"))
    );
}

#[tokio::test]
async fn loader_only_on_whitelisted_pages() {
    let site = site();
    for (path, kind) in [
        ("/", Page::Home),
        ("/memes/example1-test", Page::Detail),
        ("/weekly/2026-w48", Page::WeeklyIssue),
        (GUIDE, Page::Guide),
        ("/works/fixture", Page::Work),
    ] {
        let head = Head {
            ads: Some(kind),
            ..Head::default()
        };
        let html = document::page(&site, &head, path, html! { main {} }).into_string();
        assert_eq!(html.matches("data-ads=").count(), 1, "{path}");
    }
    for (path, kind, robots) in [
        ("/search?q=private", Page::Home, None),
        ("/en/memes/example1-test", Page::Detail, None),
        ("/memes/", Page::Detail, None),
        (
            "/memes/example1-test",
            Page::Detail,
            Some("noindex, follow"),
        ),
        ("/weekly", Page::WeeklyIssue, None),
        ("/guides/a/b", Page::Guide, None),
        ("/guides/game-chat-boundaries", Page::Guide, None),
        ("/guides/unreviewed", Page::Guide, None),
    ] {
        let head = Head {
            ads: Some(kind),
            robots,
            ..Head::default()
        };
        assert!(
            !document::page(&site, &head, path, html! {})
                .into_string()
                .contains("data-ads="),
            "{path}"
        );
    }

    let app = spawn_app(config(&database_url(), SETTINGS)).await;
    for path in [
        "/search?q=private",
        "/explore",
        "/slang",
        "/timeline",
        "/about",
        "/privacy",
        "/weekly",
        "/guides",
        "/guides/not-found",
        "/en/memes/unknown",
    ] {
        let response = get(app, path).await;
        assert!(!response.body.contains("data-ads="), "{path}");
        assert!(!response.body.contains("class=\"adsbygoogle\""), "{path}");
    }
    let response = get(app, GUIDE).await;
    assert_eq!(response.body.matches("data-ads=").count(), 1);
    assert!(response.body.contains(&format!(
        "<meta name=\"google-adsense-account\" content=\"{CLIENT_ID}\">"
    )));
}

#[tokio::test]
async fn slots_off_by_default_and_capped() {
    let default = state(&[("NEXT_PUBLIC_ADSENSE_CLIENT", CLIENT_ID)]);
    assert!(
        ads::slot(&default.pages.site, Placement::HomeAfterRecent, true)
            .into_string()
            .is_empty()
    );
    let mut site = site();
    let placements = [
        Placement::DetailAfterMeaning,
        Placement::DetailBeforeRelated,
        Placement::WeeklyAfterItem(2),
        Placement::WeeklyAfterItem(4),
        Placement::GuideSection(1),
        Placement::GuideSection(2),
        Placement::GuideSection(3),
        Placement::HomeAfterRecent,
        Placement::WorkAfterList,
    ];
    for placement in placements {
        assert!(ads::slot(&site, placement, false).into_string().is_empty());
        let html = ads::slot(&site, placement, true).into_string();
        assert!(html.contains("min-height:"));
        assert!(html.contains("class=\"ad-slot__label\">광고</p>"));
        assert_eq!(html.matches("class=\"adsbygoogle\"").count(), 1);
        for forbidden in ["클릭", "후원", "눌러"] {
            assert!(!html.contains(forbidden));
        }
    }
    for placement in [
        Placement::WeeklyAfterItem(0),
        Placement::WeeklyAfterItem(1),
        Placement::WeeklyAfterItem(5),
        Placement::GuideSection(0),
        Placement::GuideSection(4),
    ] {
        assert!(ads::slot(&site, placement, true).into_string().is_empty());
    }
    let html = ads::slot(&site, Placement::GuideSection(1), true).into_string();
    assert!(
        html.contains(
            "data-ad-slot=\"111\" data-ad-format=\"fluid\" data-ad-layout=\"in-article\""
        )
    );
    let html = ads::slot(&site, Placement::WorkAfterList, true).into_string();
    assert!(html.contains("data-ad-slot=\"222\" data-ad-format=\"auto\""));

    site.ads_loader = false;
    assert!(
        ads::slot(&site, Placement::HomeAfterRecent, true)
            .into_string()
            .is_empty()
    );
    site.ads_loader = true;
    site.adsense_slot_display = Some("oops".to_owned());
    assert!(
        ads::slot(&site, Placement::HomeAfterRecent, true)
            .into_string()
            .is_empty()
    );
    site.adsense_client = Some("ca-pub-0000000000000000".to_owned());
    assert!(
        ads::slot(&site, Placement::GuideSection(1), true)
            .into_string()
            .is_empty()
    );

    let default_app = spawn_app(config(
        UNUSED_DATABASE_URL,
        &[
            ("NEXT_PUBLIC_ADSENSE_CLIENT", CLIENT_ID),
            ("ADS_LOADER", "on"),
        ],
    ))
    .await;
    let html = get(default_app, GUIDE).await.body;
    assert!(html.contains("data-ads="));
    assert!(!html.contains("class=\"adsbygoogle\""));
    let enabled_app = spawn_app(config(UNUSED_DATABASE_URL, SETTINGS)).await;
    let response = get(enabled_app, GUIDE).await;
    let count = response.body.matches("class=\"adsbygoogle\"").count();
    assert!((1..=3).contains(&count), "guide slots: {count}");
    let held = get(enabled_app, "/guides/game-chat-boundaries").await;
    assert_eq!(held.status, StatusCode::OK);
    assert!(held.body.contains("사이버범죄 신고시스템"));
    assert!(!held.body.contains("data-ads="));
    assert!(!held.body.contains("data-ad-placement="));
    assert!(!held.body.contains("class=\"adsbygoogle\""));
}
