use laravel::console::{Console, command};

/// Check the connection to Stripe: which account the key belongs to, and in which mode
#[command("stripe:check")]
pub async fn check(console: &mut Console) -> u8 {
    let config = laravel::config::config();
    let config = config.section::<crate::StripeConfig>();
    let stripe = match config
        .secret
        .clone()
        .filter(|secret| !secret.trim().is_empty())
    {
        Some(secret) => crate::Stripe::configured(secret, config),
        None => Err(crate::Error::Setup("STRIPE_SECRET isn't set.".to_owned())),
    };
    let stripe = match stripe {
        Ok(stripe) => stripe,
        Err(error) => {
            console.error(error.to_string());
            return 1;
        }
    };

    match stripe.account().retrieve(()).await {
        Ok(account) => {
            let name = account
                .str("settings.dashboard.display_name")
                .or_else(|| account.str("business_profile.name"))
                .unwrap_or_else(|| account.id());
            let mode = if stripe.is_live() {
                "live mode"
            } else {
                "test mode"
            };
            console.success(format!(
                "Connected to {name} in {mode}, API version {}.",
                stripe.api_version()
            ));
            if config
                .webhook_secret
                .as_deref()
                .is_none_or(|secret| secret.trim().is_empty())
            {
                console.line("STRIPE_WEBHOOK_SECRET isn't set, so webhooks can't be verified yet.");
            }
            0
        }
        Err(error) => {
            console.error(error.to_string());
            1
        }
    }
}
