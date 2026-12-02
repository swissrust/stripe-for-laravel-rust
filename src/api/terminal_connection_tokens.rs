// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::error::Result;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/terminal/connection_tokens`.
pub struct TerminalConnectionTokens<'a>(pub(crate) &'a Stripe);

impl TerminalConnectionTokens<'_> {
    /// To connect to a reader the Stripe Terminal SDK needs to retrieve a short-lived connection token from Stripe, proxied through your server.
    ///
    /// `POST /v1/terminal/connection_tokens`
    ///
    /// Parameters: `expand`, `location`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                "/v1/terminal/connection_tokens",
                params.into(),
            )
            .await
    }
}
