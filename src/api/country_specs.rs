// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/country_specs`.
pub struct CountrySpecs<'a>(pub(crate) &'a Stripe);

impl CountrySpecs<'_> {
    /// Lists all Country Spec objects available in the API.
    ///
    /// `GET /v1/country_specs`
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/country_specs", params).await
    }

    /// Returns a Country Spec for a given Country code.
    ///
    /// `GET /v1/country_specs/{country}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, country: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/country_specs/{}", segment(country)),
                params.into(),
            )
            .await
    }
}
