// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/treasury/received_credits`.
pub struct TreasuryReceivedCredits<'a>(pub(crate) &'a Stripe);

impl TreasuryReceivedCredits<'_> {
    /// Returns a list of ReceivedCredits.
    ///
    /// `GET /v1/treasury/received_credits`
    ///
    /// Required: `financial_account`.
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `linked_flows`, `starting_after`, `status`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/treasury/received_credits", params).await
    }

    /// Retrieves the details of an existing ReceivedCredit by passing the unique ReceivedCredit ID from the ReceivedCredit list.
    ///
    /// `GET /v1/treasury/received_credits/{id}`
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
                &format!("/v1/treasury/received_credits/{}", segment(id)),
                params.into(),
            )
            .await
    }
}
