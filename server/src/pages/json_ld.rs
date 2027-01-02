//! Structured data of `components/json-ld.tsx`, for the Korean pages.
//!
//! The text is what `JSON.stringify(data).replace(/</g, "\\u003c")` writes:
//! the keys in a fixed order.

use maud::{Markup, PreEscaped, html};
use time::OffsetDateTime;

use super::content_depth::{
    SourceRow, is_public_display_source, public_source_url, source_document_key,
};
use super::dates::evidence_timestamp;
use super::document::Site;
use super::{dates, editor, labels};
use crate::routes::public::js;

const SITE_NAME: &str = "밈캐치";
pub(super) const GLOSSARY_NAME: &str = "밈캐치 밈 해설";
const CONTACT_EMAIL: &str = "toris@toris.kr";

/// A JSON value whose object keys keep the order they were written in.
/// (`serde_json::Value` sorts them.)
enum Json {
    Text(String),
    /// `JSON.stringify` of a string that ends in a lone high surrogate
    /// (a `slice` through an emoji): the text, then `\\uXXXX`.
    TextThenSurrogate(String, u16),
    Number(u32),
    List(Vec<Json>),
    Object(Vec<(&'static str, Json)>),
}

fn text(value: impl Into<String>) -> Json {
    Json::Text(value.into())
}

impl Json {
    fn write(&self, out: &mut String) {
        match self {
            Self::Text(value) => {
                out.push_str(&serde_json::to_string(value).expect("a string serializes"));
            }
            Self::TextThenSurrogate(value, unit) => {
                let quoted = serde_json::to_string(value).expect("a string serializes");
                out.push_str(&quoted[..quoted.len() - 1]);
                out.push_str(&format!("\\u{unit:04x}\""));
            }
            Self::Number(value) => out.push_str(&value.to_string()),
            Self::List(items) => {
                out.push('[');
                for (index, item) in items.iter().enumerate() {
                    if index > 0 {
                        out.push(',');
                    }
                    item.write(out);
                }
                out.push(']');
            }
            Self::Object(fields) => {
                out.push('{');
                for (index, (key, value)) in fields.iter().enumerate() {
                    if index > 0 {
                        out.push(',');
                    }
                    out.push_str(&serde_json::to_string(key).expect("a string serializes"));
                    out.push(':');
                    value.write(out);
                }
                out.push('}');
            }
        }
    }
}

/// `<script type="application/ld+json">`. `<` is escaped so no value can
/// close the script element.
fn script(data: &Json) -> Markup {
    let mut json = String::new();
    data.write(&mut json);
    html! { script type="application/ld+json" { (PreEscaped(json.replace('<', "\\u003c"))) } }
}

/// Facts from a verified KMDb movie record.
pub(super) fn movie(site: &Site, path: &str, work: &super::works::Work) -> Markup {
    let mut fields = vec![
        ("@context", text("https://schema.org")),
        ("@type", text("Movie")),
        ("@id", text(format!("{}#movie", site.absolute(path)))),
        ("url", text(site.absolute(path))),
        ("name", text(&work.title)),
        ("dateCreated", text(&work.years)),
        ("sameAs", text(&work.facts_source.url)),
    ];
    let alternate_names: Vec<_> = work
        .original_title
        .iter()
        .chain(&work.english_title)
        .filter(|name| *name != &work.title)
        .map(text)
        .collect();
    if !alternate_names.is_empty() {
        fields.push(("alternateName", Json::List(alternate_names)));
    }
    let directors: Vec<_> = work
        .director
        .iter()
        .flat_map(|names| names.split(" · "))
        .collect();
    let cast: Vec<_> = work.cast.iter().map(String::as_str).collect();
    let companies: Vec<_> = work
        .production_companies
        .iter()
        .map(String::as_str)
        .collect();
    for (property, class, names) in [
        ("director", "Person", directors),
        ("actor", "Person", cast),
        ("productionCompany", "Organization", companies),
    ] {
        if !names.is_empty() {
            fields.push((
                property,
                Json::List(
                    names
                        .into_iter()
                        .map(|name| {
                            Json::Object(vec![("@type", text(class)), ("name", text(name))])
                        })
                        .collect(),
                ),
            ));
        }
    }
    script(&Json::Object(fields))
}

/// `OrganizationJsonLd`: once on every page.
pub fn organization(site: &Site) -> Markup {
    organization_in(site, false)
}

/// Locale-specific labels for the same canonical organization and editor.
pub(crate) fn organization_in(site: &Site, english: bool) -> Markup {
    let url = &site.url;
    script(&Json::Object(vec![
        ("@context", text("https://schema.org")),
        ("@type", text("Organization")),
        ("@id", text(format!("{url}#org"))),
        ("name", text(if english { "MemeCatch" } else { SITE_NAME })),
        (
            "alternateName",
            Json::List(vec![text("MemeCatch"), text("catchmeme")]),
        ),
        ("url", text(url)),
        ("logo", text(format!("{url}/icons/icon-512.png"))),
        (
            "description",
            text(if english {
                "MemeCatch explains Korean memes, K-pop challenges, drama quotes, and everyday slang in English and Korean by pairing origin stories with real-world usage context."
            } else {
                "한국 밈과 인터넷 문화를 해설하는 밈캐치. 원래 장면과 실제 쓰임을 대조해 뜻과 유래를 설명합니다."
            }),
        ),
        ("email", text(CONTACT_EMAIL)),
        ("founder", editor_person_in(site, english)),
        ("publishingPrinciples", text(format!("{url}/editorial"))),
        (
            "correctionsPolicy",
            text(format!("{url}/editorial#corrections")),
        ),
        (
            "contactPoint",
            Json::Object(vec![
                ("@type", text("ContactPoint")),
                ("contactType", text("customer support")),
                ("email", text(CONTACT_EMAIL)),
                ("url", text(format!("{url}/contact"))),
                (
                    "availableLanguage",
                    Json::List(vec![text("ko"), text("en")]),
                ),
            ]),
        ),
    ]))
}

fn editor_person(site: &Site) -> Json {
    editor_person_in(site, false)
}

fn editor_person_in(site: &Site, english: bool) -> Json {
    // Keep the canonical person URL, identifier, and sameAs in every edition.
    let url = site.absolute(editor::URL);
    Json::Object(vec![
        ("@type", text("Person")),
        ("@id", text(&url)),
        ("name", text(if english { "Toris" } else { editor::NAME })),
        ("url", text(url)),
        ("sameAs", text(editor::GITHUB)),
        (
            "jobTitle",
            text(if english {
                "Editor & independent developer"
            } else {
                editor::ROLE
            }),
        ),
    ])
}

fn publisher(site: &Site) -> Json {
    publisher_in(site, false)
}

fn publisher_in(site: &Site, english: bool) -> Json {
    Json::Object(vec![
        ("@type", text("Organization")),
        ("@id", text(format!("{}#org", site.url))),
        ("name", text(if english { "MemeCatch" } else { SITE_NAME })),
    ])
}

/// Guide, weekly issue, or work article with its visible byline.
pub fn article(
    site: &Site,
    path: &str,
    headline: &str,
    published: Option<&str>,
    modified: Option<&str>,
) -> Markup {
    let url = site.absolute(path);
    let english = path.starts_with("/en/");
    let mut fields = vec![
        ("@context", text("https://schema.org")),
        ("@type", text("Article")),
        ("headline", text(headline)),
        ("url", text(&url)),
        ("mainEntityOfPage", text(url)),
        ("inLanguage", text(if english { "en" } else { "ko" })),
        (
            "author",
            if english {
                publisher_in(site, true)
            } else {
                editor_person(site)
            },
        ),
        ("publisher", publisher_in(site, english)),
    ];
    append_dates(&mut fields, published, modified, OffsetDateTime::now_utc());
    script(&Json::Object(fields))
}

fn append_dates(
    fields: &mut Vec<(&'static str, Json)>,
    published: Option<&str>,
    modified: Option<&str>,
    now: OffsetDateTime,
) {
    let published = evidence_timestamp(published, now);
    if let Some(published) = published {
        fields.push(("datePublished", text(published)));
    }
    let published = published.and_then(dates::parse);
    if let Some(modified) = evidence_timestamp(modified, now).filter(|date| {
        published.is_none_or(|first| dates::parse(date).is_some_and(|last| last >= first))
    }) {
        fields.push(("dateModified", text(modified)));
    }
}

/// `sourceLinksWithContent(sources, [])` then `citableSources(...).map(url)`:
/// public sources with a valid link and a title, once per document.
pub fn citations(sources: &[SourceRow]) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    let mut urls = Vec::new();
    for source in sources
        .iter()
        .filter(|source| is_public_display_source(source))
    {
        let Some(url) = public_source_url(source.source_url.as_deref()) else {
            continue;
        };
        let key = source_document_key(&url).into_owned();
        if seen.contains(&key) {
            continue;
        }
        // The first row for a document decides: a later row with a title
        // does not rescue an untitled first one (it was already deduplicated).
        seen.push(key);
        if source
            .title
            .as_deref()
            .is_some_and(|title| !js::trim(title).is_empty())
        {
            urls.push(url);
        }
    }
    urls
}

pub struct MemeTerm<'a> {
    pub name: &'a str,
    pub aliases: &'a [String],
    pub summary: &'a str,
    pub description: &'a str,
    /// `memePathFrom(short_id, slug)`.
    pub path: &'a str,
    pub category: &'a str,
    pub published_at: Option<&'a str>,
    pub updated_at: Option<&'a str>,
    pub sources: &'a [SourceRow],
    /// `None` for the Korean document.
    pub edition: Option<TermEdition<'a>>,
}

/// The `locale` the JSON-LD components are given for a translated document,
/// with what `getSeoCopy(locale)` and the page's copy name.
pub struct TermEdition<'a> {
    pub code: &'a str,
    /// `toHrefLang(locale)`: `en`, `ja`, `zh-Hans`, `zh-Hant`.
    pub in_language: &'a str,
    pub site_name: &'a str,
    pub glossary_name: &'a str,
    /// The breadcrumb's first entry (the page's `DETAIL_COPY.home`).
    pub home_name: &'a str,
}

