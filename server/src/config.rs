//! Runtime configuration, read once at startup from the environment.
//!
//! The names are those of `docker-compose.yml`. Compose passes unset optional values as empty strings, so an empty optional
//! value means "not set" unless noted otherwise.

use std::fmt;

use axum::http::uri::{Authority, Scheme, Uri};

const DEFAULT_PORT: u16 = 3000;
const DEFAULT_SITE_URL: &str = "https://catchmeme.com";
const DEFAULT_DB_POOL_MAX: u32 = 4;
const DEFAULT_LOCAL_OBJECT_STORAGE_DIR: &str = "/tmp/memecatch-objects";

/// A value that must never reach logs. `Debug` prints a placeholder.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(***)")
    }
}

/// R2 is configured only when all four values are set, as in
/// `lib/object-storage.ts`. Otherwise storage falls back to the local directory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R2Config {
    pub account_id: String,
    pub access_key_id: String,
    pub secret_access_key: Secret,
    pub bucket: String,
}

/// What `POST /api/admin/meme-studio` reads from the environment, as the
/// TypeScript and the AWS SDK read it (lib/meme-studio-bedrock.server.ts).
/// Values are kept as given: the route checks them per request, as the
/// TypeScript does.
#[derive(Clone, Debug, Default)]
pub struct BedrockStudioConfig {
    /// `BEDROCK_MEME_STUDIO_ENABLED === "true"`.
    pub enabled: bool,
    /// `BEDROCK_MEME_STUDIO_INPUT_NANO_USD_PER_TOKEN` and the output rate.
    pub input_rate: Option<String>,
    pub output_rate: Option<String>,
    /// `AWS_REGION?.trim()`, empty as unset.
    pub region: Option<String>,
    /// The SDK's environment credentials: both keys non-empty, and the
    /// session token when set. No other credential source is read.
    pub access_key_id: Option<String>,
    pub secret_access_key: Option<Secret>,
    pub session_token: Option<Secret>,
    /// `AWS_ENDPOINT_URL_BEDROCK_RUNTIME`, else `AWS_ENDPOINT_URL`, as the
    /// SDK reads them; unset is `https://bedrock-runtime.<region>.amazonaws.com`.
    pub endpoint_url: Option<String>,
}

/// The variables the OpenRouter calls read: the meme chat
/// (lib/meme-chat.server.ts) and the MPE evidence draft
/// (lib/mpe/openrouter.server.ts). Kept as given; each route checks them as
/// its TypeScript does.
#[derive(Clone, Debug, Default)]
pub struct OpenRouterConfig {
    /// `OPENROUTER_API_KEY` as set (each route trims it).
    pub api_key: Option<Secret>,
    /// `OPENROUTER_BASE_URL` as set.
    pub base_url: Option<String>,
    /// `OPENROUTER_MPE_MODEL` as set.
    pub mpe_model: Option<String>,
    /// `MEME_CHAT_GENERATION_ENABLED` as set.
    pub chat_generation: Option<String>,
    /// `MEME_CHAT_PROVIDER` as set.
    pub chat_provider: Option<String>,
    /// For tests only: `AXUM_TEST_OPENROUTER_ORIGIN`, an
    /// `http://127.0.0.1:<port>` or `http://localhost:<port>` that receives
    /// the requests meant for `https://openrouter.ai`. Nothing else is taken,
    /// so it cannot send them to another host.
    pub test_origin: Option<String>,
}

/// A loopback `http://host:port` with nothing after it, as written.
fn loopback_origin(raw: &str) -> Option<String> {
    loopback_origin_with(raw, "http")
}

/// A loopback `<scheme>://host:port` with nothing after it.
fn loopback_origin_with(raw: &str, scheme: &str) -> Option<String> {
    let url = url::Url::parse(raw).ok()?;
    let loopback = matches!(url.host_str(), Some("127.0.0.1" | "localhost"));
    let bare = url.path() == "/" && url.query().is_none() && url.fragment().is_none();
    (url.scheme() == scheme
        && loopback
        && url.port().is_some()
        && bare
        && url.username().is_empty())
    .then(|| url.origin().ascii_serialization())
}

/// The radar connectors of `lib/trend/radar-platform-connectors.server.ts`,
/// each variable exactly as the environment holds it: the TypeScript trims
/// some and splits others untrimmed.
#[derive(Clone, Debug, Default)]
pub struct RadarConfig {
    pub x_terms: Option<String>,
    pub x_bearer_token: Option<Secret>,
    pub threads_terms: Option<String>,
    pub threads_access_token: Option<Secret>,
    pub instagram_hashtags: Option<String>,
    pub instagram_access_token: Option<Secret>,
    pub instagram_user_id: Option<String>,
    pub graph_api_version: Option<String>,
    /// For tests only: `AXUM_TEST_RADAR_ORIGIN`, a loopback `http://host:port`
    /// that receives the requests meant for `https://api.x.com`,
    /// `https://graph.threads.com` and `https://graph.facebook.com`, under
    /// `/<host>/<path>`.
    pub test_origin: Option<String>,
}

/// The variables the ChatGPT connector routes read (routes/mcp.rs), as set.
#[derive(Clone, Debug, Default)]
pub struct McpConfig {
    /// `MCP_EVENT_RETRY_TOKEN`: a second bearer for the retry cron.
    pub retry_token: Option<String>,
    /// `MCP_GITHUB_WEBHOOK_SECRET`: the GitHub webhook signing secret.
    pub github_secret: Option<String>,
    /// `MCP_EVENT_STATE_KEY`, only to warn that it is set: the stateful
    /// routes answer as without it.
    pub state_key: Option<String>,
    /// For tests only: `AXUM_TEST_MCP_ORIGIN`, a loopback `http://host:port`
    /// that receives the requests meant for `https://catchmeme.com` and
    /// `https://chatgpt.com`.
    pub test_origin: Option<String>,
}

