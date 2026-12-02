// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/tax_codes`.
pub struct TaxCodes<'a>(pub(crate) &'a Stripe);

impl TaxCodes<'_> {
    /// A list of all tax codes available to add to Products in order to allow specific tax calculations.
    ///
    /// `GET /v1/tax_codes`
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/tax_codes", params).await
    }

    /// Retrieves the details of an existing tax code.
    ///
    /// `GET /v1/tax_codes/{id}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, id: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/tax_codes/{}", segment(id)),
                params.into(),
            )
            .await
    }
}