impl MemeTerm<'_> {
    fn in_language(&self) -> &str {
        self.edition
            .as_ref()
            .map_or("ko", |edition| edition.in_language)
    }

    /// `absoluteSiteUrl(localizedPath("/", locale))`.
    fn home(&self, site: &Site) -> String {
        let code = self.edition.as_ref().map_or("ko", |edition| edition.code);
        site.absolute(&super::home::localized(code, "/"))
    }

    fn site_name(&self) -> &str {
        self.edition
            .as_ref()
            .map_or(SITE_NAME, |edition| edition.site_name)
    }

    /// The `DefinedTermSet` of the document's language.
    fn glossary(&self, site: &Site) -> Json {
        let home = self.home(site);
        Json::Object(vec![
            ("@type", text("DefinedTermSet")),
            ("@id", text(format!("{home}#glossary"))),
            (
                "name",
                text(
                    self.edition
                        .as_ref()
                        .map_or(GLOSSARY_NAME, |edition| edition.glossary_name),
                ),
            ),
            ("url", text(home)),
        ])
    }

    fn definition(&self, site: &Site) -> Vec<(&'static str, Json)> {
        let url = site.absolute(self.path);
        let paragraph = super::meme_detail::seo::first_paragraph(self.description);
        let definition = if paragraph.is_empty() {
            self.summary
        } else {
            &paragraph
        };
        let mut fields = vec![
            ("@type", text("DefinedTerm")),
            ("name", text(self.name)),
            ("description", text(definition)),
            ("url", text(&url)),
            ("@id", text(format!("{url}#term"))),
            ("inDefinedTermSet", self.glossary(site)),
        ];
        if !self.aliases.is_empty() {
            fields.push((
                "alternateName",
                Json::List(self.aliases.iter().map(text).collect()),
            ));
        }
        fields
    }
}