/// The GA4 Data API credentials, untrimmed: `getAdminGA4Report` checks them.
#[derive(Clone, Debug, Default)]
pub struct Ga4Config {
    pub property_id: Option<String>,
    pub email: Option<String>,
    pub private_key: Option<Secret>,
}

/// MemeCatch Plus through Groble (`routes/plus.rs`), as set.
#[derive(Clone, Debug, Default)]
pub struct GrobleConfig {
    /// `GROBLE_WEBHOOK_SECRET`: the key Groble signs its events with.
    pub webhook_secret: Option<Secret>,
    /// `GROBLE_PLUS_PRODUCT_ID`: `content.id` of the Plus product. Events of
    /// the store's other products are ignored.
    pub product_id: Option<String>,
    /// `GROBLE_PLUS_PAYMENT_URL`: the product's payment window, on groble.im.
    pub payment_url: Option<String>,
    /// `GROBLE_PLUS_PRICE_KRW`: the monthly price `/plus` shows.
    pub price_krw: Option<u32>,
}

impl GrobleConfig {
    /// The payment window, once everything a payment needs is set.
    pub fn checkout_url(&self) -> Option<&str> {
        self.webhook_secret.as_ref()?;
        self.product_id.as_ref()?;
        self.price_krw?;
        self.payment_url.as_deref()
    }
}

