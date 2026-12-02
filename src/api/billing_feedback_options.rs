// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/billing/feedback_options`.
pub struct BillingFeedbackOptions<'a>(pub(crate) &'a Stripe);

impl BillingFeedbackOptions<'_> {
    /// Returns a list of your feedback options.
    ///
    /// `GET /v1/billing/feedback_options`
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`, `status`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/billing/feedback_options", params).await
    }

    /// Creates a new feedback option.
    ///
    /// `POST /v1/billing/feedback_options`
    ///
    /// Required: `description`.
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/billing/feedback_options", params.into())
            .await
    }

    /// Retrieves a feedback option object given an ID.
    ///
    /// `GET /v1/billing/feedback_options/{id}`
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
                &format!("/v1/billing/feedback_options/{}", segment(id)),
                params.into(),
            )
            .await
    }

    /// Updates the description of an existing feedback option.
    ///
    /// `POST /v1/billing/feedback_options/{id}`
    ///
    /// Parameters: `description`, `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, id: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/billing/feedback_options/{}", segment(id)),
                params.into(),
            )
            .await
    }

    /// Deactivates a feedback option.
    ///
    /// `POST /v1/billing/feedback_options/{id}/deactivate`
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
                &format!("/v1/billing/feedback_options/{}/deactivate", segment(id)),
                params.into(),
            )
            .await
    }
}
