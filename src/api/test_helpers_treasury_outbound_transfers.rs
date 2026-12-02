// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/test_helpers/treasury/outbound_transfers`.
pub struct TestHelpersTreasuryOutboundTransfers<'a>(pub(crate) &'a Stripe);

impl TestHelpersTreasuryOutboundTransfers<'_> {
    /// Updates a test OutboundTransfer with tracking details.
    ///
    /// `POST /v1/test_helpers/treasury/outbound_transfers/{outbound_transfer}`
    ///
    /// Required: `tracking_details`.
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(
        &self,
        outbound_transfer: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/test_helpers/treasury/outbound_transfers/{}",
                    segment(outbound_transfer)
                ),
                params.into(),
            )
            .await
    }

    /// Transitions a test OutboundTransfer to the failed status.
    ///
    /// `POST /v1/test_helpers/treasury/outbound_transfers/{outbound_transfer}/fail`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn fail(&self, outbound_transfer: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/test_helpers/treasury/outbound_transfers/{}/fail",
                    segment(outbound_transfer)
                ),
                params.into(),
            )
            .await
    }

    /// Transitions a test OutboundTransfer to the posted status.
    ///
    /// `POST /v1/test_helpers/treasury/outbound_transfers/{outbound_transfer}/post`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn post(&self, outbound_transfer: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/test_helpers/treasury/outbound_transfers/{}/post",
                    segment(outbound_transfer)
                ),
                params.into(),
            )
            .await
    }

    /// Transitions a test OutboundTransfer to the returned status.
    ///
    /// `POST /v1/test_helpers/treasury/outbound_transfers/{outbound_transfer}/return`
    ///
    /// Parameters: `expand`, `returned_details`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn return_outbound_transfer(
        &self,
        outbound_transfer: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/test_helpers/treasury/outbound_transfers/{}/return",
                    segment(outbound_transfer)
                ),
                params.into(),
            )
            .await
    }
}
