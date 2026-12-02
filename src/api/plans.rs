// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/plans`.
pub struct Plans<'a>(pub(crate) &'a Stripe);

impl Plans<'_> {
    /// Returns a list of your plans.
    ///
    /// `GET /v1/plans`
    ///
    /// Parameters: `active`, `created`, `ending_before`, `expand`, `limit`, `product`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/plans", params).await
    }

    /// You can now model subscriptions more flexibly using the Prices API.
    ///
    /// `POST /v1/plans`
    ///
    /// Required: `currency`, `interval`.
    ///
    /// Parameters: `active`, `amount`, `amount_decimal`, `billing_scheme`, `expand`, `id`, `interval_count`, `metadata`, `meter`, `nickname`, `product`, `tiers`, `tiers_mode`, `transform_usage`, and 2 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/plans", params.into())
            .await
    }

    /// Deleting plans means new subscribers can’t be added.
    ///
    /// `DELETE /v1/plans/{plan}`
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn delete(&self, plan: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::DELETE,
                &format!("/v1/plans/{}", segment(plan)),
                params.into(),
            )
            .await
    }

    /// Retrieves the plan with the given ID.
    ///
    /// `GET /v1/plans/{plan}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, plan: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/plans/{}", segment(plan)),
                params.into(),
            )
            .await
    }

    /// Updates the specified plan by setting the values of the parameters passed.
    ///
    /// `POST /v1/plans/{plan}`
    ///
    /// Parameters: `active`, `expand`, `metadata`, `nickname`, `product`, `trial_period_days`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, plan: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/plans/{}", segment(plan)),
                params.into(),
            )
            .await
    }
}
