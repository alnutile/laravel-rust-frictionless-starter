use std::collections::BTreeMap;
use std::sync::Arc;

use async_trait::async_trait;

use crate::config::services::Ai;

#[async_trait]
pub trait AiClient: Send + Sync {
    async fn suggest_tags(&self, title: &str, body: &str) -> laravel::Result<Vec<String>>;

    async fn expand_draft(&self, title: &str, excerpt: Option<&str>) -> laravel::Result<String>;
}

pub fn for_provider(config: &Ai) -> laravel::Result<Arc<dyn AiClient>> {
    match config.provider.as_str() {
        "fake" => Ok(Arc::new(FakeAiClient)),
        "anthropic" => Ok(Arc::new(AnthropicAiClient {
            api_key: config.anthropic_key.clone().unwrap_or_default(),
        })),
        other => Err(laravel::Error::msg(format!("unknown AI_PROVIDER `{other}`"))),
    }
}

/// A deterministic stand-in for a language model, so the app runs with no API key...
pub struct FakeAiClient;

const STOPWORDS: &[&str] = &[
    "about", "after", "also", "been", "before", "being", "between", "both", "could", "does", "each", "even", "every",
    "from", "have", "here", "into", "just", "like", "made", "make", "many", "more", "most", "much", "must", "only",
    "other", "over", "same", "should", "some", "such", "than", "that", "their", "them", "then", "there", "these",
    "they", "this", "those", "through", "very", "want", "were", "what", "when", "where", "which", "while", "will",
    "with", "without", "would", "your",
];

#[async_trait]
impl AiClient for FakeAiClient {
    async fn suggest_tags(&self, title: &str, body: &str) -> laravel::Result<Vec<String>> {
        let mut counts = BTreeMap::<String, usize>::new();

        // Title words count double so the tags follow what the post says it is about...
        for (text, weight) in [(title, 2), (body, 1)] {
            for word in text.split(|c: char| !c.is_alphanumeric()) {
                let word = word.to_lowercase();

                if word.chars().count() >= 4 && !STOPWORDS.contains(&word.as_str()) {
                    *counts.entry(word).or_default() += weight;
                }
            }
        }

        let mut ranked: Vec<_> = counts.into_iter().collect();
        ranked.sort_by(|(a, a_count), (b, b_count)| b_count.cmp(a_count).then(a.cmp(b)));

        Ok(ranked.into_iter().take(3).map(|(word, _)| word).collect())
    }

    async fn expand_draft(&self, title: &str, excerpt: Option<&str>) -> laravel::Result<String> {
        let premise = excerpt.unwrap_or(title).trim();

        Ok(format!(
            "{title} is worth a closer look. {premise}\n\n\
             The short version: start small, write a test that proves the behaviour, and let \
             the pipeline carry the change to production. Each step stays reviewable, and each \
             deploy is boring in the best way.\n\n\
             That is the whole idea behind \"{title}\": make the safe path the easy path."
        ))
    }
}

/// Where a real provider plugs in. Set AI_PROVIDER=anthropic to select it...
pub struct AnthropicAiClient {
    #[allow(dead_code)]
    api_key: String,
}

#[async_trait]
impl AiClient for AnthropicAiClient {
    async fn suggest_tags(&self, _title: &str, _body: &str) -> laravel::Result<Vec<String>> {
        Err(laravel::Error::msg(
            "the Anthropic AI client is a stub; implement it to go live",
        ))
    }

    async fn expand_draft(&self, _title: &str, _excerpt: Option<&str>) -> laravel::Result<String> {
        Err(laravel::Error::msg(
            "the Anthropic AI client is a stub; implement it to go live",
        ))
    }
}
