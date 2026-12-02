// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/test_helpers/treasury/outbound_payments`.
pub struct TestHelpersTreasuryOutboundPayments<'a>(pub(crate) &'a Stripe);

impl TestHelpersTreasuryOutboundPayments<'_> {
    /// Updates a test OutboundPayment with tracking details.
    ///
    /// `POST /v1/test_helpers/treasury/outbound_payments/{id}`
    ///
    /// Required: `tracking_details`.
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, id: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/test_helpers/treasury/outbound_payments/{}",
                    segment(id)
                ),
                params.into(),
            )
            .await
    }

    /// Transitions a test OutboundPayment to the failed status.
    ///
    /// `POST /v1/test_helpers/treasury/outbound_payments/{id}/fail`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn fail(&self, id: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/test_helpers/treasury/outbound_payments/{}/fail",
                    segment(id)
                ),
                params.into(),
            )
            .await
    }

    /// Transitions a test OutboundPayment to the posted status.
    ///
    /// `POST /v1/test_helpers/treasury/outbound_payments/{id}/post`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn post(&self, id: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/test_helpers/treasury/outbound_payments/{}/post",
                    segment(id)
                ),
                params.into(),
            )
            .await
    }

    /// Transitions a test OutboundPayment to the returned status.
    ///
    /// `POST /v1/test_helpers/treasury/outbound_payments/{id}/return`
    ///
    /// Parameters: `expand`, `returned_details`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn return_outbound_payment(
        &self,
        id: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/test_helpers/treasury/outbound_payments/{}/return",
                    segment(id)
                ),
                params.into(),
            )
            .await
    }
}
