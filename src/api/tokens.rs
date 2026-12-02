// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/tokens`.
pub struct Tokens<'a>(pub(crate) &'a Stripe);

impl Tokens<'_> {
    /// Creates a single-use token that represents a bank account’s details.
    ///
    /// `POST /v1/tokens`
    ///
    /// Parameters: `account`, `bank_account`, `card`, `customer`, `cvc_update`, `expand`, `person`, `pii`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/tokens", params.into())
            .await
    }

    /// Retrieves the token with the given ID.
    ///
    /// `GET /v1/tokens/{token}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, token: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/tokens/{}", segment(token)),
                params.into(),
            )
            .await
    }
}