#[derive(Clone, Debug)]
pub struct Config {
    /// `DATABASE_URL`. Holds the password, hence `Secret`.
    pub database_url: Secret,
    /// `PORT`, default 3000.
    pub port: u16,
    /// `RELEASE_SHA`, trimmed. `None` when unset or blank.
    pub release_sha: Option<String>,
    /// `NEXT_PUBLIC_SITE_URL`, default `https://catchmeme.com`.
    pub site_url: String,
    /// `NEXT_PUBLIC_SITE_URL` as given, `None` when unset. For code whose
    /// default is not `site_url`'s (`app/(default)/memes/random/route.ts`,
    /// `signedObjectUrl` in `lib/object-storage.ts`).
    pub site_url_env: Option<String>,
    /// `CSP_ENFORCE`: anything except the exact string `false` enforces.
    pub csp_enforce: bool,
    /// `CSP_REPORT_URI`. Unset: `<site_url>/api/csp-report`. Set but empty:
    /// `None`, reporting off. This one keeps the unset/empty distinction that
    /// `next.config.ts` has (`??`).
    pub csp_report_uri: Option<String>,
    /// `BETTER_AUTH_SECRET`, required (as in `docker-compose.yml`) and kept
    /// exactly as given: better-auth signs session cookies with the untouched
    /// value (`lib/auth/server.ts`). `lib/object-storage.ts` trims it for its
    /// fallback, and so does the storage module.
    pub better_auth_secret: Secret,
    /// better-auth's `useSecureCookies`: `NODE_ENV === "production"`. It decides which
    /// session cookie name is read. Unset counts as production: a container
    /// that forgets `NODE_ENV` must not accept the unprefixed cookie. Always
    /// equal to `node_env_production`.
    pub use_secure_cookies: bool,
    /// `CRON_SECRET` exactly as given; `None` when unset or empty. Four cron
    /// routes compare it untouched and one trims it first; the cron guards
    /// in `auth.rs` name them.
    pub cron_secret: Option<Secret>,
    /// `R2_ACCOUNT_ID`, `R2_ACCESS_KEY_ID`, `R2_SECRET_ACCESS_KEY`, `R2_BUCKET`.
    pub r2: Option<R2Config>,
    pub bedrock_studio: BedrockStudioConfig,
    pub openrouter: OpenRouterConfig,
    pub mcp: McpConfig,
    pub groble: GrobleConfig,
    /// `MEME_SEMANTIC_SEARCH_ENABLED === "true"`.
    pub semantic_search_enabled: bool,
    /// `flags.communityEnabled` of lib/flags.ts: `NEXT_PUBLIC_COMMUNITY_ENABLED`
    /// is anything but `false` (`deploy/build.env`). /rankings shows its beta
    /// notice when it is off.
    pub community_enabled: bool,
    /// `flags.submissionsOpen`: `NEXT_PUBLIC_SUBMISSIONS_OPEN` is anything but
    /// `false`.
    pub submissions_open: bool,
    /// `MEME_EMBEDDING_URL` as given.
    pub embedding_url: Option<String>,
    /// `MEME_EMBEDDING_RUNTIME === "bundled"`.
    pub embedding_runtime_bundled: bool,
    /// `MEME_EMBEDDING_REINDEX_ENABLED === "true"`.
    pub embedding_reindex_enabled: bool,
    /// Host and port of `MEME_EMBEDDER_URL` (plain `http://host:port`): the
    /// embedding model's own service (`memecatch-server embedder`). Unset,
    /// the two embedding routes answer without a model (`routes/embeddings.rs`).
    pub embedder: Option<Authority>,
    /// `OBJECT_SIGNING_SECRET`, trimmed. The TS code falls back to
    /// `BETTER_AUTH_SECRET` when this is unset; that fallback belongs to the
    /// storage module.
    pub object_signing_secret: Option<Secret>,
    /// `LOCAL_OBJECT_STORAGE_DIR`, default `/tmp/memecatch-objects`.
    pub local_object_storage_dir: String,
    /// `MEMECATCH_SIGNING_SECRET`, trimmed; `None` when unset or blank
    /// (`signingSecret()` in `lib/auth/signing-secret.ts`). It keys the view
    /// counter and the analytics session cookie. The routes that need it are
    /// registered only when it is set (`routes/tracking.rs`).
    pub signing_secret: Option<Secret>,
    /// `AXUM_PUBLIC_DIR`: the site's `public/` folder, served by
    /// `public_files.rs` (Dockerfile.server sets it); unset, none is served.
    pub public_dir: Option<String>,
    /// `AXUM_DB_POOL_MAX`, default 4: the size of the main pool. The deadline
    /// pool holds 2 more, so this server can open `AXUM_DB_POOL_MAX` + 2
    /// connections. Postgres allows 30 in total and the worker and the backup
    /// share them.
    pub db_pool_max: u32,
    /// `NEXT_PUBLIC_GA_ID`: the Google Analytics tag the pages load. `None`
    /// loads no analytics.
    pub ga_id: Option<String>,
    /// `NEXT_PUBLIC_POSTHOG_KEY`: the public PostHog project token the pages
    /// use. `None` loads no PostHog.
    pub posthog_key: Option<String>,
    /// `NEXT_PUBLIC_POSTHOG_HOST`: where the pages send PostHog events.
    pub posthog_host: Option<String>,
    /// `NEXT_PUBLIC_ADSENSE_CLIENT`: the `google-adsense-account` meta of
    /// pages, and the client of the ad loader.
    pub adsense_client: Option<String>,
    /// `ADS_LOADER=on` enables the new loader on eligible pages.
    pub ads_loader: bool,
    /// `ADS_SLOTS=on` enables manual placements.
    pub ads_slots: bool,
    pub adsense_slot_inarticle: Option<String>,
    pub adsense_slot_display: Option<String>,
    /// `PUBLISH_GUARD=off` disables publication validation.
    pub publish_guard: bool,
    /// `BETTER_AUTH_URL`, trimmed; `None` when unset or blank. better-auth's
    /// `baseURL` is this or `SITE_URL` (lib/auth/server.ts:64), and its origin
    /// is a trusted origin of the sign-out check.
    pub better_auth_url: Option<String>,
    /// `AUTH_EMAIL_WEBHOOK?.trim()`, unset when empty: where the
    /// verification and reset mail is posted (lib/auth/server.ts).
    pub auth_email_webhook: Option<String>,
    /// `GA4_PROPERTY_ID`, `GA4_SERVICE_ACCOUNT_EMAIL` and
    /// `GA4_SERVICE_ACCOUNT_PRIVATE_KEY` as the environment holds them, for
    /// the operator's GA4 report (`pages/admin/ga4.rs`).
    pub ga4: Ga4Config,
    /// `OPENAI_API_KEY?.trim()` and `OPENAI_REVIEW_BASE_URL?.trim()`, each
    /// unset when empty, for the operator's GPT drafts
    /// (`routes/admin/openai.rs`).
    pub openai_api_key: Option<Secret>,
    pub openai_review_base_url: Option<String>,
    /// `BETTER_AUTH_TRUSTED_ORIGINS` split on `,` as better-auth splits it
    /// (dist/context/helpers.mjs:83-84), untrimmed, empty entries dropped.
    pub better_auth_trusted_origins: Vec<String>,
    /// better-auth's `isProduction`, which turns its rate limiter on
    /// (dist/context/create-context.mjs:172). `NODE_ENV` is `production` or
    /// unset, the same reading as `use_secure_cookies`, so the cookies and the
    /// limiter never disagree.
    pub node_env_production: bool,
    /// The saved-state email delivery of `lib/trend/outbox.server.ts`.
    pub saved_state_email: SavedStateEmail,
    /// `AXUM_EXTRA_CA_CERTS`: a PEM file of root certificates that outbound
    /// HTTPS trusts besides the Mozilla roots compiled in. The Axum
    /// counterpart of `NODE_EXTRA_CA_CERTS`, for a provider behind a private
    /// CA or a test stub. `None`, the production case, trusts only the roots.
    pub extra_ca_certs: Option<String>,
    /// The connectors `/api/cron/trend-pulse` collects from.
    pub radar: RadarConfig,
    /// For tests only: `AXUM_TEST_OG_ORIGIN`, a loopback `http://host:port`
    /// that receives the share cards' requests for `https://i.ytimg.com`,
    /// under `/i.ytimg.com/<path>`.
    pub og_test_origin: Option<String>,
    /// `INDEXNOW_DISABLED === "1"` (lib/indexnow.server.ts).
    pub indexnow_disabled: bool,
    /// `INDEXNOW_KEY`, validated before it can become a root text file.
    pub indexnow_key: Option<Secret>,
    /// `DAUM_WEBMASTER_PIN`, restricted to one robots.txt comment line.
    pub daum_webmaster_pin: Option<Secret>,
    /// For tests only: `AXUM_TEST_INDEXNOW_ORIGIN`, a loopback
    /// `https://host:port` (its certificate from `AXUM_EXTRA_CA_CERTS`) that
    /// receives the submissions meant for `https://api.indexnow.org`. With it
    /// the admin actions submit whatever the site address is.
    pub indexnow_test_origin: Option<String>,
    /// `GOOGLE_CLIENT_ID` and `GOOGLE_CLIENT_SECRET`, both trimmed and set,
    /// or `None`: lib/auth/server.ts registers Google only with both.
    pub google: Option<OAuthClient>,
    /// `KAKAO_CLIENT_ID` and `KAKAO_CLIENT_SECRET`, the same way.
    pub kakao: Option<OAuthClient>,
    /// The TikTok login of `app/auth/tiktok` (lib/tiktok-auth.server.ts).
    pub tiktok: TikTokClient,
    /// `AXUM_TEST_OAUTH_ORIGIN`, tests only: a loopback `http://host:port`
    /// that replaces Google's, Kakao's and TikTok's origin in the token and profile
    /// requests, so a test can stand in for them. Nothing else is taken, so
    /// it cannot send them to another host. Never set in a deployment
    /// (docker-compose.axum.yml leaves it out).
    pub test_oauth_origin: Option<String>,
    /// `YOUTUBE_API_KEY` exactly as given; `None` when unset or empty, as
    /// `apiKey()` of lib/sources/youtube.server.ts reads it.
    pub youtube_api_key: Option<Secret>,
    /// `AXUM_TEST_OEMBED_ORIGIN`, tests only: a loopback `http://host:port`
    /// that receives the oEmbed and YouTube Data API requests
    /// (`src/oembed`), under `/<host><path>`.
    pub oembed_test_origin: Option<String>,
    /// `COUPANG_ACCESS_KEY`, `COUPANG_SECRET_KEY` and `COUPANG_SUB_ID`, all
    /// three or `None`: 밈 상품 (`goods.rs`) is not refreshed without them.
    pub coupang: Option<CoupangKeys>,
}

