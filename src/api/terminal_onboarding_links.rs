// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::error::Result;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/terminal/onboarding_links`.
pub struct TerminalOnboardingLinks<'a>(pub(crate) &'a Stripe);

impl TerminalOnboardingLinks<'_> {
    /// Creates a new OnboardingLink object that contains a redirect_url used for onboarding onto Tap to Pay on iPhone.
    ///
    /// `POST /v1/terminal/onboarding_links`
    ///
    /// Required: `link_options`, `link_type`.
    ///
    /// Parameters: `expand`, `on_behalf_of`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/terminal/onboarding_links", params.into())
            .await
    }
}
