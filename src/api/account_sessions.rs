// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::error::Result;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/account_sessions`.
pub struct AccountSessions<'a>(pub(crate) &'a Stripe);

impl AccountSessions<'_> {
    /// Creates an AccountSession object that includes a single-use token that the platform can use on their front-end to grant client-side API access.
    ///
    /// `POST /v1/account_sessions`
    ///
    /// Required: `account`, `components`.
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/account_sessions", params.into())
            .await
    }
}
