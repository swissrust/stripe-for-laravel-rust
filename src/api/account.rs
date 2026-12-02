// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::error::Result;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/account`.
pub struct Account<'a>(pub(crate) &'a Stripe);

impl Account<'_> {
    /// Retrieves the details of an account.
    ///
    /// `GET /v1/account`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::GET, "/v1/account", params.into())
            .await
    }
}
