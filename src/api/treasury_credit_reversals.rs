// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/treasury/credit_reversals`.
pub struct TreasuryCreditReversals<'a>(pub(crate) &'a Stripe);

impl TreasuryCreditReversals<'_> {
    /// Returns a list of CreditReversals.
    ///
    /// `GET /v1/treasury/credit_reversals`
    ///
    /// Required: `financial_account`.
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `received_credit`, `starting_after`, `status`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/treasury/credit_reversals", params).await
    }

    /// Reverses a ReceivedCredit and creates a CreditReversal object.
    ///
    /// `POST /v1/treasury/credit_reversals`
    ///
    /// Required: `received_credit`.
    ///
    /// Parameters: `expand`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/treasury/credit_reversals", params.into())
            .await
    }

    /// Retrieves the details of an existing CreditReversal by passing the unique CreditReversal ID from either the CreditReversal creation request or CreditReversal list
    ///
    /// `GET /v1/treasury/credit_reversals/{credit_reversal}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(
        &self,
        credit_reversal: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/treasury/credit_reversals/{}", segment(credit_reversal)),
                params.into(),
            )
            .await
    }
}
