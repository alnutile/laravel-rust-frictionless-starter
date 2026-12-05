use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Ai {
    #[env("AI_PROVIDER", default = "fake")]
    pub provider: String,
    #[env("ANTHROPIC_API_KEY")]
    pub anthropic_key: Option<String>,
    #[env("OPENROUTER_API_KEY")]
    pub openrouter_key: Option<String>,
    #[env("OPENROUTER_MODEL", default = "google/gemini-4-neon")]
    pub openrouter_model: String,
}

#[derive(Debug, Clone, Section)]
pub struct Demo {
    #[env("DEMO_PASSWORD")]
    pub password: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Blog {
    #[env("BLOG_SOURCE_PATH")]
    pub source_path: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Uploads {
    #[env("AWS_BUCKET")]
    pub bucket: Option<String>,
}

impl Uploads {
    pub const DISK: &str = "s3";

    /// Railway's disk is wiped on every deploy, so uploads stay off until a bucket is configured...
    pub fn is_enabled(&self) -> bool {
        self.bucket.as_deref().is_some_and(|bucket| !bucket.trim().is_empty())
    }
}
