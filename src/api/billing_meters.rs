// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/billing/meters`.
pub struct BillingMeters<'a>(pub(crate) &'a Stripe);

impl BillingMeters<'_> {
    /// Retrieve a list of billing meters.
    ///
    /// `GET /v1/billing/meters`
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`, `status`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/billing/meters", params).await
    }

    /// Creates a billing meter.
    ///
    /// `POST /v1/billing/meters`
    ///
    /// Required: `default_aggregation`, `display_name`, `event_name`.
    ///
    /// Parameters: `customer_mapping`, `event_time_window`, `expand`, `value_settings`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/billing/meters", params.into())
            .await
    }

    /// Retrieves a billing meter given an ID.
    ///
    /// `GET /v1/billing/meters/{id}`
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
                &format!("/v1/billing/meters/{}", segment(id)),
                params.into(),
            )
            .await
    }

    /// Updates a billing meter.
    ///
    /// `POST /v1/billing/meters/{id}`
    ///
    /// Parameters: `display_name`, `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, id: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/billing/meters/{}", segment(id)),
                params.into(),
            )
            .await
    }

    /// When a meter is deactivated, no more meter events will be accepted for this meter.
    ///
    /// `POST /v1/billing/meters/{id}/deactivate`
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
                &format!("/v1/billing/meters/{}/deactivate", segment(id)),
                params.into(),
            )
            .await
    }

    /// Retrieve a list of billing meter event summaries.
    ///
    /// `GET /v1/billing/meters/{id}/event_summaries`
    ///
    /// Required: `customer`, `end_time`, `start_time`.
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`, `value_grouping_window`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list_event_summaries(&self, id: &str, params: impl Into<Params>) -> Result<List> {
        self.0
            .list(
                &format!("/v1/billing/meters/{}/event_summaries", segment(id)),
                params,
            )
            .await
    }

    /// When a meter is reactivated, events for this meter can be accepted and you can attach the meter to a price.
    ///
    /// `POST /v1/billing/meters/{id}/reactivate`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn reactivate(&self, id: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/billing/meters/{}/reactivate", segment(id)),
                params.into(),
            )
            .await
    }
}
