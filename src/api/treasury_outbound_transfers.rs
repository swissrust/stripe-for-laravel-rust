// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/treasury/outbound_transfers`.
pub struct TreasuryOutboundTransfers<'a>(pub(crate) &'a Stripe);

impl TreasuryOutboundTransfers<'_> {
    /// Returns a list of OutboundTransfers sent from the specified FinancialAccount.
    ///
    /// `GET /v1/treasury/outbound_transfers`
    ///
    /// Required: `financial_account`.
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`, `status`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/treasury/outbound_transfers", params).await
    }

    /// Creates an OutboundTransfer.
    ///
    /// `POST /v1/treasury/outbound_transfers`
    ///
    /// Required: `amount`, `currency`, `financial_account`.
    ///
    /// Parameters: `description`, `destination_payment_method`, `destination_payment_method_data`, `destination_payment_method_options`, `expand`, `metadata`, `statement_descriptor`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                "/v1/treasury/outbound_transfers",
                params.into(),
            )
            .await
    }

    /// Retrieves the details of an existing OutboundTransfer by passing the unique OutboundTransfer ID from either the OutboundTransfer creation request or OutboundTransfer list.
    ///
    /// `GET /v1/treasury/outbound_transfers/{outbound_transfer}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(
        &self,
        outbound_transfer: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!(
                    "/v1/treasury/outbound_transfers/{}",
                    segment(outbound_transfer)
                ),
                params.into(),
            )
            .await
    }

    /// An OutboundTransfer can be canceled if the funds have not yet been paid out.
    ///
    /// `POST /v1/treasury/outbound_transfers/{outbound_transfer}/cancel`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn cancel(
        &self,
        outbound_transfer: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/treasury/outbound_transfers/{}/cancel",
                    segment(outbound_transfer)
                ),
                params.into(),
            )
            .await
    }
}
