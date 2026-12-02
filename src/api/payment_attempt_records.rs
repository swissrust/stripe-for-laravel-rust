// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/payment_attempt_records`.
pub struct PaymentAttemptRecords<'a>(pub(crate) &'a Stripe);

impl PaymentAttemptRecords<'_> {
    /// List all the Payment Attempt Records attached to the specified Payment Record.
    ///
    /// `GET /v1/payment_attempt_records`
    ///
    /// Required: `payment_record`.
    ///
    /// Parameters: `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/payment_attempt_records", params).await
    }

    /// Retrieves a Payment Attempt Record with the given ID
    ///
    /// `GET /v1/payment_attempt_records/{id}`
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
                &format!("/v1/payment_attempt_records/{}", segment(id)),
                params.into(),
            )
            .await
    }
}
