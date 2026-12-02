// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/test_helpers/treasury/inbound_transfers`.
pub struct TestHelpersTreasuryInboundTransfers<'a>(pub(crate) &'a Stripe);

impl TestHelpersTreasuryInboundTransfers<'_> {
    /// Transitions a test InboundTransfer to the failed status.
    ///
    /// `POST /v1/test_helpers/treasury/inbound_transfers/{id}/fail`
    ///
    /// Parameters: `expand`, `failure_details`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn fail(&self, id: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/test_helpers/treasury/inbound_transfers/{}/fail",
                    segment(id)
                ),
                params.into(),
            )
            .await
    }

    /// Marks the test InboundTransfer object as returned and links the InboundTransfer to a ReceivedDebit.
    ///
    /// `POST /v1/test_helpers/treasury/inbound_transfers/{id}/return`
    ///
    /// Parameters: `expand`, `failure_details`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn return_inbound_transfer(
        &self,
        id: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/test_helpers/treasury/inbound_transfers/{}/return",
                    segment(id)
                ),
                params.into(),
            )
            .await
    }

    /// Transitions a test InboundTransfer to the succeeded status.
    ///
    /// `POST /v1/test_helpers/treasury/inbound_transfers/{id}/succeed`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn succeed(&self, id: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/test_helpers/treasury/inbound_transfers/{}/succeed",
                    segment(id)
                ),
                params.into(),
            )
            .await
    }
}
