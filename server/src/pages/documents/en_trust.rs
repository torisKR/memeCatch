//! English trust and policy pages: `/en/about`, `/en/editorial`,
//! `/en/contact`, `/en/privacy`, and `/en/terms`. Each is paired with its
//! Korean counterpart via bidirectional `hreflang` and carries no ads.

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use maud::{Markup, html};

use crate::AppState;
use crate::pages::document::{self, Head, ShareImage};
use crate::pages::{editor, html_in, i18n::Locale, path_and_query};

pub const REVISED_ON: &str = "2026-12-30";
pub const TRUST_PAIRS: [(&str, &str); 5] = [
    ("/about", "/en/about"),
    ("/editorial", "/en/editorial"),
    ("/contact", "/en/contact"),
    ("/privacy", "/en/privacy"),
    ("/terms", "/en/terms"),
];

const LINK: &str = "text-accent-text underline underline-offset-2";
const HEADING: &str = "text-xl font-bold";
const SECTION: &str = "space-y-3";

pub fn pair_languages(ko_path: &str, en_path: &str) -> Vec<(String, String)> {
    vec![
        ("ko".to_owned(), ko_path.to_owned()),
        ("en".to_owned(), en_path.to_owned()),
        ("x-default".to_owned(), en_path.to_owned()),
    ]
}

struct EnPage<'a> {
    title: &'a str,
    description: &'a str,
    ko_path: &'a str,
    en_path: &'a str,
    robots: Option<&'static str>,
}

fn respond_en(state: &AppState, request: &Request, meta: EnPage<'_>, body: Markup) -> Response {
    let site = &state.pages.site;
    let locale = Locale::get("en").expect("en locale");
    let head = Head {
        title: meta.title.to_owned(),
        description: Some(meta.description.to_owned()),
        robots: meta.robots,
        canonical: Some(meta.en_path.to_owned()),
        languages: pair_languages(meta.ko_path, meta.en_path),
        edition: Some("en"),
        image: Some(ShareImage::edition_default(site, "en")),
        ads: None,
        ..Head::default()
    };
    html_in(
        StatusCode::OK,
        "public, max-age=0, s-maxage=300",
        "en",
        document::page_in(site, &head, path_and_query(request), body, locale),
    )
}

fn revision_line() -> Markup {
    html! {
        p class="mt-3 text-sm text-muted" {
            "Updated " time datetime=(REVISED_ON) { "December 30, 2026" }
        }
    }
}

pub async fn about(State(state): State<AppState>, request: Request) -> Response {
    let body = html! {
        main lang="en" dir="ltr" class="mx-auto max-w-site px-4 pb-16 pt-10 text-foreground" {
            div class="max-w-3xl" {
                h1 class="page-title" { "About MemeCatch" }
                p class="page-lede" {
                    "MemeCatch explains Korean memes, K-pop challenges, drama quotes, and everyday slang in English and Korean by pairing origin stories with real-world usage context."
                }
                (revision_line())
                div class="mt-10 space-y-10 text-base leading-relaxed" {
                    section class=(SECTION) {
                        h2 class=(HEADING) { "Why MemeCatch exists" }
                        p {
                            "Many glossaries translate a Korean phrase literally and stop there. What global readers actually need is the second half: where the joke started, whether it sounds playful or rude today, and how people adapt it in real messages."
                        }
                        p {
                            "Each entry separates verified public sources from original bilingual example chats so you can judge tone before using a phrase yourself."
                        }
                    }
                    section id="editor" class="scroll-mt-24 space-y-3 rounded-xl border border-border bg-surface p-5" {
                        h2 class=(HEADING) { "Toris" }
                        p class="text-sm font-semibold text-muted" { "Editor & independent developer" }
                        p {
                            "MemeCatch is built and edited by Toris, an independent developer based in Korea who tracks online communities, broadcasts, and short-form culture. Source verification, usage safety ratings, and correction reports are reviewed directly."
                        }
                        p {
                            a class=(LINK) href=(editor::GITHUB) target="_blank" rel="noopener noreferrer" { "GitHub profile" }
                        }
                    }
                    section class=(SECTION) {
                        h2 class=(HEADING) { "How AI is used" }
                        p {
                            "We use AI to assist with research discovery, translation drafts and checks, and bilingual example conversations. Dates, publishers, and source links are checked against primary public pages, and confirmed errors are logged on our editorial policy page."
                        }
                    }
                    section class=(SECTION) {
                        h2 class=(HEADING) { "Independence and contact" }
                        p {
                            "Advertising and optional memberships help cover hosting and research costs. Neither advertisers nor sponsors influence which memes are listed or how usage safety signals are assigned."
                        }
                        div class="context-links" {
                            a href="/en/guides" { "Read English guides" }
                            a href="/en/editorial" { "Editorial policy" }
                            a href="/en/contact" { "Contact & corrections" }
                            a href="/about" hreflang="ko" lang="ko" { "한국어 소개" }
                        }
                    }
                }
            }
        }
    };
    respond_en(
        &state,
        &request,
        EnPage {
            title: "About MemeCatch — Korean Meme Archive & Editor",
            description: "Learn how MemeCatch verifies Korean meme origins, separates real usage records from examples, uses AI transparently, and handles reader corrections.",
            ko_path: "/about",
            en_path: "/en/about",
            robots: None,
        },
        body,
    )
}