/// Coupang Partners Open API keys and the channel id registered for this site.
#[derive(Clone, Debug)]
pub struct CoupangKeys {
    pub access_key: Secret,
    pub secret_key: Secret,
    pub sub_id: String,
}

fn coupang_keys(lookup: &impl Fn(&str) -> Option<String>) -> Option<CoupangKeys> {
    let set = |name: &str| lookup(name).filter(|value| !value.is_empty());
    Some(CoupangKeys {
        access_key: Secret::new(set("COUPANG_ACCESS_KEY")?),
        secret_key: Secret::new(set("COUPANG_SECRET_KEY")?),
        sub_id: set("COUPANG_SUB_ID")?,
    })
}

/// An OAuth client of a provider.
#[derive(Clone, Debug)]
pub struct OAuthClient {
    pub client_id: String,
    pub client_secret: Secret,
}

/// `TIKTOK_CLIENT_KEY`, `TIKTOK_CLIENT_SECRET` and `TIKTOK_REDIRECT_URI` as
/// lib/tiktok-auth.server.ts reads them: untrimmed, each on its own, an
/// empty value the same as an unset one (the TypeScript tests truthiness).
#[derive(Clone, Debug, Default)]
pub struct TikTokClient {
    pub client_key: Option<String>,
    pub client_secret: Option<Secret>,
    pub redirect_uri: Option<String>,
}

fn tiktok_client(lookup: &impl Fn(&str) -> Option<String>) -> TikTokClient {
    let set = |name: &str| lookup(name).filter(|value| !value.is_empty());
    TikTokClient {
        client_key: set("TIKTOK_CLIENT_KEY"),
        client_secret: set("TIKTOK_CLIENT_SECRET").map(Secret::new),
        redirect_uri: set("TIKTOK_REDIRECT_URI"),
    }
}

/// `<PREFIX>_CLIENT_ID` and `<PREFIX>_CLIENT_SECRET?.trim()`, when both are
/// set (`googleProvider()` and `kakaoPlugin()` of lib/auth/server.ts).
fn oauth_client(optional: &impl Fn(&str) -> Option<String>, prefix: &str) -> Option<OAuthClient> {
    Some(OAuthClient {
        client_id: optional(&format!("{prefix}_CLIENT_ID"))?,
        client_secret: Secret::new(optional(&format!("{prefix}_CLIENT_SECRET"))?),
    })
}

/// `PLUS_DIGEST_DELIVERY_URL`, `PLUS_DIGEST_DELIVERY_TOKEN` and
/// `PLUS_DIGEST_FROM_EMAIL` exactly as the environment holds them (empty when
/// unset). `runSavedStateChangeEmails` reads them untrimmed and treats an
/// empty value as unset.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SavedStateEmail {
    pub delivery_url: String,
    pub delivery_token: Secret,
    pub from_email: String,
}

fn bedrock_studio(lookup: &impl Fn(&str) -> Option<String>) -> BedrockStudioConfig {
    let set = |name: &str| lookup(name).filter(|value| !value.is_empty());
    BedrockStudioConfig {
        enabled: lookup("BEDROCK_MEME_STUDIO_ENABLED").as_deref() == Some("true"),
        input_rate: lookup("BEDROCK_MEME_STUDIO_INPUT_NANO_USD_PER_TOKEN"),
        output_rate: lookup("BEDROCK_MEME_STUDIO_OUTPUT_NANO_USD_PER_TOKEN"),
        region: lookup("AWS_REGION")
            .map(|region| region.trim().to_owned())
            .filter(|region| !region.is_empty()),
        access_key_id: set("AWS_ACCESS_KEY_ID"),
        secret_access_key: set("AWS_SECRET_ACCESS_KEY").map(Secret::new),
        session_token: set("AWS_SESSION_TOKEN").map(Secret::new),
        endpoint_url: set("AWS_ENDPOINT_URL_BEDROCK_RUNTIME").or_else(|| set("AWS_ENDPOINT_URL")),
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct ConfigError(String);

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid configuration: {}", self.0)
    }
}

