// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::error::Result;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/customer_sessions`.
pub struct CustomerSessions<'a>(pub(crate) &'a Stripe);

impl CustomerSessions<'_> {
    /// Creates a Customer Session object that includes a single-use client secret that you can use on your front-end to grant client-side API access for certain customer resources.
    ///
    /// `POST /v1/customer_sessions`
    ///
    /// Required: `components`.
    ///
    /// Parameters: `customer`, `customer_account`, `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/customer_sessions", params.into())
            .await
    }
}
