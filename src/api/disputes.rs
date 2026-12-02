// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/disputes`.
pub struct Disputes<'a>(pub(crate) &'a Stripe);

impl Disputes<'_> {
    /// Returns a list of your disputes.
    ///
    /// `GET /v1/disputes`
    ///
    /// Parameters: `charge`, `created`, `ending_before`, `expand`, `limit`, `payment_intent`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/disputes", params).await
    }

    /// Retrieves the dispute with the given ID.
    ///
    /// `GET /v1/disputes/{dispute}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, dispute: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/disputes/{}", segment(dispute)),
                params.into(),
            )
            .await
    }

    /// When you get a dispute, contacting your customer is always the best first step.
    ///
    /// `POST /v1/disputes/{dispute}`
    ///
    /// Parameters: `evidence`, `expand`, `intended_submission_method`, `metadata`, `submit`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, dispute: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/disputes/{}", segment(dispute)),
                params.into(),
            )
            .await
    }

    /// Closing the dispute for a charge indicates that you do not have any evidence to submit and are essentially dismissing the dispute (accepting it), acknowledging it as lost.
    ///
    /// `POST /v1/disputes/{dispute}/close`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn close(&self, dispute: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/disputes/{}/close", segment(dispute)),
                params.into(),
            )
            .await
    }
}