/// `MemeWebPageJsonLd`: only for a document that is indexed.
pub fn meme_web_page(site: &Site, meme: &MemeTerm<'_>, now: OffsetDateTime) -> Markup {
    let english = meme
        .edition
        .as_ref()
        .is_some_and(|edition| edition.code == "en");
    let url = site.absolute(meme.path);
    let mut fields = vec![
        ("@context", text("https://schema.org")),
        ("@type", text("WebPage")),
        ("name", text(meme.name)),
        ("description", text(meme.summary)),
        ("url", text(&url)),
        ("inLanguage", text(meme.in_language())),
    ];
    append_dates(&mut fields, meme.published_at, meme.updated_at, now);
    let citations = citations(meme.sources);
    if !citations.is_empty() {
        fields.push((
            "citation",
            Json::List(citations.into_iter().map(text).collect()),
        ));
    }
    fields.extend([
        (
            "isPartOf",
            Json::Object(vec![
                ("@type", text("WebSite")),
                ("name", text(meme.site_name())),
                ("url", text(meme.home(site))),
            ]),
        ),
        ("author", editor_person_in(site, english)),
        ("publisher", publisher_in(site, english)),
        (
            "speakable",
            Json::Object(vec![
                ("@type", text("SpeakableSpecification")),
                (
                    "cssSelector",
                    Json::List(vec![text("h1"), text("#meme-summary")]),
                ),
            ]),
        ),
        ("mainEntity", Json::Object(meme.definition(site))),
    ]);
    script(&Json::Object(fields))
}

