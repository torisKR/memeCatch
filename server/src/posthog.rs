//! Events the server sends to PostHog itself: the meme chatbot's LLM
//! analytics. Every event is under one anonymous id, makes no person profile,
//! and carries no question, answer or visitor.

use std::time::Duration;

use axum::http::header::{CONTENT_TYPE, HeaderValue};
use serde_json::{Value, json};
use url::Url;

use crate::config::Config;
use crate::outbound::Outbound;

const TIMEOUT: Duration = Duration::from_secs(5);

/// The project the events go to (`NEXT_PUBLIC_POSTHOG_KEY` and `..._HOST`).
#[derive(Clone)]
pub struct PostHog {
    outbound: Outbound,
    key: String,
    url: Url,
}

impl PostHog {
    /// `None` without both the key and a host: nothing is sent.
    pub fn new(config: &Config, outbound: &Outbound) -> Option<Self> {
        let key = config.posthog_key.clone()?;
        let host = Url::parse(config.posthog_host.as_deref()?).ok()?;
        Some(Self {
            outbound: outbound.clone(),
            key,
            url: host.join("/i/v0/e/").ok()?,
        })
    }

    /// Sends `event` without making the caller wait; a failure is only logged.
    pub fn capture(&self, event: &'static str, properties: Value) {
        let body = body(&self.key, event, properties);
        let (outbound, url) = (self.outbound.clone(), self.url.clone());
        tokio::spawn(async move {
            let headers = [(CONTENT_TYPE, HeaderValue::from_static("application/json"))];
            match outbound.post(&url, &headers, body, TIMEOUT).await {
                Ok(status) if status.is_success() => {}
                Ok(status) => tracing::warn!(%status, event, "PostHog refused an event"),
                Err(error) => {
                    tracing::warn!(error = error.message(), event, "PostHog event not sent");
                }
            }
        });
    }
}

/// The body of PostHog's capture API (`/i/v0/e/`).
fn body(key: &str, event: &str, mut properties: Value) -> String {
    if let Value::Object(map) = &mut properties {
        map.insert("distinct_id".into(), "memecatch-server".into());
        map.insert("$process_person_profile".into(), false.into());
        map.insert("$geoip_disable".into(), true.into());
        map.insert("app".into(), "memecatch".into());
    }
    json!({ "api_key": key, "event": event, "properties": properties }).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_event_is_anonymous_and_makes_no_person() {
        let sent: Value = serde_json::from_str(&body(
            "phc_TEST",
            "$ai_generation",
            json!({ "$ai_model": "m" }),
        ))
        .expect("JSON");
        assert_eq!(
            sent,
            json!({
                "api_key": "phc_TEST",
                "event": "$ai_generation",
                "properties": {
                    "$ai_model": "m",
                    "distinct_id": "memecatch-server",
                    "$process_person_profile": false,
                    "$geoip_disable": true,
                    "app": "memecatch",
                },
            })
        );
    }

    #[test]
    fn events_go_to_the_capture_api_only_with_a_key_and_a_host() {
        let config = |extra: &[(&str, &str)]| {
            Config::from_lookup(|name| {
                [
                    ("DATABASE_URL", "postgresql://u:p@127.0.0.1/db"),
                    ("BETTER_AUTH_SECRET", "s"),
                ]
                .iter()
                .chain(extra)
                .find(|(key, _)| *key == name)
                .map(|(_, value)| (*value).to_owned())
            })
            .expect("valid config")
        };
        let outbound = Outbound::new(None).expect("client");
        let key = ("NEXT_PUBLIC_POSTHOG_KEY", "phc_TEST");
        let host = ("NEXT_PUBLIC_POSTHOG_HOST", "https://us.i.posthog.com");
        for missing in [&[][..], &[key], &[host]] {
            assert!(PostHog::new(&config(missing), &outbound).is_none());
        }
        let posthog = PostHog::new(&config(&[key, host]), &outbound).expect("configured");
        assert_eq!(posthog.url.as_str(), "https://us.i.posthog.com/i/v0/e/");
    }
}