impl std::error::Error for ConfigError {}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|name| std::env::var(name).ok())
    }

    /// `lookup` returns the raw value of a variable, or `None` when it is unset.
    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        // Trimmed and non-empty, or None.
        let optional = |name: &str| {
            lookup(name)
                .map(|value| value.trim().to_owned())
                .filter(|value| !value.is_empty())
        };

        let mut problems = Vec::new();
        let mut required = |name: &str| {
            optional(name).unwrap_or_else(|| {
                problems.push(format!("{name} is required"));
                String::new()
            })
        };
        let database_url = required("DATABASE_URL");
        // Kept as given: better-auth signs with the untouched value.
        let better_auth_secret = lookup("BETTER_AUTH_SECRET").unwrap_or_default();
        if better_auth_secret.trim().is_empty() {
            problems.push("BETTER_AUTH_SECRET is required".to_owned());
        }

        let port = match optional("PORT") {
            None => DEFAULT_PORT,
            Some(raw) => raw.parse().unwrap_or_else(|_| {
                problems.push(format!("PORT must be a port number, got {raw:?}"));
                DEFAULT_PORT
            }),
        };
        let db_pool_max = match optional("AXUM_DB_POOL_MAX") {
            None => DEFAULT_DB_POOL_MAX,
            Some(raw) => match raw.parse() {
                Ok(max) if max >= 1 => max,
                _ => {
                    problems.push(format!(
                        "AXUM_DB_POOL_MAX must be a positive integer, got {raw:?}"
                    ));
                    DEFAULT_DB_POOL_MAX
                }
            },
        };

        // Tests only: a loopback `http://host:port`, refused otherwise.
        let mut test_origin = |name: &str| {
            let raw = optional(name)?;
            let origin = loopback_origin(&raw);
            if origin.is_none() {
                problems.push(format!(
                    "{name} must be http://127.0.0.1:<port> or http://localhost:<port>, got {raw:?}"
                ));
            }
            origin
        };
        let openrouter_test_origin = test_origin("AXUM_TEST_OPENROUTER_ORIGIN");
        let radar_test_origin = test_origin("AXUM_TEST_RADAR_ORIGIN");
        let mcp_test_origin = test_origin("AXUM_TEST_MCP_ORIGIN");
        let test_oauth_origin = test_origin("AXUM_TEST_OAUTH_ORIGIN");
        let oembed_test_origin = test_origin("AXUM_TEST_OEMBED_ORIGIN");
        let og_test_origin = test_origin("AXUM_TEST_OG_ORIGIN");

        let embedder_url = optional("MEME_EMBEDDER_URL");
        let embedder = embedder_url.as_deref().and_then(parse_authority);
        if let (Some(raw), None) = (&embedder_url, &embedder) {
            problems.push(format!(
                "MEME_EMBEDDER_URL must look like http://host:port with no path, got {raw:?}"
            ));
        }

        let indexnow_test = optional("AXUM_TEST_INDEXNOW_ORIGIN");
        let indexnow_test_origin = indexnow_test
            .as_deref()
            .and_then(|raw| loopback_origin_with(raw, "https"));
        if let (Some(raw), None) = (&indexnow_test, &indexnow_test_origin) {
            problems.push(format!(
                "AXUM_TEST_INDEXNOW_ORIGIN must be https://127.0.0.1:<port> or https://localhost:<port>, got {raw:?}"
            ));
        }

        if !problems.is_empty() {
            return Err(ConfigError(problems.join("; ")));
        }

        let site_url_env = lookup("NEXT_PUBLIC_SITE_URL");
        let site_url = site_url_env
            .clone()
            .unwrap_or_else(|| DEFAULT_SITE_URL.into());
        let csp_report_uri =
            lookup("CSP_REPORT_URI").unwrap_or_else(|| format!("{site_url}/api/csp-report"));
        let r2 = match (
            optional("R2_ACCOUNT_ID"),
            optional("R2_ACCESS_KEY_ID"),
            optional("R2_SECRET_ACCESS_KEY"),
            optional("R2_BUCKET"),
        ) {
            (Some(account_id), Some(access_key_id), Some(secret), Some(bucket)) => Some(R2Config {
                account_id,
                access_key_id,
                secret_access_key: Secret::new(secret),
                bucket,
            }),
            _ => None,
        };

        // `NODE_ENV === "production"`; unset counts as production.
        let production = optional("NODE_ENV").is_none_or(|mode| mode == "production");

        Ok(Self {
            database_url: Secret::new(database_url),
            port,
            release_sha: optional("RELEASE_SHA"),
            csp_enforce: lookup("CSP_ENFORCE").as_deref() != Some("false"),
            csp_report_uri: Some(csp_report_uri).filter(|uri| !uri.is_empty()),
            site_url,
            site_url_env,
            better_auth_secret: Secret::new(better_auth_secret),
            use_secure_cookies: production,
            cron_secret: lookup("CRON_SECRET")
                .filter(|secret| !secret.is_empty())
                .map(Secret::new),
            r2,
            bedrock_studio: bedrock_studio(&lookup),
            openrouter: OpenRouterConfig {
                api_key: lookup("OPENROUTER_API_KEY").map(Secret::new),
                base_url: lookup("OPENROUTER_BASE_URL"),
                mpe_model: lookup("OPENROUTER_MPE_MODEL"),
                chat_generation: lookup("MEME_CHAT_GENERATION_ENABLED"),
                chat_provider: lookup("MEME_CHAT_PROVIDER"),
                test_origin: openrouter_test_origin,
            },
            mcp: McpConfig {
                retry_token: lookup("MCP_EVENT_RETRY_TOKEN"),
                github_secret: lookup("MCP_GITHUB_WEBHOOK_SECRET"),
                state_key: lookup("MCP_EVENT_STATE_KEY"),
                test_origin: mcp_test_origin,
            },
            semantic_search_enabled: lookup("MEME_SEMANTIC_SEARCH_ENABLED").as_deref()
                == Some("true"),
            community_enabled: lookup("NEXT_PUBLIC_COMMUNITY_ENABLED").as_deref() != Some("false"),
            submissions_open: lookup("NEXT_PUBLIC_SUBMISSIONS_OPEN").as_deref() != Some("false"),
            embedding_url: lookup("MEME_EMBEDDING_URL").filter(|url| !url.is_empty()),
            embedding_runtime_bundled: lookup("MEME_EMBEDDING_RUNTIME").as_deref()
                == Some("bundled"),
            embedding_reindex_enabled: lookup("MEME_EMBEDDING_REINDEX_ENABLED").as_deref()
                == Some("true"),
            embedder,
            object_signing_secret: optional("OBJECT_SIGNING_SECRET").map(Secret::new),
            local_object_storage_dir: optional("LOCAL_OBJECT_STORAGE_DIR")
                .unwrap_or_else(|| DEFAULT_LOCAL_OBJECT_STORAGE_DIR.into()),
            signing_secret: optional("MEMECATCH_SIGNING_SECRET").map(Secret::new),
            public_dir: optional("AXUM_PUBLIC_DIR"),
            db_pool_max,
            ga_id: optional("NEXT_PUBLIC_GA_ID"),
            posthog_key: optional("NEXT_PUBLIC_POSTHOG_KEY"),
            posthog_host: optional("NEXT_PUBLIC_POSTHOG_HOST"),
            adsense_client: optional("NEXT_PUBLIC_ADSENSE_CLIENT"),
            ads_loader: optional("ADS_LOADER").as_deref() == Some("on"),
            ads_slots: optional("ADS_SLOTS").as_deref() == Some("on"),
            adsense_slot_inarticle: optional("ADSENSE_SLOT_INARTICLE"),
            adsense_slot_display: optional("ADSENSE_SLOT_DISPLAY"),
            publish_guard: optional("PUBLISH_GUARD").as_deref() != Some("off"),
            better_auth_url: optional("BETTER_AUTH_URL"),
            auth_email_webhook: optional("AUTH_EMAIL_WEBHOOK"),
            openai_api_key: lookup("OPENAI_API_KEY")
                .map(|key| key.trim().to_owned())
                .filter(|key| !key.is_empty())
                .map(Secret::new),
            openai_review_base_url: lookup("OPENAI_REVIEW_BASE_URL")
                .map(|url| url.trim().to_owned())
                .filter(|url| !url.is_empty()),
            groble: GrobleConfig {
                webhook_secret: optional("GROBLE_WEBHOOK_SECRET").map(Secret::new),
                product_id: optional("GROBLE_PLUS_PRODUCT_ID"),
                // Only Groble's own address: the checkout redirects there.
                payment_url: optional("GROBLE_PLUS_PAYMENT_URL").filter(|url| {
                    url.starts_with("https://groble.im/")
                        || url.starts_with("https://www.groble.im/")
                }),
                price_krw: optional("GROBLE_PLUS_PRICE_KRW")
                    .and_then(|price| price.parse().ok())
                    .filter(|price| *price > 0),
            },
            ga4: Ga4Config {
                property_id: lookup("GA4_PROPERTY_ID"),
                email: lookup("GA4_SERVICE_ACCOUNT_EMAIL"),
                private_key: lookup("GA4_SERVICE_ACCOUNT_PRIVATE_KEY").map(Secret::new),
            },
            better_auth_trusted_origins: lookup("BETTER_AUTH_TRUSTED_ORIGINS")
                .map(|raw| {
                    raw.split(',')
                        .filter(|entry| !entry.is_empty())
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default(),
            node_env_production: production,
            saved_state_email: SavedStateEmail {
                delivery_url: lookup("PLUS_DIGEST_DELIVERY_URL").unwrap_or_default(),
                delivery_token: Secret::new(
                    lookup("PLUS_DIGEST_DELIVERY_TOKEN").unwrap_or_default(),
                ),
                from_email: lookup("PLUS_DIGEST_FROM_EMAIL").unwrap_or_default(),
            },
            extra_ca_certs: optional("AXUM_EXTRA_CA_CERTS"),
            radar: RadarConfig {
                x_terms: lookup("RADAR_X_TERMS"),
                x_bearer_token: lookup("X_API_BEARER_TOKEN").map(Secret::new),
                threads_terms: lookup("RADAR_THREADS_TERMS"),
                threads_access_token: lookup("THREADS_ACCESS_TOKEN").map(Secret::new),
                instagram_hashtags: lookup("RADAR_INSTAGRAM_HASHTAGS"),
                instagram_access_token: lookup("META_INSTAGRAM_ACCESS_TOKEN").map(Secret::new),
                instagram_user_id: lookup("META_INSTAGRAM_USER_ID"),
                graph_api_version: lookup("META_GRAPH_API_VERSION"),
                test_origin: radar_test_origin,
            },
            og_test_origin,
            indexnow_disabled: lookup("INDEXNOW_DISABLED").as_deref() == Some("1"),
            indexnow_key: optional("INDEXNOW_KEY")
                .filter(|key| {
                    (8..=128).contains(&key.len())
                        && key
                            .bytes()
                            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
                })
                .map(Secret::new),
            daum_webmaster_pin: optional("DAUM_WEBMASTER_PIN")
                .filter(|pin| !pin.chars().any(char::is_control))
                .map(Secret::new),
            indexnow_test_origin,
            google: oauth_client(&optional, "GOOGLE"),
            kakao: oauth_client(&optional, "KAKAO"),
            tiktok: tiktok_client(&lookup),
            test_oauth_origin,
            youtube_api_key: lookup("YOUTUBE_API_KEY")
                .filter(|key| !key.is_empty())
                .map(Secret::new),
            oembed_test_origin,
            coupang: coupang_keys(&lookup),
        })
    }
}