/// `MemeDefinedTermJsonLd`: the dictionary entry on its own.
pub fn meme_defined_term(site: &Site, meme: &MemeTerm<'_>) -> Markup {
    let mut fields = vec![("@context", text("https://schema.org"))];
    fields.extend(meme.definition(site));
    script(&Json::Object(fields))
}

/// The same trail as the visible breadcrumb: home, any Korean category hub, and the meme.
pub fn meme_breadcrumb(site: &Site, meme: &MemeTerm<'_>) -> Markup {
    let home_name = meme
        .edition
        .as_ref()
        .map_or(SITE_NAME, |edition| edition.home_name);
    let item = |position: u32, name: &str, url: String| {
        Json::Object(vec![
            ("@type", text("ListItem")),
            ("position", Json::Number(position)),
            ("name", text(name)),
            ("item", text(url)),
        ])
    };
    let mut entries = vec![item(1, home_name, meme.home(site))];
    if meme.edition.is_none()
        && let Some((name, path)) = labels::category_hub(meme.category)
    {
        entries.push(item(2, name, site.absolute(path)));
    }
    entries.push(item(
        entries.len() as u32 + 1,
        meme.name,
        site.absolute(meme.path),
    ));
    script(&Json::Object(vec![
        ("@context", text("https://schema.org")),
        ("@type", text("BreadcrumbList")),
        ("itemListElement", Json::List(entries)),
    ]))
}

/// The `CollectionPage` of a list page: the page, and the first of its
/// items (name and path) with their position, counted from `start`.
pub fn collection_page(
    site: &Site,
    name: &str,
    description: Option<&str>,
    path: &str,
    item_count: usize,
    start: usize,
    first: &[(String, String)],
) -> Markup {
    let number = |value: usize| Json::Number(u32::try_from(value).unwrap_or(u32::MAX));
    let mut fields = vec![
        ("@context", text("https://schema.org")),
        ("@type", text("CollectionPage")),
        ("name", text(name)),
    ];
    if let Some(description) = description {
        fields.push(("description", text(description)));
    }
    let english = path.starts_with("/en/");
    let parent = if english {
        Json::Object(vec![
            ("@type", text("WebSite")),
            ("@id", text(format!("{}#website", site.absolute("/")))),
            ("name", text("MemeCatch")),
            ("url", text(site.absolute("/"))),
        ])
    } else {
        website(site)
    };
    fields.extend([
        ("url", text(site.absolute(path))),
        ("inLanguage", text(if english { "en" } else { "ko" })),
        ("isPartOf", parent),
        (
            "mainEntity",
            Json::Object(vec![
                ("@type", text("ItemList")),
                ("numberOfItems", number(item_count)),
                (
                    "itemListElement",
                    Json::List(
                        first
                            .iter()
                            .enumerate()
                            .map(|(index, (name, path))| {
                                Json::Object(vec![
                                    ("@type", text("ListItem")),
                                    ("position", number(start + index + 1)),
                                    ("name", text(name.as_str())),
                                    ("url", text(site.absolute(path))),
                                ])
                            })
                            .collect(),
                    ),
                ),
            ]),
        ),
    ]);
    script(&Json::Object(fields))
}

