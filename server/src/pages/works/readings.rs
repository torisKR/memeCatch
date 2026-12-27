//! An original comparison of three public scenes, followed by two choices.
//! If one item ceases to match, keep only the ordinary work facts and links.
use super::*;

#[derive(Deserialize)]
struct Example {
    id: String,
    title: String,
    label: String,
    reading: String,
}

#[derive(Deserialize)]
struct Choice {
    reply: String,
    feedback: String,
}

#[derive(Deserialize)]
struct Reading {
    question: String,
    description: String,
    lead: String,
    examples: [Example; 3],
    prompt: String,
    choices: [Choice; 2],
}

static READINGS: LazyLock<HashMap<String, Reading>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../data/editorial/work-readings.json"
    ))
    .expect("valid work readings")
});

pub(super) const UPDATED: &str = "2026-12-27T06:30:00+09:00";

pub(super) struct Comparison<'a> {
    reading: &'static Reading,
    pairs: Vec<(&'static Example, &'a Item)>,
}

pub(super) fn comparison<'a>(slug: &str, memes: &[&'a Item]) -> Option<Comparison<'a>> {
    let reading = READINGS.get(slug)?;
    let pairs: Option<Vec<_>> = reading
        .examples
        .iter()
        .map(|note| {
            let &item = memes
                .iter()
                .find(|m| !m.red && m.short_id == note.id && m.title == note.title)?;
            Some((note, item))
        })
        .collect();
    Some(Comparison {
        reading,
        pairs: pairs?,
    })
}

impl Comparison<'_> {
    pub(super) fn question(&self) -> &str {
        &self.reading.question
    }

    pub(super) fn description(&self) -> &str {
        &self.reading.description
    }

    pub(super) fn render(&self) -> Markup {
        let r = self.reading;
        html! {
            section aria-labelledby="work-question" class="work-comparison" {
                p class="text-sm font-bold text-accent-text" { "세 장면 비교" }
                h2 id="work-question" class="text-xl font-bold" { (r.question) }
                p class="mt-3 leading-relaxed" { (r.lead) }
                ol {
                    @for (index, (note, item)) in self.pairs.iter().enumerate() {
                        li {
                            span aria-hidden="true" class="stat-mono" { (format!("{:02}", index+1)) }
                            div {
                                h3 class="text-lg font-bold" { (note.label) }
                                p class="mt-1 leading-relaxed" { (note.reading) }
                                div class="context-links" {
                                    a href=(meme_path(&item.short_id, &item.slug)) { (item.title) " 해설 →" }
                                }
                            }
                        }
                    }
                }
                div class="context-practice" data-work-practice {
                    h3 class="text-sm font-bold text-muted" { "내가 보낼 말 고르기 · 밈캐치가 만든 예문" }
                    p class="mt-2 leading-relaxed" { (r.prompt) }
                    p class="mt-2 text-sm text-muted" { "두 문장을 각각 열어 상대에게 어떻게 들릴지 비교해 보세요." }
                    @for choice in &r.choices {
                        details {
                            summary { (choice.reply) }
                            p class="context-reply leading-relaxed" { (choice.feedback) }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items(slug: &str) -> Vec<Item> {
        READINGS[slug]
            .examples
            .iter()
            .map(|a| Item {
                id: a.id.clone(),
                short_id: a.id.clone(),
                slug: a.id.clone(),
                title: a.title.clone(),
                summary: String::new(),
                category: "phrase".to_owned(),
                origin_year: None,
                red: false,
                essay: None,
                recorded: None,
            })
            .collect()
    }

    #[test]
    fn every_comparison_has_three_public_matches_and_two_independent_answers() {
        assert_eq!(READINGS.len(), 6);
        for (slug, r) in READINGS.iter() {
            assert!(lookup(slug).is_some());
            assert!((80..=160).contains(&r.description.chars().count()));
            let ids: HashSet<_> = r.examples.iter().map(|a| a.id.as_str()).collect();
            assert_eq!(ids.len(), 3);
            assert!(
                ids.iter()
                    .all(|id| short_ids_of(slug).any(|candidate| candidate == *id))
            );
            let sample = items(slug);
            let refs: Vec<_> = sample.iter().collect();
            let body = comparison(slug, &refs).unwrap().render().into_string();
            assert_eq!(body.matches("<details>").count(), 2);
            assert_eq!(body.matches("href=\"/memes/").count(), 3);
            assert_ne!(r.choices[0].reply, r.choices[1].reply);
            assert_ne!(r.choices[0].feedback, r.choices[1].feedback);
            assert!(comparison(slug, &refs[..2]).is_none());
        }
    }

    #[test]
    fn commentary_retires_on_reclassification_or_title_change() {
        let slug = "running-man";
        let mut sample = items(slug);
        sample[0].red = true;
        assert!(comparison(slug, &sample.iter().collect::<Vec<_>>()).is_none());
        sample[0].red = false;
        sample[0].title.push_str(" 교체");
        assert!(comparison(slug, &sample.iter().collect::<Vec<_>>()).is_none());
    }
}
