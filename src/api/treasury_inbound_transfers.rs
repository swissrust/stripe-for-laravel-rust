// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/treasury/inbound_transfers`.
pub struct TreasuryInboundTransfers<'a>(pub(crate) &'a Stripe);

impl TreasuryInboundTransfers<'_> {
    /// Returns a list of InboundTransfers sent from the specified FinancialAccount.
    ///
    /// `GET /v1/treasury/inbound_transfers`
    ///
    /// Required: `financial_account`.
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`, `status`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/treasury/inbound_transfers", params).await
    }

    /// Creates an InboundTransfer.
    ///
    /// `POST /v1/treasury/inbound_transfers`
    ///
    /// Required: `amount`, `currency`, `financial_account`, `origin_payment_method`.
    ///
    /// Parameters: `description`, `expand`, `metadata`, `statement_descriptor`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                "/v1/treasury/inbound_transfers",
                params.into(),
            )
            .await
    }

    /// Retrieves the details of an existing InboundTransfer.
    ///
    /// `GET /v1/treasury/inbound_transfers/{id}`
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
                &format!("/v1/treasury/inbound_transfers/{}", segment(id)),
                params.into(),
            )
            .await
    }

    /// Cancels an InboundTransfer.
    ///
    /// `POST /v1/treasury/inbound_transfers/{inbound_transfer}/cancel`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn cancel(
        &self,
        inbound_transfer: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/treasury/inbound_transfers/{}/cancel",
                    segment(inbound_transfer)
                ),
                params.into(),
            )
            .await
    }
}
