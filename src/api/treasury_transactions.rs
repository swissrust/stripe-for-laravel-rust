// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/treasury/transactions`.
pub struct TreasuryTransactions<'a>(pub(crate) &'a Stripe);

impl TreasuryTransactions<'_> {
    /// Retrieves a list of Transaction objects.
    ///
    /// `GET /v1/treasury/transactions`
    ///
    /// Required: `financial_account`.
    ///
    /// Parameters: `created`, `ending_before`, `expand`, `limit`, `order_by`, `starting_after`, `status`, `status_transitions`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/treasury/transactions", params).await
    }

    /// Retrieves the details of an existing Transaction.
    ///
    /// `GET /v1/treasury/transactions/{id}`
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
                &format!("/v1/treasury/transactions/{}", segment(id)),
                params.into(),
            )
            .await
    }
}