/// `ExploreCollectionJsonLd`.
pub fn explore(site: &Site) -> Markup {
    script(&Json::Object(vec![
        ("@context", text("https://schema.org")),
        ("@type", text("CollectionPage")),
        ("name", text("밈 탐색")),
        (
            "description",
            text("카테고리·연도·난이도로 거르고 급상승·최신·인기·논쟁 순으로 전체 밈을 탐색해요."),
        ),
        ("url", text(site.absolute("/explore"))),
        ("inLanguage", text("ko")),
        ("isPartOf", website(site)),
    ]))
}

/// `NewsCollectionJsonLd`: the briefs (title, address) in order.
pub fn news(site: &Site, briefs: &[(String, String)]) -> Markup {
    let number = |value: usize| Json::Number(u32::try_from(value).unwrap_or(u32::MAX));
    script(&Json::Object(vec![
        ("@context", text("https://schema.org")),
        ("@type", text("CollectionPage")),
        ("name", text("세대별 밈 소식")),
        (
            "description",
            text(
                "20대·30대·40대가 알아두면 좋은 밈과 디지털 생활 정보를 짧은 체크리스트로 정리합니다.",
            ),
        ),
        ("url", text(site.absolute("/news"))),
        ("inLanguage", text("ko")),
        ("isPartOf", website(site)),
        ("author", editor_person(site)),
        ("publisher", publisher(site)),
        (
            "mainEntity",
            Json::Object(vec![
                ("@type", text("ItemList")),
                ("numberOfItems", number(briefs.len())),
                (
                    "itemListElement",
                    Json::List(
                        briefs
                            .iter()
                            .enumerate()
                            .map(|(index, (name, path))| {
                                Json::Object(vec![
                                    ("@type", text("ListItem")),
                                    ("position", number(index + 1)),
                                    ("name", text(name.as_str())),
                                    ("url", text(site.absolute(path))),
                                ])
                            })
                            .collect(),
                    ),
                ),
            ]),
        ),
    ]))
}

/// `RankingsJsonLd`: name and address of each item, in order.
pub fn rankings(site: &Site, items: &[(String, String)]) -> Markup {
    let number = |value: usize| Json::Number(u32::try_from(value).unwrap_or(u32::MAX));
    script(&Json::Object(vec![
        ("@context", text("https://schema.org")),
        ("@type", text("ItemList")),
        ("name", text("밈캐치 오늘의 랭킹")),
        (
            "itemListOrder",
            text("https://schema.org/ItemListOrderDescending"),
        ),
        ("numberOfItems", number(items.len())),
        (
            "itemListElement",
            Json::List(
                items
                    .iter()
                    .enumerate()
                    .map(|(index, (name, path))| {
                        Json::Object(vec![
                            ("@type", text("ListItem")),
                            ("position", number(index + 1)),
                            ("name", text(name.as_str())),
                            ("url", text(site.absolute(path))),
                        ])
                    })
                    .collect(),
            ),
        ),
    ]))
}

/// The `DefinedTermSet` of /slang: name, summary and path of each term.
pub fn slang_term_set(site: &Site, terms: &[(String, String, String)]) -> Markup {
    script(&Json::Object(vec![
        ("@context", text("https://schema.org")),
        ("@type", text("DefinedTermSet")),
        ("@id", text(site.absolute("/slang#termset"))),
        ("name", text("줄임말·유행어 사전")),
        (
            "description",
            text(
                "1990년대부터 지금까지, 연대별 한국 줄임말·유행어의 뜻과 사용 안전도를 정리한 용어집.",
            ),
        ),
        ("url", text(site.absolute("/slang"))),
        ("inLanguage", text("ko")),
        (
            "hasDefinedTerm",
            Json::List(
                terms
                    .iter()
                    .map(|(name, description, path)| {
                        Json::Object(vec![
                            ("@type", text("DefinedTerm")),
                            ("name", text(name.as_str())),
                            ("description", text(description.as_str())),
                            ("url", text(site.absolute(path))),
                        ])
                    })
                    .collect(),
            ),
        ),
    ]))
}

/// `isPartOf` of the list pages.
fn website(site: &Site) -> Json {
    Json::Object(vec![
        ("@type", text("WebSite")),
        ("name", text(SITE_NAME)),
        ("url", text(site.url.clone())),
    ])
}

