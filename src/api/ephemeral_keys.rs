// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/ephemeral_keys`.
pub struct EphemeralKeys<'a>(pub(crate) &'a Stripe);

impl EphemeralKeys<'_> {
    /// Creates a short-lived API key for a given resource.
    ///
    /// `POST /v1/ephemeral_keys`
    ///
    /// Parameters: `customer`, `expand`, `issuing_card`, `nonce`, `verification_session`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/ephemeral_keys", params.into())
            .await
    }

    /// Invalidates a short-lived API key for a given resource.
    ///
    /// `DELETE /v1/ephemeral_keys/{key}`
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn delete(&self, key: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::DELETE,
                &format!("/v1/ephemeral_keys/{}", segment(key)),
                params.into(),
            )
            .await
    }
}
