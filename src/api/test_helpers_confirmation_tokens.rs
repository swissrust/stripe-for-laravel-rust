// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::error::Result;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/test_helpers/confirmation_tokens`.
pub struct TestHelpersConfirmationTokens<'a>(pub(crate) &'a Stripe);

impl TestHelpersConfirmationTokens<'_> {
    /// Creates a test mode Confirmation Token server side for your integration tests.
    ///
    /// `POST /v1/test_helpers/confirmation_tokens`
    ///
    /// Parameters: `expand`, `payment_method`, `payment_method_data`, `payment_method_options`, `return_url`, `setup_future_usage`, `shipping`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                "/v1/test_helpers/confirmation_tokens",
                params.into(),
            )
            .await
    }
}
