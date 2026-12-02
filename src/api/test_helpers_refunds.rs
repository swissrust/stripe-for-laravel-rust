// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/test_helpers/refunds`.
pub struct TestHelpersRefunds<'a>(pub(crate) &'a Stripe);

impl TestHelpersRefunds<'_> {
    /// Expire a refund with a status of requires_action.
    ///
    /// `POST /v1/test_helpers/refunds/{refund}/expire`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn expire(&self, refund: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/test_helpers/refunds/{}/expire", segment(refund)),
                params.into(),
            )
            .await
    }
}
