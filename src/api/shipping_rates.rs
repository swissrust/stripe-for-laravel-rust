// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/shipping_rates`.
pub struct ShippingRates<'a>(pub(crate) &'a Stripe);

impl ShippingRates<'_> {
    /// Returns a list of your shipping rates.
    ///
    /// `GET /v1/shipping_rates`
    ///
    /// Parameters: `active`, `created`, `currency`, `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/shipping_rates", params).await
    }

    /// Creates a new shipping rate object.
    ///
    /// `POST /v1/shipping_rates`
    ///
    /// Required: `display_name`.
    ///
    /// Parameters: `delivery_estimate`, `expand`, `fixed_amount`, `metadata`, `tax_behavior`, `tax_code`, `type`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/shipping_rates", params.into())
            .await
    }

    /// Returns the shipping rate object with the given ID.
    ///
    /// `GET /v1/shipping_rates/{shipping_rate_token}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(
        &self,
        shipping_rate_token: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/shipping_rates/{}", segment(shipping_rate_token)),
                params.into(),
            )
            .await
    }

    /// Updates an existing shipping rate object.
    ///
    /// `POST /v1/shipping_rates/{shipping_rate_token}`
    ///
    /// Parameters: `active`, `expand`, `fixed_amount`, `metadata`, `tax_behavior`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(
        &self,
        shipping_rate_token: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/shipping_rates/{}", segment(shipping_rate_token)),
                params.into(),
            )
            .await
    }
}