/// What `ForumPostingJsonLd` takes.
pub struct ForumPosting<'a> {
    pub id: &'a str,
    pub title: &'a str,
    pub body: &'a str,
    pub author: &'a str,
    /// As the planner returns `created_at`.
    pub created_at: &'a str,
    pub likes: i64,
    pub comments: usize,
}

/// `ForumPostingJsonLd`: a community post (`/community/{id}`).
pub fn forum_posting(site: &Site, post: &ForumPosting<'_>) -> Markup {
    let url = site.absolute(&format!("/community/{}", post.id));
    let number = |value: u64| Json::Number(u32::try_from(value).unwrap_or(u32::MAX));
    let text_value = match js::utf16_slice(post.body, 500) {
        (head, None) => text(head),
        (head, Some(unit)) => Json::TextThenSurrogate(head.to_owned(), unit),
    };
    script(&Json::Object(vec![
        ("@context", text("https://schema.org")),
        ("@type", text("DiscussionForumPosting")),
        ("headline", text(post.title)),
        ("text", text_value),
        ("datePublished", text(post.created_at)),
        ("url", text(url.as_str())),
        (
            "author",
            Json::Object(vec![
                ("@type", text("Person")),
                ("name", text(post.author)),
                ("url", text(format!("{url}#author"))),
            ]),
        ),
        (
            "interactionStatistic",
            Json::Object(vec![
                ("@type", text("InteractionCounter")),
                ("interactionType", text("https://schema.org/LikeAction")),
                (
                    "userInteractionCount",
                    number(u64::try_from(post.likes).unwrap_or(0)),
                ),
            ]),
        ),
        ("commentCount", number(post.comments as u64)),
    ]))
}

/// `WebSiteJsonLd` of a home page: its address (`""` for `/`), name and
/// language, and the search it offers.
pub fn home_website(site: &Site, home: &str, name: &str, language: &str, search: &str) -> Markup {
    script(&Json::Object(vec![
        ("@context", text("https://schema.org")),
        ("@type", text("WebSite")),
        ("name", text(name)),
        ("url", text(site.absolute(home))),
        ("inLanguage", text(language)),
        ("author", editor_person(site)),
        ("publisher", publisher(site)),
        (
            "potentialAction",
            Json::Object(vec![
                ("@type", text("SearchAction")),
                (
                    "target",
                    Json::Object(vec![
                        ("@type", text("EntryPoint")),
                        (
                            "urlTemplate",
                            text(format!(
                                "{}?q={{search_term_string}}",
                                site.absolute(search)
                            )),
                        ),
                    ]),
                ),
                ("query-input", text("required name=search_term_string")),
            ]),
        ),
    ]))
}

