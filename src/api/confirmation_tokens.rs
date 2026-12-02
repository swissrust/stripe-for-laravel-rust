// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/confirmation_tokens`.
pub struct ConfirmationTokens<'a>(pub(crate) &'a Stripe);

impl ConfirmationTokens<'_> {
    /// Retrieves an existing ConfirmationToken object
    ///
    /// `GET /v1/confirmation_tokens/{confirmation_token}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(
        &self,
        confirmation_token: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/confirmation_tokens/{}", segment(confirmation_token)),
                params.into(),
            )
            .await
    }
}