pub async fn editorial(State(state): State<AppState>, request: Request) -> Response {
    let body = html! {
        main lang="en" dir="ltr" class="mx-auto max-w-site px-4 pb-16 pt-10 text-foreground" {
            div class="max-w-3xl" {
                h1 class="page-title" { "Editorial Policy" }
                p class="page-lede" {
                    "Our inclusion criteria, source verification standards, usage safety ratings, AI disclosure, and correction process."
                }
                (revision_line())
                div class="mt-10 space-y-10 text-base leading-relaxed" {
                    section class=(SECTION) {
                        h2 class=(HEADING) { "What we include" }
                        p {
                            "We cover memes, slang, songs, drama lines, and challenges that spread through imitation or adaptation in Korean internet culture. Entries explain meaning and context clearly for readers encountering the phrase for the first time. We avoid unverified personal allegations and harassment."
                        }
                        p {
                            "To be recommended to search engines, a Korean meme entry needs verified media, at least two distinct public sources (including one non-wiki source), sufficient editorial explanation, and at least three dated public usage records showing reuse in context. Translated English pages must match the current Korean source and carry substantial English prose."
                        }
                    }
                    section class=(SECTION) {
                        h2 class=(HEADING) { "Sources and external media" }
                        p {
                            "We prioritize original broadcasts, official uploads, and independent reporting over secondary summaries. Third-party videos are linked via official embeds or source URLs rather than downloaded and re-hosted. Where external dictionary text or factual metadata (such as KMDb) is cited, attribution and license links appear on the page."
                        }
                    }
                    section id="signals" class="scroll-mt-24 space-y-3" {
                        h2 class=(HEADING) { "Usage safety signals" }
                        p { "Every meme carries a concise signal summarizing how it typically lands today:" }
                        ul class="list-disc space-y-1.5 pl-5" {
                            li { strong { "Safe to use (Green)" } " — Widely understood and generally fine in casual everyday contexts." }
                            li { strong { "Check the context (Yellow)" } " — Meaning and politeness shift sharply depending on the relationship or setting." }
                            li { strong { "Past its moment (Gray)" } " — Still recognizable, though using it now may feel dated or awkward." }
                            li { strong { "Risky to use (Red)" } " — Linked to mockery, harassment, or serious controversy. Excluded from recommendations, copyable examples, and ads." }
                        }
                    }
                    section class=(SECTION) {
                        h2 class=(HEADING) { "AI transparency" }
                        p {
                            "AI tools help draft and check translations, organize references, and write illustrative conversation pairs. Illustrative examples are separated from dated public usage records and never use private user messages."
                        }
                    }
                    section class=(SECTION) {
                        h2 class=(HEADING) { "Corrections and logs" }
                        p {
                            "Found an inaccurate translation, broken source, or outdated rating? Email us through the "
                            a class=(LINK) href="/en/contact#correction" { "correction instructions" }
                            ". We aim to respond within three business days. Full historical change records are published in the "
                            a class=(LINK) href="/editorial#corrections" hreflang="ko" lang="ko" { "Korean corrections log" }
                            "."
                        }
                    }
                    section class=(SECTION) {
                        h2 class=(HEADING) { "Advertising separation" }
                        p {
                            "Where ads appear on eligible Korean pages, they are labeled clearly and separated from navigation and media controls. English pages currently run without ads. Sponsors and advertisers have no say in editorial entries or safety ratings."
                        }
                    }
                }
            }
        }
    };
    respond_en(
        &state,
        &request,
        EnPage {
            title: "Editorial Policy — Standards, Sources & Corrections",
            description: "Read MemeCatch’s editorial standards for Korean meme inclusion, source verification, usage safety signals, AI disclosure, and reader correction logs.",
            ko_path: "/editorial",
            en_path: "/en/editorial",
            robots: None,
        },
        body,
    )
}

