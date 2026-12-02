// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/webhook_endpoints`.
pub struct WebhookEndpoints<'a>(pub(crate) &'a Stripe);

impl WebhookEndpoints<'_> {
    /// Returns a list of your webhook endpoints.
    ///
    /// `GET /v1/webhook_endpoints`
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/webhook_endpoints", params).await
    }

    /// A webhook endpoint must have a url and a list of enabled_events.
    ///
    /// `POST /v1/webhook_endpoints`
    ///
    /// Required: `enabled_events`, `url`.
    ///
    /// Parameters: `api_version`, `connect`, `description`, `expand`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/webhook_endpoints", params.into())
            .await
    }

    /// You can also delete webhook endpoints via the webhook endpoint management page of the Stripe dashboard.
    ///
    /// `DELETE /v1/webhook_endpoints/{webhook_endpoint}`
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn delete(
        &self,
        webhook_endpoint: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::DELETE,
                &format!("/v1/webhook_endpoints/{}", segment(webhook_endpoint)),
                params.into(),
            )
            .await
    }

    /// Retrieves the webhook endpoint with the given ID.
    ///
    /// `GET /v1/webhook_endpoints/{webhook_endpoint}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(
        &self,
        webhook_endpoint: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/webhook_endpoints/{}", segment(webhook_endpoint)),
                params.into(),
            )
            .await
    }

    /// Updates the webhook endpoint.
    ///
    /// `POST /v1/webhook_endpoints/{webhook_endpoint}`
    ///
    /// Parameters: `description`, `disabled`, `enabled_events`, `expand`, `metadata`, `url`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(
        &self,
        webhook_endpoint: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/webhook_endpoints/{}", segment(webhook_endpoint)),
                params.into(),
            )
            .await
    }
}
