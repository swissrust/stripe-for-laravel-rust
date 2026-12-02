// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/coupons`.
pub struct Coupons<'a>(pub(crate) &'a Stripe);

impl Coupons<'_> {
    /// Returns a list of your coupons.
    ///
    /// `GET /v1/coupons`
    ///
    /// Parameters: `created`, `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/coupons", params).await
    }

    /// You can create coupons easily via the coupon management page of the Stripe dashboard.
    ///
    /// `POST /v1/coupons`
    ///
    /// Parameters: `amount_off`, `applies_to`, `currency`, `currency_options`, `duration`, `duration_in_months`, `expand`, `id`, `max_redemptions`, `metadata`, `name`, `percent_off`, `redeem_by`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/coupons", params.into())
            .await
    }

    /// You can delete coupons via the coupon management page of the Stripe dashboard.
    ///
    /// `DELETE /v1/coupons/{coupon}`
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn delete(&self, coupon: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::DELETE,
                &format!("/v1/coupons/{}", segment(coupon)),
                params.into(),
            )
            .await
    }

    /// Retrieves the coupon with the given ID.
    ///
    /// `GET /v1/coupons/{coupon}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, coupon: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/coupons/{}", segment(coupon)),
                params.into(),
            )
            .await
    }

    /// Updates the metadata of a coupon.
    ///
    /// `POST /v1/coupons/{coupon}`
    ///
    /// Parameters: `currency_options`, `expand`, `metadata`, `name`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, coupon: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/coupons/{}", segment(coupon)),
                params.into(),
            )
            .await
    }
}
