// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/billing/alerts`.
pub struct BillingAlerts<'a>(pub(crate) &'a Stripe);

impl BillingAlerts<'_> {
    /// Lists billing active and inactive alerts
    ///
    /// `GET /v1/billing/alerts`
    ///
    /// Parameters: `alert_type`, `ending_before`, `expand`, `limit`, `meter`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/billing/alerts", params).await
    }

    /// Creates a billing alert
    ///
    /// `POST /v1/billing/alerts`
    ///
    /// Required: `alert_type`, `title`.
    ///
    /// Parameters: `expand`, `usage_threshold`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/billing/alerts", params.into())
            .await
    }

    /// Retrieves a billing alert given an ID
    ///
    /// `GET /v1/billing/alerts/{id}`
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
                &format!("/v1/billing/alerts/{}", segment(id)),
                params.into(),
            )
            .await
    }

    /// Reactivates this alert, allowing it to trigger again.
    ///
    /// `POST /v1/billing/alerts/{id}/activate`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn activate(&self, id: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/billing/alerts/{}/activate", segment(id)),
                params.into(),
            )
            .await
    }

    /// Archives this alert, removing it from the list view and APIs.
    ///
    /// `POST /v1/billing/alerts/{id}/archive`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn archive(&self, id: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/billing/alerts/{}/archive", segment(id)),
                params.into(),
            )
            .await
    }

    /// Deactivates this alert, preventing it from triggering.
    ///
    /// `POST /v1/billing/alerts/{id}/deactivate`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn deactivate(&self, id: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/billing/alerts/{}/deactivate", segment(id)),
                params.into(),
            )
            .await
    }
}
