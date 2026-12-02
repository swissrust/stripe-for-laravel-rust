// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/climate/products`.
pub struct ClimateProducts<'a>(pub(crate) &'a Stripe);

impl ClimateProducts<'_> {
    /// Lists all available Climate product objects.
    ///
    /// `GET /v1/climate/products`
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/climate/products", params).await
    }

    /// Retrieves the details of a Climate product with the given ID.
    ///
    /// `GET /v1/climate/products/{product}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, product: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/climate/products/{}", segment(product)),
                params.into(),
            )
            .await
    }
}
