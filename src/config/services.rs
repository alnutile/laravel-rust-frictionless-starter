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
