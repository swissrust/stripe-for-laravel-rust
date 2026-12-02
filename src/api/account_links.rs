// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::error::Result;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/account_links`.
pub struct AccountLinks<'a>(pub(crate) &'a Stripe);

impl AccountLinks<'_> {
    /// Creates an AccountLink object that includes a single-use Stripe URL that the platform can redirect their user to in order to take them through the Connect Onboarding flow.
    ///
    /// `POST /v1/account_links`
    ///
    /// Required: `account`, `type`.
    ///
    /// Parameters: `collect`, `collection_options`, `expand`, `refresh_url`, `return_url`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/account_links", params.into())
            .await
    }
}
