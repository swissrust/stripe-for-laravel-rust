// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/issuing/tokens`.
pub struct IssuingTokens<'a>(pub(crate) &'a Stripe);

impl IssuingTokens<'_> {
    /// Lists all Issuing Token objects for a given card.
    ///
    /// `GET /v1/issuing/tokens`
    ///
    /// Required: `card`.
    ///
    /// Parameters: `created`, `ending_before`, `expand`, `limit`, `starting_after`, `status`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/issuing/tokens", params).await
    }

    /// Retrieves an Issuing Token object.
    ///
    /// `GET /v1/issuing/tokens/{token}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, token: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/issuing/tokens/{}", segment(token)),
                params.into(),
            )
            .await
    }

    /// Attempts to update the specified Issuing Token object to the status specified.
    ///
    /// `POST /v1/issuing/tokens/{token}`
    ///
    /// Required: `status`.
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, token: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/issuing/tokens/{}", segment(token)),
                params.into(),
            )
            .await
    }
}
