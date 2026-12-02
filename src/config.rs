use laravel::config::Section;

/// The package's configuration, read from the `STRIPE_*` environment variables.
#[derive(Clone, Section)]
pub struct StripeConfig {
    /// Your secret key (`sk_live_…`, `sk_test_…`) or a restricted key (`rk_…`). Never the
    /// publishable key, and never in your repository.
    #[env("STRIPE_SECRET")]
    pub secret: Option<String>,
    /// The signing secret of your webhook endpoint (`whsec_…`).
    #[env("STRIPE_WEBHOOK_SECRET")]
    pub webhook_secret: Option<String>,
    /// How old a webhook may be, in seconds, before it is refused as a replay.
    #[env("STRIPE_WEBHOOK_TOLERANCE_SECONDS", default = 300)]
    pub webhook_tolerance_seconds: u64,
    /// The API version requests are made with. Unset, the version this package was written for,
    /// so an upgrade of your Stripe account changes nothing under your feet.
    #[env("STRIPE_API_VERSION")]
    pub api_version: Option<String>,
    /// The connected account every request is made for, if all of them are.
    #[env("STRIPE_ACCOUNT")]
    pub account: Option<String>,
    /// How many times a request that may work the next time is sent again.
    #[env("STRIPE_MAX_RETRIES", default = 2)]
    pub max_retries: u32,
    /// How long a request may take, in seconds. Stripe's own libraries wait 80.
    #[env("STRIPE_TIMEOUT_SECONDS", default = 80)]
    pub timeout_seconds: u64,
    /// Where the API is.
    #[env("STRIPE_URL", default = "https://api.stripe.com".to_owned())]
    pub url: String,
    /// Where files are uploaded to and downloaded from.
    #[env("STRIPE_FILES_URL", default = "https://files.stripe.com".to_owned())]
    pub files_url: String,
    /// Whether AI agents get tools to read your Stripe account, through the application's MCP
    /// server. Off unless you turn it on.
    #[env("STRIPE_MCP", default = false)]
    pub mcp: bool,
    /// Whether an agent may change a live account, on top of `MCP_ALLOW_WRITES`. Off, agents
    /// can only write in test mode.
    #[env("STRIPE_MCP_LIVE_WRITES", default = false)]
    pub mcp_live_writes: bool,
}

impl std::fmt::Debug for StripeConfig {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Never the secrets: a debug print ends up in a log.
        formatter
            .debug_struct("StripeConfig")
            .field("secret", &self.secret.as_ref().map(|_| "…"))
            .field("webhook_secret", &self.webhook_secret.as_ref().map(|_| "…"))
            .field("api_version", &self.api_version)
            .field("account", &self.account)
            .field("url", &self.url)
            .finish_non_exhaustive()
    }
}
