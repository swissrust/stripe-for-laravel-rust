// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/subscription_schedules`.
pub struct SubscriptionSchedules<'a>(pub(crate) &'a Stripe);

impl SubscriptionSchedules<'_> {
    /// Retrieves the list of your subscription schedules.
    ///
    /// `GET /v1/subscription_schedules`
    ///
    /// Parameters: `canceled_at`, `completed_at`, `created`, `customer`, `customer_account`, `ending_before`, `expand`, `limit`, `released_at`, `scheduled`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/subscription_schedules", params).await
    }

    /// Creates a new subscription schedule object.
    ///
    /// `POST /v1/subscription_schedules`
    ///
    /// Parameters: `billing_mode`, `customer`, `customer_account`, `default_settings`, `end_behavior`, `expand`, `from_subscription`, `metadata`, `pause_schedules`, `phases`, `start_date`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/subscription_schedules", params.into())
            .await
    }

    /// Retrieves the details of an existing subscription schedule.
    ///
    /// `GET /v1/subscription_schedules/{schedule}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, schedule: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/subscription_schedules/{}", segment(schedule)),
                params.into(),
            )
            .await
    }

    /// Updates an existing subscription schedule.
    ///
    /// `POST /v1/subscription_schedules/{schedule}`
    ///
    /// Parameters: `default_settings`, `end_behavior`, `expand`, `metadata`, `pause_schedules`, `phases`, `proration_behavior`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, schedule: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/subscription_schedules/{}", segment(schedule)),
                params.into(),
            )
            .await
    }

    /// Cancels a subscription schedule and its associated subscription immediately (if the subscription schedule has an active subscription).
    ///
    /// `POST /v1/subscription_schedules/{schedule}/cancel`
    ///
    /// Parameters: `expand`, `invoice_now`, `prorate`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn cancel(&self, schedule: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/subscription_schedules/{}/cancel", segment(schedule)),
                params.into(),
            )
            .await
    }

    /// Releases the subscription schedule immediately, which will stop scheduling of its phases, but leave any existing subscription in place.
    ///
    /// `POST /v1/subscription_schedules/{schedule}/release`
    ///
    /// Parameters: `expand`, `preserve_cancel_date`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn release(&self, schedule: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/subscription_schedules/{}/release", segment(schedule)),
                params.into(),
            )
            .await
    }
}