pub async fn contact(State(state): State<AppState>, request: Request) -> Response {
    let body = html! {
        main lang="en" dir="ltr" class="mx-auto max-w-site px-4 pb-16 pt-10 text-foreground" {
            div class="max-w-3xl" {
                h1 class="page-title" { "Contact" }
                p class="page-lede" {
                    "Send content corrections, copyright takedown requests, privacy inquiries, or partnership messages by email."
                }
                p class="mt-6 text-base leading-relaxed" {
                    a href="mailto:toris@toris.kr" class=(LINK) { "toris@toris.kr" }
                }
                p class="mt-3 text-base leading-relaxed" {
                    "We aim to reply to correction reports within three business days."
                }
                (revision_line())
                section class="mt-10" {
                    h2 class=(HEADING) { "What to include in your email" }
                    dl class="mt-4 space-y-5 text-base leading-relaxed" {
                        div id="correction" class="scroll-mt-24" {
                            dt class="font-bold" { "Correction report" }
                            dd class="mt-1 text-muted" {
                                "Use “Correction” in the subject line and include the page URL, the detail to fix, and a public source link supporting the change. Verified updates are recorded in our editorial corrections log."
                            }
                        }
                        div id="rights" class="scroll-mt-24" {
                            dt class="font-bold" { "Copyright or likeness takedown" }
                            dd class="mt-1 text-muted" {
                                "Share the page URL, the specific link or embedded material in question, and proof of ownership or representation. Once reviewed, we remove or update the item and confirm by email."
                            }
                        }
                        div {
                            dt class="font-bold" { "Privacy requests" }
                            dd class="mt-1 text-muted" {
                                "For account deletion or data access requests, follow our "
                                a class=(LINK) href="/en/privacy" { "Privacy Policy" }
                                " and email the same address."
                            }
                        }
                        div {
                            dt class="font-bold" { "Partnerships & press" }
                            dd class="mt-1 text-muted" {
                                "Include your organization name, proposal, and preferred timeline. Usage safety signals and editorial coverage remain independent of partnerships."
                            }
                        }
                    }
                }
                div class="context-links mt-10" {
                    a href="/en/about" { "About MemeCatch" }
                    a href="/en/editorial" { "Editorial policy" }
                    a href="/contact" hreflang="ko" lang="ko" { "한국어 문의" }
                }
            }
        }
    };
    respond_en(
        &state,
        &request,
        EnPage {
            title: "Contact MemeCatch — Corrections, Rights & Inquiries",
            description: "Contact MemeCatch by email for meme translation corrections, copyright takedown requests, privacy inquiries, or partnerships with a 3-business-day SLA.",
            ko_path: "/contact",
            en_path: "/en/contact",
            robots: None,
        },
        body,
    )
}

