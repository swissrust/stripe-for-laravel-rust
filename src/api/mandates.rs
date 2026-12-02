// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/mandates`.
pub struct Mandates<'a>(pub(crate) &'a Stripe);

impl Mandates<'_> {
    /// Retrieves a Mandate object.
    ///
    /// `GET /v1/mandates/{mandate}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, mandate: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/mandates/{}", segment(mandate)),
                params.into(),
            )
            .await
    }
}
