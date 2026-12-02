use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use crate::client::Stripe;
use crate::config::StripeConfig;

/// Registers the package's configuration, and with `STRIPE_SECRET` set, the connection that
/// [`crate::client`] returns.
///
/// ```no_run
/// use laravel::Application;
///
/// Application::configure().with_providers(|providers| {
///     providers.add(stripe::StripeServiceProvider);
/// });
/// ```
pub struct StripeServiceProvider;

impl ServiceProvider for StripeServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        mcp::skill("stripe", include_str!("../skills/stripe/SKILL.md"));

        let config = app.config().section::<StripeConfig>().clone();
        if config.mcp {
            crate::tools::register();
        }

        // A key that can't be used is told about when it is first asked for, by `stripe::client`.
        if let Some(secret) = config
            .secret
            .clone()
            .filter(|secret| !secret.trim().is_empty())
            && let Ok(stripe) = Stripe::configured(secret, &config)
        {
            app.instance(stripe);
        }
    }
}
