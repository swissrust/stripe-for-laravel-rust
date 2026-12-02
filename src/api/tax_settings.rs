// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::error::Result;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/tax/settings`.
pub struct TaxSettings<'a>(pub(crate) &'a Stripe);

impl TaxSettings<'_> {
    /// Retrieves Tax Settings for a merchant.
    ///
    /// `GET /v1/tax/settings`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::GET, "/v1/tax/settings", params.into())
            .await
    }

    /// Updates Tax Settings parameters used in tax calculations.
    ///
    /// `POST /v1/tax/settings`
    ///
    /// Parameters: `defaults`, `expand`, `head_office`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/tax/settings", params.into())
            .await
    }
}
