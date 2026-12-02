// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::error::Result;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/test_helpers/treasury/received_credits`.
pub struct TestHelpersTreasuryReceivedCredits<'a>(pub(crate) &'a Stripe);

impl TestHelpersTreasuryReceivedCredits<'_> {
    /// Simulates a test ReceivedCredit initiated by a third party.
    ///
    /// `POST /v1/test_helpers/treasury/received_credits`
    ///
    /// Required: `amount`, `currency`, `financial_account`, `network`.
    ///
    /// Parameters: `description`, `expand`, `initiating_payment_method_details`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                "/v1/test_helpers/treasury/received_credits",
                params.into(),
            )
            .await
    }
}
