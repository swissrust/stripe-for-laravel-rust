// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/prices`.
pub struct Prices<'a>(pub(crate) &'a Stripe);

impl Prices<'_> {
    /// Returns a list of your active prices, excluding inline prices.
    ///
    /// `GET /v1/prices`
    ///
    /// Parameters: `active`, `created`, `currency`, `ending_before`, `expand`, `limit`, `lookup_keys`, `product`, `recurring`, `starting_after`, `type`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/prices", params).await
    }

    /// Creates a new Price for an existing Product.
    ///
    /// `POST /v1/prices`
    ///
    /// Required: `currency`.
    ///
    /// Parameters: `active`, `billing_scheme`, `currency_options`, `custom_unit_amount`, `expand`, `lookup_key`, `metadata`, `nickname`, `product`, `product_data`, `recurring`, `tax_behavior`, `tiers`, `tiers_mode`, and 4 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/prices", params.into())
            .await
    }

    /// Search for prices you’ve previously created using Stripe’s Search Query Language.
    ///
    /// `GET /v1/prices/search`
    ///
    /// Required: `query`.
    ///
    /// Parameters: `expand`, `limit`, `page`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn search(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/prices/search", params).await
    }

    /// Retrieves the price with the given ID.
    ///
    /// `GET /v1/prices/{price}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, price: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/prices/{}", segment(price)),
                params.into(),
            )
            .await
    }

    /// Updates the specified price by setting the values of the parameters passed.
    ///
    /// `POST /v1/prices/{price}`
    ///
    /// Parameters: `active`, `currency_options`, `expand`, `lookup_key`, `metadata`, `nickname`, `tax_behavior`, `transfer_lookup_key`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, price: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/prices/{}", segment(price)),
                params.into(),
            )
            .await
    }
}
