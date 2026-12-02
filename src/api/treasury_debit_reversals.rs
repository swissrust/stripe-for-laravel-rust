// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/treasury/debit_reversals`.
pub struct TreasuryDebitReversals<'a>(pub(crate) &'a Stripe);

impl TreasuryDebitReversals<'_> {
    /// Returns a list of DebitReversals.
    ///
    /// `GET /v1/treasury/debit_reversals`
    ///
    /// Required: `financial_account`.
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `received_debit`, `resolution`, `starting_after`, `status`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/treasury/debit_reversals", params).await
    }

    /// Reverses a ReceivedDebit and creates a DebitReversal object.
    ///
    /// `POST /v1/treasury/debit_reversals`
    ///
    /// Required: `received_debit`.
    ///
    /// Parameters: `expand`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/treasury/debit_reversals", params.into())
            .await
    }

    /// Retrieves a DebitReversal object.
    ///
    /// `GET /v1/treasury/debit_reversals/{debit_reversal}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(
        &self,
        debit_reversal: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/treasury/debit_reversals/{}", segment(debit_reversal)),
                params.into(),
            )
            .await
    }
}
