use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

/// Claude reads inbound emails for quote requests (PHP `services.anthropic`); without a key extraction is skipped.
#[derive(Debug, Clone, Section)]
pub struct Anthropic {
    #[env("ANTHROPIC_API_KEY")]
    pub key: Option<String>,
    #[env("ANTHROPIC_MODEL", default = "claude-sonnet-5-5")]
    pub model: String,
    /// US dollars per million tokens, for the inbox's usage figures.
    #[env("ANTHROPIC_INPUT_COST_PER_MTOK", default = 3.0)]
    pub input_cost_per_mtok: f64,
    #[env("ANTHROPIC_OUTPUT_COST_PER_MTOK", default = 15.0)]
    pub output_cost_per_mtok: f64,
}

impl Anthropic {
    pub fn current() -> Self {
        laravel::config().section::<Anthropic>().clone()
    }

    pub fn api_key(&self) -> Option<&str> {
        self.key.as_deref().map(str::trim).filter(|key| !key.is_empty())
    }
}
