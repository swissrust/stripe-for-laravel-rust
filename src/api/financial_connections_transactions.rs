// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/financial_connections/transactions`.
pub struct FinancialConnectionsTransactions<'a>(pub(crate) &'a Stripe);

impl FinancialConnectionsTransactions<'_> {
    /// Returns a list of Financial Connections Transaction objects.
    ///
    /// `GET /v1/financial_connections/transactions`
    ///
    /// Required: `account`.
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`, `transacted_at`, `transaction_refresh`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0
            .list("/v1/financial_connections/transactions", params)
            .await
    }

    /// Retrieves the details of a Financial Connections Transaction
    ///
    /// `GET /v1/financial_connections/transactions/{transaction}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, transaction: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!(
                    "/v1/financial_connections/transactions/{}",
                    segment(transaction)
                ),
                params.into(),
            )
            .await
    }
}