pub async fn privacy(State(state): State<AppState>, request: Request) -> Response {
    let body = html! {
        main lang="en" dir="ltr" class="mx-auto max-w-site px-4 pb-16 pt-10 text-foreground" {
            h1 class="page-title" { "Privacy Policy" }
            p class="mt-2 text-sm text-muted" {
                "Updated " time datetime=(REVISED_ON) { "December 30, 2026" }
                " · Korean version effective December 30, 2026"
            }
            div class="mt-8 max-w-3xl space-y-8 text-base leading-relaxed" {
                section {
                    h2 class=(HEADING) { "1. Information we collect" }
                    ul class="mt-3 list-disc space-y-1.5 pl-5" {
                        li { strong { "Email sign-up:" } " email address, hashed password (never stored in plain text), and nickname." }
                        li { strong { "Social sign-in (Google / Kakao):" } " email address, provider identifier, and display nickname." }
                        li { strong { "TikTok sign-in:" } " one-way hashed app identifier, display name, and avatar. Email is not provided, and access tokens used to import optional public videos are not stored." }
                        li { strong { "Service activity:" } " saved memes, submissions, comments, category interests, and pseudonymous session identifiers for page, link, and video-play events." }
                        li { strong { "Optional memberships (MemeCatch Plus):" } " checkout runs on Groble (groble.im). Card details never reach MemeCatch; we store only order/subscription identifiers, status, amount, timestamps, and renewal date." }
                        li { strong { "Technical logs:" } " access logs, essential login session cookies, and optional analytics cookies processed on Oracle Cloud infrastructure." }
                    }
                }
                section {
                    h2 class=(HEADING) { "2. How we use information" }
                    ul class="mt-3 list-disc space-y-1.5 pl-5" {
                        li { "Authenticate accounts, keep sessions active, and prevent abuse." }
                        li { "Review community submissions and provide saved collections." }
                        li { "Measure which guides and meme entries help readers, without sending search queries or copied text into analytics events." }
                        li { "Respond to support, privacy, and past membership inquiries." }
                    }
                }
                section {
                    h2 class=(HEADING) { "3. Retention and deletion" }
                    p class="mt-3" {
                        "Personal data is deleted promptly after account deletion, except records that must be retained under applicable law (for example, access logs under Korean telecommunications rules and required payment history). Electronic copies in encrypted backups expire on the backup rotation schedule."
                    }
                }
                section {
                    h2 class=(HEADING) { "4. Service providers and international transfers" }
                    p class="mt-3" { "MemeCatch works with the following infrastructure and feature providers over HTTPS:" }
                    ul class="mt-3 list-disc space-y-1.5 pl-5" {
                        li { strong { "Oracle Corporation (Tokyo, Japan):" } " web server and database hosting." }
                        li { strong { "Cloudflare, Inc. (global / US):" } " CDN, security proxy, image storage/encrypted backups (R2), and transactional email delivery." }
                        li { strong { "Google LLC (US):" } " Google sign-in and AdSense (where enabled on eligible Korean pages)." }
                        li { strong { "PostHog, Inc. (US Cloud, United States; privacy@posthog.com):" } " usage analytics and product improvement: page paths without query strings, usage events, clicks and scrolls, session recordings, performance and error data, survey or support replies you submit, referring address, browser and device information, IP address, a pseudonymous visitor ID, your account ID when you are signed in, and the chatbot’s model, response time, and token counts. Retained for up to 2 years; session recordings for 30 days." }
                        li { strong { "TikTok (US / Singapore):" } " optional sign-in and user-selected public video imports." }
                        li { strong { "OpenRouter, Inc. (US):" } " generating responses to questions typed in the meme chatbot." }
                        li { strong { "Kakao Corp. (Korea) & Groble (Korea):" } " Kakao sign-in and MemeCatch Plus payment processing." }
                    }
                }
                section {
                    h2 class=(HEADING) { "5. Cookies, analytics, and advertising" }
                    p class="mt-3" {
                        "Essential cookies keep you signed in. Optional analytics use PostHog and a pseudonymous cookie (mc_growth_session, up to 30 days). Copied sentences, clipboard contents, and raw search queries are never included in analytics payloads."
                    }
                    p class="mt-3" {
                        "PostHog receives page views, page leaves, usage events, clicks and scrolls, loading performance, and errors. When you are signed in it also receives your account ID, never your email address or nickname. Outside Europe it records sessions (the screen and pointer or touch movements) to find problems: typed input is masked, and the account menu, chatbot conversation, search terms, membership status, My page, support, submission, post-writing, meme studio, onboarding, and password-reset screens are not recorded."
                    }
                    p class="mt-3" {
                        "If your browser’s time zone is in Europe (the EEA, UK, or Switzerland), PostHog stores nothing on your device and does not record sessions or show surveys, support chat, or product tours. Elsewhere it keeps a visitor ID and visit details in your browser’s storage. When the meme chatbot answers, we send the model, response time, token counts, and whether it failed, never your question or the answer."
                    }
                    div class="my-5 rounded-xl border border-border bg-surface p-4" id="usage-stats" {
                        h3 class="text-lg font-bold" { "Usage statistics in this browser" }
                        p class="mt-2" { "Turning statistics off stops PostHog and MemeCatch’s own optional usage statistics in this browser, and removes the stored traffic source and what PostHog stored. Records already counted, processing needed for sign-in, payment, and security, and your Google ad consent settings are managed separately. Clearing site data resets this choice." }
                        div hidden data-measurement-prefs class="mt-3" {
                            button type="button" data-measurement-toggle class="ph-no-capture inline-flex min-h-11 items-center rounded-xl border border-border bg-surface-2 px-4 font-bold text-foreground" {}
                            p role="status" class="mt-2 text-sm text-muted" {}
                        }
                    }
                    p class="mt-3" {
                        "Eligible Korean pages may use Google AdSense, which can place or read cookies and use device identifiers to serve and measure ads. English pages currently exclude ad loaders and ad slots. You can manage personalized ad preferences at "
                        a href="https://adssettings.google.com" target="_blank" rel="noopener noreferrer" class=(LINK) { "Google Ad Settings" }
                        " and read how Google uses partner data at "
                        a href="https://policies.google.com/technologies/partner-sites?hl=en" target="_blank" rel="noopener noreferrer" class=(LINK) { "Google Partner Sites Policy" }
                        ". Where ads are enabled, Google’s consent message applies for visitors in the EEA, UK, and Switzerland."
                    }
                    p class="mt-3" { "MemeCatch is intended for a general audience and is not directed to children." }
                }
                section {
                    h2 class=(HEADING) { "6. Your rights and privacy contact" }
                    p class="mt-3" {
                        "You may request access, correction, deletion, or suspension of processing for your personal data at any time. For privacy inquiries, email our data protection officer (Juhwan Yu) at "
                        a href="mailto:korea@toris.kr" class=(LINK) { "korea@toris.kr" }
                        ". You may also consult the "
                        a href="/privacy" hreflang="ko" lang="ko" class=(LINK) { "Korean Privacy Policy" }
                        " for statutory dispute resolution bodies in Korea."
                    }
                }
            }
        }
    };
    respond_en(
        &state,
        &request,
        EnPage {
            title: "Privacy Policy — Data Collection, Cookies & Rights",
            description: "Understand what personal data MemeCatch collects, how cookies, analytics, and AdSense disclosures work, which providers we use, and how to exercise rights.",
            ko_path: "/privacy",
            en_path: "/en/privacy",
            robots: Some("index, follow"),
        },
        body,
    )
}

