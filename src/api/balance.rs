// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::error::Result;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/balance`.
pub struct Balance<'a>(pub(crate) &'a Stripe);

impl Balance<'_> {
    /// Retrieves the current account balance, based on the authentication that was used to make the request.
    ///
    /// `GET /v1/balance`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::GET, "/v1/balance", params.into())
            .await
    }
}
