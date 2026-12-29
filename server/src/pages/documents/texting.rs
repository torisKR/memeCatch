//! An English guide. The conversations are editorial examples, not quotations.
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use maud::html;

use crate::AppState;
use crate::pages::document::{self, Head, ShareImage};
use crate::pages::{editor, html_in, i18n::Locale, json_ld, path_and_query};

pub const PATH: &str = "/en/guides/korean-texting";
pub const DATE: &str = "2026-12-30";
const TITLE: &str = "What do ㅋㅋ and ㅎㅎ mean in Korean texts?";
const REPORT: &str = "https://www.korean.go.kr/common/download.do?c_file_name=e7dff08c-f00f-4fce-92e2-46943d91d3ef_0.pdf&file_path=reportData&o_file_name=%EC%B2%AD%EC%86%8C%EB%85%84+%EC%96%B8%EC%96%B4+%EC%82%AC%EC%9A%A9+%EC%8B%A4%ED%83%9C+%EC%97%B0%EA%B5%AC.pdf#page=36";
const LINK: &str = "text-accent-text underline underline-offset-4";

pub async fn page(State(state): State<AppState>, request: Request) -> Response {
    let site = &state.pages.site;
    let head = Head {
        title: TITLE.into(),
        description: Some("Read Korean laughter in context. Compare ㅋㅋ and ㅎㅎ in three bilingual chats and learn when a laugh might sound like teasing.".into()),
        canonical: Some(PATH.into()),
        edition: Some("en"),
        image: Some(ShareImage::edition_default(site, "en")),
        ..Head::default()
    };
    let exchanges = [
        (
            "You’re both in on the joke",
            "나 또 반대 방향 탔어",
            "I got on the train going the wrong way again.",
            "ㅋㅋㅋ 나도 어제 그랬어",
            "LOL, I did that yesterday too.",
            "Sharing your own mistake puts you on the same side. The laugh lands on the situation. Without the second sentence, your friend might wonder if you’re laughing at them.",
        ),
        (
            "You’re accepting a compliment",
            "오늘 발표 좋았어!",
            "Your presentation was great today!",
            "고마워 ㅎㅎ 엄청 떨렸어",
            "Thanks haha, I was so nervous.",
            "Here the smile takes the edge off a shy admission. A string of loud laughs could make the compliment sound like a joke. A plain thank-you works just as well.",
        ),
        (
            "Someone might need help",
            "막차 놓쳤어",
            "I missed the last train.",
            "괜찮아? 데리러 갈까?",
            "Are you okay? Want me to pick you up?",
            "Start with the question. If your friend makes a joke about the trip later, you can laugh with them then. An English “lol” and a Korean laugh can both feel cold when the problem is still happening.",
        ),
    ];
    let main = html! {
        main lang="en" class="mx-auto w-full max-w-3xl px-4 pb-16 pt-10" {
            article {
                a href="/" class=(LINK) { "MemeCatch" }
                h1 class="page-title mt-2" { (TITLE) }
                p class="mt-3 text-sm text-muted" {
                    "By MemeCatch · " time datetime=(DATE) { "December 30, 2026" }
                }
                (json_ld::article(site, PATH, TITLE, Some(DATE), Some(DATE)))
                p class="page-lede" {
                    span lang="ko" { "ㅋㅋ" } " usually marks laughter, much like “lol” in English. "
                    span lang="ko" { "ㅎㅎ" } " often reads as a softer chuckle or a smile. Both can signal amusement or soften an awkward reply. Read the message before the laugh to tell which meaning fits."
                }
                h2 class="mt-8 text-xl font-bold" { "Why are there no vowels?" }
                p class="mt-3 leading-relaxed" {
                    "The characters are Korean consonants. The " span lang="ko" { "ㅋ" }
                    " in " span lang="ko" { "크크" } " (keu-keu) and the " span lang="ko" { "ㅎ" }
                    " in " span lang="ko" { "하하" } " (ha-ha) stand in for the sounds of laughter. "
                    "A " a class=(LINK) href=(REPORT) { "2005 study of Korean online writing" }
                    " documented this shorthand in student messages. The spelling has a history. The tone still depends on who is texting whom."
                }
                h2 class="mt-8 text-xl font-bold" { "Which reply fits the conversation?" }
                p class="mt-3 leading-relaxed" { "These original examples use casual speech between friends. The English lines translate the intent of each reply." }
                @for (title, line, meaning, reply, gloss, note) in exchanges {
                    section class="mt-6 border-t border-border pt-5" {
                        h3 class="text-lg font-bold" { (title) }
                        dl class="context-practice" {
                            dt lang="ko" class="font-semibold" { (line) }
                            dd { (meaning) }
                            dt lang="ko" class="mt-3 font-semibold" { (reply) }
                            dd { (gloss) }
                        }
                        p class="mt-3 leading-relaxed" { (note) }
                    }
                }
                h2 class="mt-8 text-xl font-bold" { "Does adding more letters make it funnier?" }
                p class="mt-3 leading-relaxed" {
                    "Extra letters can make a laugh feel bigger. There’s no fixed scale. Compare an unusually short reply with how that friend normally writes. In a first message to a teacher or a new colleague, a complete sentence leaves less room for a misunderstanding."
                }
                h2 class="mt-8 text-xl font-bold" { "Sources and editing" }
                p class="mt-3 leading-relaxed" {
                    "For the history, see the National Institute of Korean Language’s "
                    a class=(LINK) href=(REPORT) { "study of youth language, p. 26 (Korean PDF)" }
                    ". For more examples of tone, see " a class=(LINK) href="https://hangul.openblog.com/en/lesson/n-texting" { "OpenHangul’s texting lesson" }
                    ". The sample chats and suggested replies were written for this guide with AI assistance."
                }
                div class="context-links mt-4" {
                    a href="/en/explore" { "Explore Korean memes" }
                    a href="/editorial" { "Editorial policy (Korean)" }
                    a href=(editor::URL) { "About the editor (Korean)" }
                    a href="/contact" { "Suggest a correction (Korean)" }
                }
            }
        }
    };
    html_in(
        StatusCode::OK,
        "public, max-age=0, s-maxage=300",
        "en",
        document::page_in(
            site,
            &head,
            path_and_query(&request),
            main,
            Locale::get("en").unwrap(),
        ),
    )
}