pub async fn terms(State(state): State<AppState>, request: Request) -> Response {
    let body = html! {
        main lang="en" dir="ltr" class="mx-auto max-w-site px-4 pb-16 pt-10 text-foreground" {
            h1 class="page-title" { "Terms of Service" }
            p class="mt-2 text-sm text-muted" {
                "Effective " time datetime=(REVISED_ON) { "December 30, 2026" }
                " · Korean version effective December 17, 2026"
            }
            div class="mt-8 max-w-3xl space-y-8 text-base leading-relaxed" {
                section {
                    h2 class=(HEADING) { "1. Service overview" }
                    p class="mt-3" {
                        "These terms govern your use of MemeCatch, a multilingual dictionary explaining Korean memes, slang, and internet culture alongside optional member features such as saved lists and submissions."
                    }
                }
                section {
                    h2 class=(HEADING) { "2. Accounts" }
                    ul class="mt-3 list-disc space-y-1.5 pl-5" {
                        li { "You may register with email or supported social logins (Google, Kakao, or TikTok)." }
                        li { "You may close your account at any time by contacting us." }
                        li { "Accounts involved in impersonation, abuse, or automated scraping may be restricted." }
                    }
                }
                section {
                    h2 class=(HEADING) { "3. Free access, ads, and MemeCatch Plus" }
                    ul class="mt-3 list-disc space-y-1.5 pl-5" {
                        li { "Reading dictionary entries, guides, and search results is free." }
                        li { "Hosting and research are supported by advertising (where enabled) and optional MemeCatch Plus subscriptions billed via Groble in Korean won. Ads and subscriptions never influence editorial safety ratings." }
                        li { "Subscriptions may be canceled at any time and remain active until the end of the paid period. Refunds follow applicable Korean consumer protection law and checkout disclosures." }
                    }
                }
                section {
                    h2 class=(HEADING) { "4. User submissions" }
                    ul class="mt-3 list-disc space-y-1.5 pl-5" {
                        li { "You retain copyright to memes, tips, comments, and posts you submit." }
                        li { "By submitting content, you grant MemeCatch permission to edit, summarize, translate, display, and promote it within the dictionary." }
                        li { "Content that infringes rights, promotes hate or harassment, or violates the law may be hidden or removed without prior notice." }
                    }
                }
                section {
                    h2 class=(HEADING) { "5. Prohibited conduct" }
                    ul class="mt-3 list-disc space-y-1.5 pl-5" {
                        li { "Deliberately spreading false information, spam, or unauthorized promotions." }
                        li { "Automated bulk scraping (outside public feeds and APIs) or disrupting site availability." }
                        li { "Posting personal information without consent, defamation, or copyright infringement." }
                    }
                }
                section {
                    h2 class=(HEADING) { "6. Disclaimers and liability" }
                    p class="mt-3" {
                        "Dictionary meanings, origins, and usage safety signals are reviewed editorial guidance, not legal or cultural guarantees. Except in cases of willful misconduct or gross negligence, MemeCatch is not liable for outcomes from using a phrase, third-party linked content, or service interruptions."
                    }
                }
                section {
                    h2 class=(HEADING) { "7. Governing law and contact" }
                    p class="mt-3" {
                        "These terms are governed by the laws of the Republic of Korea. Material updates are posted at least seven days before taking effect. Questions: "
                        a href="mailto:toris@toris.kr" class=(LINK) { "toris@toris.kr" }
                        ". You can also read the "
                        a href="/terms" hreflang="ko" lang="ko" class=(LINK) { "Korean Terms of Service" }
                        "."
                    }
                }
            }
        }
    };
    respond_en(
        &state,
        &request,
        EnPage {
            title: "Terms of Service — Accounts, Content & Liability",
            description: "Review MemeCatch’s Terms of Service covering free access, optional memberships, user submission rights, prohibited conduct, liability, and governing law.",
            ko_path: "/terms",
            en_path: "/en/terms",
            robots: None,
        },
        body,
    )
}
