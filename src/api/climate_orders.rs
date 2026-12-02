// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/climate/orders`.
pub struct ClimateOrders<'a>(pub(crate) &'a Stripe);

impl ClimateOrders<'_> {
    /// Lists all Climate order objects.
    ///
    /// `GET /v1/climate/orders`
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/climate/orders", params).await
    }

    /// Creates a Climate order object for a given Climate product.
    ///
    /// `POST /v1/climate/orders`
    ///
    /// Required: `product`.
    ///
    /// Parameters: `amount`, `beneficiary`, `currency`, `expand`, `metadata`, `metric_tons`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/climate/orders", params.into())
            .await
    }

    /// Retrieves the details of a Climate order object with the given ID.
    ///
    /// `GET /v1/climate/orders/{order}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, order: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/climate/orders/{}", segment(order)),
                params.into(),
            )
            .await
    }

    /// Updates the specified order by setting the values of the parameters passed.
    ///
    /// `POST /v1/climate/orders/{order}`
    ///
    /// Parameters: `beneficiary`, `expand`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, order: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/climate/orders/{}", segment(order)),
                params.into(),
            )
            .await
    }

    /// Cancels a Climate order.
    ///
    /// `POST /v1/climate/orders/{order}/cancel`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn cancel(&self, order: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/climate/orders/{}/cancel", segment(order)),
                params.into(),
            )
            .await
    }
}