/// `DefinedTermSetJsonLd`: the glossary a meme page's term belongs to.
pub fn home_glossary(
    site: &Site,
    home: &str,
    name: &str,
    description: &str,
    language: &str,
) -> Markup {
    let url = site.absolute(home);
    script(&Json::Object(vec![
        ("@context", text("https://schema.org")),
        ("@type", text("DefinedTermSet")),
        ("@id", text(format!("{url}#glossary"))),
        ("name", text(name)),
        ("description", text(description)),
        ("url", text(url)),
        ("inLanguage", text(language)),
    ]))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2026-06-01T00:00:00Z.
    fn june_2026() -> OffsetDateTime {
        OffsetDateTime::from_unix_timestamp(1_780_272_000).expect("a valid timestamp")
    }

    fn site() -> Site {
        Site {
            url: "http://127.0.0.1:3001".to_owned(),
            posthog_key: None,
            posthog_host: None,
            adsense_client: None,
            ads_loader: false,
            ads_slots: false,
            adsense_slot_inarticle: None,
            adsense_slot_display: None,
            css_href: String::new(),
            js_href: String::new(),
            page_js: Vec::new(),
            page_css: Vec::new(),
            works_public: Default::default(),
        }
    }

    fn source(url: &str, title: Option<&str>) -> SourceRow {
        SourceRow {
            source_url: Some(url.to_owned()),
            title: title.map(str::to_owned),
            ..SourceRow::default()
        }
    }

    fn ld_value(markup: Markup) -> serde_json::Value {
        let html = markup.into_string();
        serde_json::from_str(
            html.strip_prefix(r#"<script type="application/ld+json">"#)
                .unwrap()
                .strip_suffix("</script>")
                .unwrap(),
        )
        .unwrap()
    }

    #[test]
    fn english_organization_labels_keep_canonical_identity_and_policies() {
        let site = site();
        let ko = ld_value(organization(&site));
        let en = ld_value(organization_in(&site, true));
        assert_eq!(ko, ld_value(organization_in(&site, false)));
        assert_eq!(en["name"], "MemeCatch");
        assert_eq!(en["founder"]["name"], "Toris");
        assert_eq!(en["founder"]["jobTitle"], "Editor & independent developer");
        assert_eq!(
            en["description"],
            "MemeCatch explains Korean memes, K-pop challenges, drama quotes, and everyday slang in English and Korean by pairing origin stories with real-world usage context."
        );
        assert_eq!(ko["name"], SITE_NAME);
        assert_eq!(ko["founder"]["name"], editor::NAME);
        assert_eq!(ko["founder"]["jobTitle"], editor::ROLE);

        let mut expected = ko;
        expected["name"] = en["name"].clone();
        expected["description"] = en["description"].clone();
        expected["founder"]["name"] = en["founder"]["name"].clone();
        expected["founder"]["jobTitle"] = en["founder"]["jobTitle"].clone();
        assert_eq!(en, expected, "no identity, URL, source or policy changes");
    }

    #[test]
    fn english_articles_reference_the_same_english_publisher() {
        let site = site();
        let en = ld_value(article(&site, "/en/about", "About", None, None));
        let ko = ld_value(article(&site, "/about", "소개", None, None));
        assert_eq!(en["author"], en["publisher"]);
        assert_eq!(en["author"]["name"], "MemeCatch");
        assert_eq!(en["publisher"]["@id"], ko["publisher"]["@id"]);
        assert_eq!(ko["publisher"]["name"], SITE_NAME);
        assert_eq!(ko["author"]["name"], editor::NAME);
    }

    #[test]
    fn english_meme_schema_labels_the_same_author_and_publisher() {
        let site = site();
        let mut meme = MemeTerm {
            name: "Example meme",
            aliases: &[],
            summary: "English definition.",
            description: "",
            path: "/en/memes/example",
            category: "phrase",
            published_at: None,
            updated_at: None,
            sources: &[],
            edition: Some(TermEdition {
                code: "en",
                in_language: "en",
                site_name: "MemeCatch",
                glossary_name: "Korean meme dictionary",
                home_name: "Home",
            }),
        };
        let en = ld_value(meme_web_page(&site, &meme, june_2026()));
        meme.edition = None;
        let ko = ld_value(meme_web_page(&site, &meme, june_2026()));
        meme.edition = Some(TermEdition {
            code: "ja",
            in_language: "ja",
            site_name: "MemeCatch",
            glossary_name: "Dictionary",
            home_name: "Home",
        });
        let ja = ld_value(meme_web_page(&site, &meme, june_2026()));
        assert_eq!(en["author"]["name"], "Toris");
        assert_eq!(en["author"]["jobTitle"], "Editor & independent developer");
        assert_eq!(en["publisher"]["name"], "MemeCatch");
        assert_eq!(en["author"]["@id"], ko["author"]["@id"]);
        assert_eq!(en["publisher"]["@id"], ko["publisher"]["@id"]);
        assert_eq!(en["author"]["sameAs"], ko["author"]["sameAs"]);
        assert_eq!(ja["author"], ko["author"]);
        assert_eq!(ja["publisher"], ko["publisher"]);
    }

    #[test]
    fn breadcrumb_names_the_indexable_category_hub() {
        // The structured data of the seeded meme pgrich01 with
        // NEXT_PUBLIC_SITE_URL=http://127.0.0.1:3001.
        const EXPECTED: &str = r#"<script type="application/ld+json">{"@context":"https://schema.org","@type":"BreadcrumbList","itemListElement":[{"@type":"ListItem","position":1,"name":"밈캐치","item":"http://127.0.0.1:3001/ko"},{"@type":"ListItem","position":2,"name":"유행어·줄임말","item":"http://127.0.0.1:3001/slang"},{"@type":"ListItem","position":3,"name":"패리티 리치","item":"http://127.0.0.1:3001/memes/pgrich01-parity-rich"}]}</script>"#;
        let meme = MemeTerm {
            name: "패리티 리치",
            aliases: &[],
            summary: "",
            description: "",
            path: "/memes/pgrich01-parity-rich",
            category: "phrase",
            published_at: None,
            updated_at: None,
            sources: &[],
            edition: None,
        };
        assert_eq!(meme_breadcrumb(&site(), &meme).into_string(), EXPECTED);
    }

    #[test]
    fn web_page_escapes_markup_and_leaves_out_what_it_cannot_state() {
        let sources = [source("https://a.example.org/x", None)];
        let meme = MemeTerm {
            name: "</script><b>",
            aliases: &[],
            summary: "요약",
            description: "",
            path: "/memes/abc-x",
            category: "phrase",
            published_at: Some("2999-01-01T00:00:00+00:00"),
            updated_at: Some("not a date"),
            sources: &sources,
            edition: None,
        };
        let out = meme_web_page(&site(), &meme, june_2026()).into_string();
        // Every `<` of a value is written as a JSON escape.
        let escaped = |json: &str| json.replace('<', "\\u003c");

        assert!(!out["<script type=\"application/ld+json\">".len()..].contains("</script><b>"));
        assert!(out.contains(&escaped(r#""name":"</script><b>""#)));
        assert!(
            !out.contains("datePublished"),
            "a future date is not evidence"
        );
        assert!(!out.contains("dateModified"));
        assert!(!out.contains("citation"), "an untitled source is not cited");
        // With no description the entry is defined by its summary.
        assert!(out.contains(&escaped(
            r#""mainEntity":{"@type":"DefinedTerm","name":"</script><b>","description":"요약""#
        )));
    }

    #[test]
    fn defined_term_carries_the_first_paragraph_and_visible_aliases() {
        let aliases = ["다른 이름".to_owned(), "<별칭>".to_owned()];
        let meme = MemeTerm {
            name: "밈 제목",
            aliases: &aliases,
            summary: "카드 요약",
            description: "뜻의 첫 문장. 같은 문단의 두 번째 문장.\n\n다음 문단입니다.",
            path: "/memes/abc-x",
            category: "phrase",
            published_at: None,
            updated_at: None,
            sources: &[],
            edition: None,
        };
        let html = meme_defined_term(&site(), &meme).into_string();
        let data: serde_json::Value = serde_json::from_str(
            html.strip_prefix(r#"<script type="application/ld+json">"#)
                .unwrap()
                .strip_suffix("</script>")
                .unwrap(),
        )
        .unwrap();
        assert_eq!(data["@context"], "https://schema.org");
        assert_eq!(data["@type"], "DefinedTerm");
        assert_eq!(
            data["description"],
            "뜻의 첫 문장. 같은 문단의 두 번째 문장."
        );
        assert_eq!(data["alternateName"], serde_json::json!(aliases));
        assert_eq!(data["inDefinedTermSet"]["@type"], "DefinedTermSet");
    }

    #[test]
    fn citations_are_titled_public_links_once_per_document() {
        let hidden = SourceRow {
            hidden_from_public: Some(true),
            ..source("https://hidden.example.org/", Some("숨김"))
        };
        let sources = [
            source("https://news.example.org/a", Some("기사")),
            source("https://news.example.org/a#part", Some("같은 문서")),
            source("https://namu.wiki/w/밈", Some(" 위키 ")),
            source("https://untitled.example.org/", Some("  ")),
            source("ftp://files.example.org/", Some("링크 아님")),
            hidden,
        ];
        assert_eq!(
            citations(&sources),
            [
                "https://news.example.org/a",
                "https://namu.wiki/w/%EB%B0%88"
            ]
        );
    }

    #[test]
    fn a_stored_timestamp_is_evidence_only_when_it_has_passed() {
        let now = june_2026();
        let stored = "2026-01-05T03:04:05.678+00:00";
        assert_eq!(evidence_timestamp(Some(stored), now), Some(stored));
        assert_eq!(
            evidence_timestamp(Some("2026-06-01T00:00:01+00:00"), now),
            None
        );
        assert_eq!(evidence_timestamp(Some(""), now), None);
        assert_eq!(evidence_timestamp(None, now), None);
    }
}
