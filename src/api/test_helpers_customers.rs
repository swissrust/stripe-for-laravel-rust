// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/test_helpers/customers`.
pub struct TestHelpersCustomers<'a>(pub(crate) &'a Stripe);

impl TestHelpersCustomers<'_> {
    /// Create a test incoming bank transfer
    ///
    /// `POST /v1/test_helpers/customers/{customer}/fund_cash_balance`
    ///
    /// Required: `amount`, `currency`.
    ///
    /// Parameters: `expand`, `reference`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn fund_cash_balance(
        &self,
        customer: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/test_helpers/customers/{}/fund_cash_balance",
                    segment(customer)
                ),
                params.into(),
            )
            .await
    }
}
