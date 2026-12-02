// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/balance_transactions`.
pub struct BalanceTransactions<'a>(pub(crate) &'a Stripe);

impl BalanceTransactions<'_> {
    /// Returns a list of transactions that have contributed to the Stripe account balance (for example, charges, transfers, and so on).
    ///
    /// `GET /v1/balance_transactions`
    ///
    /// Parameters: `created`, `currency`, `ending_before`, `expand`, `limit`, `payout`, `source`, `starting_after`, `type`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/balance_transactions", params).await
    }

    /// Retrieves the balance transaction with the given ID.
    ///
    /// `GET /v1/balance_transactions/{id}`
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
                &format!("/v1/balance_transactions/{}", segment(id)),
                params.into(),
            )
            .await
    }
}
