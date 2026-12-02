// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::error::Result;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/tax/associations`.
pub struct TaxAssociations<'a>(pub(crate) &'a Stripe);

impl TaxAssociations<'_> {
    /// Finds a tax association object by PaymentIntent id.
    ///
    /// `GET /v1/tax/associations/find`
    ///
    /// Required: `payment_intent`.
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn find(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::GET, "/v1/tax/associations/find", params.into())
            .await
    }
}
