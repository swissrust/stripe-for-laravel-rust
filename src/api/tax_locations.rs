// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/tax/locations`.
pub struct TaxLocations<'a>(pub(crate) &'a Stripe);

impl TaxLocations<'_> {
    /// Retrieve a list of all tax locations.
    ///
    /// `GET /v1/tax/locations`
    ///
    /// Required: `type`.
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/tax/locations", params).await
    }

    /// Create a tax location to use in calculating taxes for a service, ticket, or other type of product.
    ///
    /// `POST /v1/tax/locations`
    ///
    /// Required: `address`, `type`.
    ///
    /// Parameters: `description`, `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/tax/locations", params.into())
            .await
    }

    /// Fetch the details of a specific tax location using its unique identifier.
    ///
    /// `GET /v1/tax/locations/{location}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, location: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/tax/locations/{}", segment(location)),
                params.into(),
            )
            .await
    }
}
