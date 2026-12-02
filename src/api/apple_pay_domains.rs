// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/apple_pay/domains`.
pub struct ApplePayDomains<'a>(pub(crate) &'a Stripe);

impl ApplePayDomains<'_> {
    /// List apple pay domains.
    ///
    /// `GET /v1/apple_pay/domains`
    ///
    /// Parameters: `domain_name`, `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/apple_pay/domains", params).await
    }

    /// Create an apple pay domain.
    ///
    /// `POST /v1/apple_pay/domains`
    ///
    /// Required: `domain_name`.
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/apple_pay/domains", params.into())
            .await
    }

    /// Delete an apple pay domain.
    ///
    /// `DELETE /v1/apple_pay/domains/{domain}`
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn delete(&self, domain: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::DELETE,
                &format!("/v1/apple_pay/domains/{}", segment(domain)),
                params.into(),
            )
            .await
    }

    /// Retrieve an apple pay domain.
    ///
    /// `GET /v1/apple_pay/domains/{domain}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, domain: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/apple_pay/domains/{}", segment(domain)),
                params.into(),
            )
            .await
    }
}
