// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/forwarding/requests`.
pub struct ForwardingRequests<'a>(pub(crate) &'a Stripe);

impl ForwardingRequests<'_> {
    /// Lists all ForwardingRequest objects.
    ///
    /// `GET /v1/forwarding/requests`
    ///
    /// Parameters: `created`, `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/forwarding/requests", params).await
    }

    /// Creates a ForwardingRequest object.
    ///
    /// `POST /v1/forwarding/requests`
    ///
    /// Required: `payment_method`, `replacements`, `url`.
    ///
    /// Parameters: `expand`, `metadata`, `request`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/forwarding/requests", params.into())
            .await
    }

    /// Retrieves a ForwardingRequest object.
    ///
    /// `GET /v1/forwarding/requests/{id}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, id: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/forwarding/requests/{}", segment(id)),
                params.into(),
            )
            .await
    }
}
