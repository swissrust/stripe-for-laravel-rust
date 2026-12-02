// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/payouts`.
pub struct Payouts<'a>(pub(crate) &'a Stripe);

impl Payouts<'_> {
    /// Returns a list of existing payouts sent to third-party bank accounts or payouts that Stripe sent to you.
    ///
    /// `GET /v1/payouts`
    ///
    /// Parameters: `arrival_date`, `created`, `destination`, `ending_before`, `expand`, `limit`, `starting_after`, `status`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/payouts", params).await
    }

    /// To send funds to your own bank account, create a new payout object.
    ///
    /// `POST /v1/payouts`
    ///
    /// Required: `amount`, `currency`.
    ///
    /// Parameters: `description`, `destination`, `expand`, `metadata`, `method`, `payout_method`, `source_type`, `statement_descriptor`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/payouts", params.into())
            .await
    }

    /// Retrieves the details of an existing payout.
    ///
    /// `GET /v1/payouts/{payout}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, payout: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/payouts/{}", segment(payout)),
                params.into(),
            )
            .await
    }

    /// Updates the specified payout by setting the values of the parameters you pass.
    ///
    /// `POST /v1/payouts/{payout}`
    ///
    /// Parameters: `expand`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, payout: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/payouts/{}", segment(payout)),
                params.into(),
            )
            .await
    }

    /// You can cancel a previously created payout if its status is pending.
    ///
    /// `POST /v1/payouts/{payout}/cancel`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn cancel(&self, payout: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/payouts/{}/cancel", segment(payout)),
                params.into(),
            )
            .await
    }

    /// Reverses a payout by debiting the destination bank account.
    ///
    /// `POST /v1/payouts/{payout}/reverse`
    ///
    /// Parameters: `expand`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn reverse(&self, payout: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/payouts/{}/reverse", segment(payout)),
                params.into(),
            )
            .await
    }
}
