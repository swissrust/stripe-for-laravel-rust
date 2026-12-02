// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/treasury/outbound_payments`.
pub struct TreasuryOutboundPayments<'a>(pub(crate) &'a Stripe);

impl TreasuryOutboundPayments<'_> {
    /// Returns a list of OutboundPayments sent from the specified FinancialAccount.
    ///
    /// `GET /v1/treasury/outbound_payments`
    ///
    /// Required: `financial_account`.
    ///
    /// Parameters: `created`, `customer`, `ending_before`, `expand`, `limit`, `starting_after`, `status`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/treasury/outbound_payments", params).await
    }

    /// Creates an OutboundPayment.
    ///
    /// `POST /v1/treasury/outbound_payments`
    ///
    /// Required: `amount`, `currency`, `financial_account`.
    ///
    /// Parameters: `customer`, `description`, `destination_payment_method`, `destination_payment_method_data`, `destination_payment_method_options`, `end_user_details`, `expand`, `metadata`, `statement_descriptor`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                "/v1/treasury/outbound_payments",
                params.into(),
            )
            .await
    }

    /// Retrieves the details of an existing OutboundPayment by passing the unique OutboundPayment ID from either the OutboundPayment creation request or OutboundPayment list.
    ///
    /// `GET /v1/treasury/outbound_payments/{id}`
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
                &format!("/v1/treasury/outbound_payments/{}", segment(id)),
                params.into(),
            )
            .await
    }

    /// Cancel an OutboundPayment.
    ///
    /// `POST /v1/treasury/outbound_payments/{id}/cancel`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn cancel(&self, id: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/treasury/outbound_payments/{}/cancel", segment(id)),
                params.into(),
            )
            .await
    }
}
