use std::collections::BTreeMap;
use std::sync::Arc;

use async_trait::async_trait;
use laravel::http::client::{self, Backoff};
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::json;

use crate::config::services::Ai;

#[async_trait]
pub trait AiClient: Send + Sync {
    /// The model name stored alongside generated content, so readers and audits know its source.
    fn model(&self) -> &str;

    async fn suggest_tags(&self, title: &str, body: &str) -> laravel::Result<Vec<String>>;

    async fn expand_draft(&self, title: &str, excerpt: Option<&str>) -> laravel::Result<String>;

    async fn what_changed(&self, title: &str, published_on: &str, body: &str) -> laravel::Result<String>;
}

pub fn for_provider(config: &Ai) -> laravel::Result<Arc<dyn AiClient>> {
    match config.provider.as_str() {
        "fake" => Ok(Arc::new(FakeAiClient)),
        "openrouter" => match config.openrouter_key.as_deref().map(str::trim) {
            Some(api_key) if !api_key.is_empty() => Ok(Arc::new(OpenRouterAiClient {
                api_key: api_key.to_owned(),
                model: config.openrouter_model.clone(),
            })),
            _ => Err(laravel::Error::msg("AI_PROVIDER=openrouter needs OPENROUTER_API_KEY")),
        },
        "anthropic" => Ok(Arc::new(AnthropicAiClient {
            api_key: config.anthropic_key.clone().unwrap_or_default(),
        })),
        other => Err(laravel::Error::msg(format!("unknown AI_PROVIDER `{other}`"))),
    }
}

pub fn what_changed_prompt(title: &str, published_on: &str, body: &str) -> String {
    format!(
        "This post was published on {published_on}. Based on the content, write a short \
         'What has changed since this was written' note for readers: name the specific tools, \
         versions, APIs, or practices in the post and what has superseded or changed about them \
         since. If nothing material has changed, say so in one line. Be concrete, be honest about \
         uncertainty, do not invent version numbers or dates you are not sure of. Plain markdown, \
         3-6 short bullet points max, no intro fluff.\n\nTitle: {title}\n\n{body}"
    )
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
    fn model(&self) -> &str {
        "fake"
    }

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

    async fn what_changed(&self, title: &str, published_on: &str, _body: &str) -> laravel::Result<String> {
        Ok(format!(
            "- Nothing material has changed since \"{title}\" was published on {published_on}."
        ))
    }
}

/// Talks to OpenRouter's OpenAI-compatible chat completions API...
pub struct OpenRouterAiClient {
    api_key: String,
    model: String,
}

#[derive(Deserialize)]
struct Completion {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: Message,
}

#[derive(Deserialize)]
struct Message {
    content: Option<String>,
}

impl OpenRouterAiClient {
    pub const URL: &str = "https://openrouter.ai/api/v1/chat/completions";

    async fn complete(&self, prompt: String) -> laravel::Result<String> {
        let completion: Completion = client::post(Self::URL)
            .token(&self.api_key)
            .header("x-title", "chat.dailyai.studio")
            .json(json!({
                "model": self.model,
                "messages": [{ "role": "user", "content": prompt }],
            }))
            // Model replies can take a while, and a 429 or 5xx is worth a patient retry before the job fails...
            .timeout(120.seconds())
            .retry(3, Backoff::exponential(2.seconds()))
            .total_timeout(300.seconds())
            .ensure_successful()
            .await?
            .json()?;

        completion
            .choices
            .into_iter()
            .find_map(|choice| choice.message.content)
            .map(|content| content.trim().to_owned())
            .filter(|content| !content.is_empty())
            .ok_or_else(|| laravel::Error::msg(format!("{} returned an empty reply", self.model)))
    }
}

#[async_trait]
impl AiClient for OpenRouterAiClient {
    fn model(&self) -> &str {
        &self.model
    }

    async fn suggest_tags(&self, title: &str, body: &str) -> laravel::Result<Vec<String>> {
        let reply = self
            .complete(format!(
                "Suggest exactly 3 short, lowercase topic tags for this blog post. Reply with only \
                 the tags, comma separated.\n\nTitle: {title}\n\n{body}"
            ))
            .await?;

        Ok(reply
            .split([',', '\n'])
            .map(|tag| tag.trim().trim_start_matches(['-', '#', '*']).trim().to_lowercase())
            .filter(|tag| !tag.is_empty())
            .take(3)
            .collect())
    }

    async fn expand_draft(&self, title: &str, excerpt: Option<&str>) -> laravel::Result<String> {
        self.complete(format!(
            "Write a short blog post body in markdown for the title \"{title}\". Premise: {}. \
             Reply with only the body, no title.",
            excerpt.unwrap_or(title)
        ))
        .await
    }

    async fn what_changed(&self, title: &str, published_on: &str, body: &str) -> laravel::Result<String> {
        self.complete(what_changed_prompt(title, published_on, body)).await
    }
}

/// Where a real provider plugs in. Set AI_PROVIDER=anthropic to select it...
pub struct AnthropicAiClient {
    #[allow(dead_code)]
    api_key: String,
}

#[async_trait]
impl AiClient for AnthropicAiClient {
    fn model(&self) -> &str {
        "anthropic"
    }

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

    async fn what_changed(&self, _title: &str, _published_on: &str, _body: &str) -> laravel::Result<String> {
        Err(laravel::Error::msg(
            "the Anthropic AI client is a stub; implement it to go live",
        ))
    }
}