/// A plain `http://host:port` (the embedder on the Docker network).
fn parse_authority(raw: &str) -> Option<Authority> {
    let uri: Uri = raw.parse().ok()?;
    let has_path = !matches!(uri.path(), "" | "/") || uri.query().is_some();
    if uri.scheme() != Some(&Scheme::HTTP) || has_path {
        return None;
    }
    uri.authority().cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(vars: &[(&str, &str)]) -> Result<Config, ConfigError> {
        Config::from_lookup(|name| {
            vars.iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| (*value).to_owned())
        })
    }

    const REQUIRED: [(&str, &str); 2] = [
        (
            "DATABASE_URL",
            "postgresql://memecatch:pw@127.0.0.1:5432/memecatch",
        ),
        ("BETTER_AUTH_SECRET", "test-auth-secret"),
    ];

    fn with_required(extra: &[(&'static str, &'static str)]) -> Config {
        config(&[&REQUIRED[..], extra].concat()).expect("valid config")
    }

    #[test]
    fn renewal_flags_default_to_ads_off_and_guard_on() {
        let defaults = with_required(&[]);
        assert!(!defaults.ads_loader);
        assert!(!defaults.ads_slots);
        assert_eq!(defaults.adsense_slot_inarticle, None);
        assert_eq!(defaults.adsense_slot_display, None);
        assert!(defaults.publish_guard);

        let configured = with_required(&[
            ("ADS_LOADER", "on"),
            ("ADS_SLOTS", "on"),
            ("ADSENSE_SLOT_INARTICLE", " 123 "),
            ("ADSENSE_SLOT_DISPLAY", "456"),
            ("PUBLISH_GUARD", "off"),
        ]);
        assert!(configured.ads_loader);
        assert!(configured.ads_slots);
        assert_eq!(configured.adsense_slot_inarticle.as_deref(), Some("123"));
        assert_eq!(configured.adsense_slot_display.as_deref(), Some("456"));
        assert!(!configured.publish_guard);
    }

    #[test]
    fn the_public_folder_is_trimmed() {
        assert_eq!(
            with_required(&[("AXUM_PUBLIC_DIR", " /app/public ")])
                .public_dir
                .as_deref(),
            Some("/app/public")
        );
    }

    #[test]
    fn the_oauth_test_origin_must_be_a_loopback_origin() {
        let with = |origin: &str| {
            let mut vars = REQUIRED.to_vec();
            vars.push(("AXUM_TEST_OAUTH_ORIGIN", origin));
            config(&vars)
        };
        let accepted = with("http://127.0.0.1:4712/").expect("a loopback origin");
        assert_eq!(
            accepted.test_oauth_origin.as_deref(),
            Some("http://127.0.0.1:4712")
        );
        assert!(with("http://localhost:9").is_ok());
        for refused in [
            "https://127.0.0.1:4712",
            "http://example.com:80",
            "http://oauth2.googleapis.com:80",
            "http://127.0.0.1",
            "http://127.0.0.1:1/x",
            "http://user@127.0.0.1:1",
            "nope",
        ] {
            assert!(with(refused).is_err(), "{refused}");
        }
        assert_eq!(config(&REQUIRED).expect("valid").test_oauth_origin, None);
    }

    #[test]
    fn applies_defaults_when_only_required_values_are_set() {
        let config = with_required(&[]);

        assert_eq!(config.port, 3000);
        assert_eq!(config.db_pool_max, 4);
        assert_eq!(config.site_url, "https://catchmeme.com");
        assert!(config.csp_enforce);
        assert_eq!(
            config.csp_report_uri.as_deref(),
            Some("https://catchmeme.com/api/csp-report")
        );
        assert_eq!(config.release_sha, None);
        assert_eq!(config.local_object_storage_dir, "/tmp/memecatch-objects");
        assert!(config.r2.is_none());
        assert!(config.cron_secret.is_none());
        assert!(config.signing_secret.is_none());
    }

    #[test]
    fn names_every_missing_required_value() {
        let error = config(&[("DATABASE_URL", "  ")]).unwrap_err().to_string();

        assert!(error.contains("DATABASE_URL is required"), "{error}");
        assert!(error.contains("BETTER_AUTH_SECRET is required"), "{error}");
    }

    #[test]
    fn rejects_bad_port_and_pool_size() {
        for (name, value) in [("PORT", "http"), ("AXUM_DB_POOL_MAX", "0")] {
            let error = config(&[&REQUIRED[..], &[(name, value)]].concat())
                .unwrap_err()
                .to_string();
            assert!(error.contains(name), "{name}={value}: {error}");
        }
    }

    #[test]
    fn treats_empty_optional_values_from_compose_as_unset() {
        let config = with_required(&[
            ("PORT", ""),
            ("RELEASE_SHA", " "),
            ("CRON_SECRET", ""),
            ("R2_ACCOUNT_ID", ""),
            ("CSP_ENFORCE", ""),
        ]);

        assert_eq!(config.port, 3000);
        assert_eq!(config.release_sha, None);
        assert!(config.cron_secret.is_none());
        assert!(config.r2.is_none());
        assert!(config.csp_enforce);
    }

    #[test]
    fn empty_csp_report_uri_turns_reporting_off() {
        assert_eq!(
            with_required(&[("CSP_REPORT_URI", "")]).csp_report_uri,
            None
        );
    }

    #[test]
    fn only_the_exact_string_false_turns_enforcement_off() {
        assert!(!with_required(&[("CSP_ENFORCE", "false")]).csp_enforce);
        assert!(with_required(&[("CSP_ENFORCE", "FALSE")]).csp_enforce);
        assert!(with_required(&[("CSP_ENFORCE", "0")]).csp_enforce);
    }

    #[test]
    fn secure_cookies_are_off_only_when_node_env_names_another_mode() {
        assert!(with_required(&[]).use_secure_cookies);
        assert!(with_required(&[("NODE_ENV", "")]).use_secure_cookies);
        assert!(with_required(&[("NODE_ENV", "production")]).use_secure_cookies);
        assert!(!with_required(&[("NODE_ENV", "development")]).use_secure_cookies);
        assert!(!with_required(&[("NODE_ENV", "test")]).use_secure_cookies);
    }

    // `NODE_ENV` unset or `production` turns on both the `__Secure-` cookie
    // names and better-auth's limiter.
    #[test]
    fn the_cookie_names_and_the_limiter_follow_one_node_env_reading() {
        for (vars, production) in [
            (&[][..], true),
            (&[("NODE_ENV", "")][..], true),
            (&[("NODE_ENV", "production")][..], true),
            (&[("NODE_ENV", "development")][..], false),
            (&[("NODE_ENV", "test")][..], false),
        ] {
            let config = with_required(vars);
            assert_eq!(config.use_secure_cookies, production, "{vars:?}");
            assert_eq!(config.node_env_production, production, "{vars:?}");
        }
    }

    #[test]
    fn r2_needs_all_four_values() {
        let partial = with_required(&[("R2_ACCOUNT_ID", "acct"), ("R2_BUCKET", "bucket")]);
        let full = with_required(&[
            ("R2_ACCOUNT_ID", "acct"),
            ("R2_ACCESS_KEY_ID", "key"),
            ("R2_SECRET_ACCESS_KEY", "secret"),
            ("R2_BUCKET", "bucket"),
        ]);

        assert!(partial.r2.is_none());
        assert_eq!(full.r2.expect("r2 configured").bucket, "bucket");
    }

    #[test]
    fn the_openrouter_test_origin_must_be_a_loopback_origin() {
        let with = |origin: &str| {
            let mut vars = REQUIRED.to_vec();
            vars.push(("AXUM_TEST_OPENROUTER_ORIGIN", origin));
            config(&vars)
        };
        let accepted = with("http://127.0.0.1:3530/").expect("a loopback origin");
        assert_eq!(
            accepted.openrouter.test_origin.as_deref(),
            Some("http://127.0.0.1:3530")
        );
        assert!(with("http://localhost:9").is_ok());
        for refused in [
            "https://127.0.0.1:3530",
            "http://example.com:80",
            "http://127.0.0.1",
            "http://127.0.0.1:1/x",
            "nope",
        ] {
            assert!(with(refused).is_err(), "{refused}");
        }
        assert_eq!(
            config(&REQUIRED).expect("valid").openrouter.test_origin,
            None
        );
    }

    // lib/auth/server.ts:65 and four cron routes use the value untouched;
    // lib/object-storage.ts:22 trims.
    #[test]
    fn each_secret_is_kept_the_way_its_typescript_use_site_reads_it() {
        let database = (
            "DATABASE_URL",
            "postgresql://memecatch:pw@127.0.0.1:5432/memecatch",
        );
        let padded = config(&[
            database,
            ("BETTER_AUTH_SECRET", " \tpadded auth secret\n"),
            ("CRON_SECRET", " padded cron secret "),
            ("OBJECT_SIGNING_SECRET", " padded signing secret\n"),
            ("MEMECATCH_SIGNING_SECRET", " padded view secret\n"),
        ])
        .expect("valid config");
        let blank = config(&[
            database,
            ("BETTER_AUTH_SECRET", "auth"),
            ("CRON_SECRET", "   "),
            ("OBJECT_SIGNING_SECRET", "   "),
            ("MEMECATCH_SIGNING_SECRET", " \t"),
        ])
        .expect("valid config");

        assert_eq!(
            padded.better_auth_secret.expose(),
            " \tpadded auth secret\n"
        );
        assert_eq!(
            padded.cron_secret.as_ref().map(Secret::expose),
            Some(" padded cron secret ")
        );
        assert_eq!(
            padded.object_signing_secret.as_ref().map(Secret::expose),
            Some("padded signing secret")
        );
        assert_eq!(
            padded.signing_secret.as_ref().map(Secret::expose),
            Some("padded view secret")
        );
        // `!secret` is false for a blank string that is not empty.
        assert_eq!(blank.cron_secret.as_ref().map(Secret::expose), Some("   "));
        assert_eq!(blank.object_signing_secret, None);
        assert_eq!(blank.signing_secret, None);
        assert_eq!(with_required(&[("CRON_SECRET", "")]).cron_secret, None);
        // A blank auth secret is still refused at startup.
        assert!(config(&[database, ("BETTER_AUTH_SECRET", " \t")]).is_err());
    }

    #[test]
    fn debug_output_hides_secret_values() {
        let config = with_required(&[
            ("CRON_SECRET", "cron-secret-value"),
            ("OBJECT_SIGNING_SECRET", "signing-secret-value"),
            ("MEMECATCH_SIGNING_SECRET", "view-secret-value"),
            ("R2_ACCOUNT_ID", "acct"),
            ("R2_ACCESS_KEY_ID", "key"),
            ("R2_SECRET_ACCESS_KEY", "r2-secret-value"),
            ("R2_BUCKET", "bucket"),
        ]);

        let debug = format!("{config:?}");

        for secret in [
            "pw@127.0.0.1",
            "test-auth-secret",
            "cron-secret-value",
            "signing-secret-value",
            "view-secret-value",
            "r2-secret-value",
        ] {
            assert!(!debug.contains(secret), "{secret} leaked into {debug}");
        }
    }
}
