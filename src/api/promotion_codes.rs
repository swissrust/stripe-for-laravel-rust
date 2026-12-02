// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/promotion_codes`.
pub struct PromotionCodes<'a>(pub(crate) &'a Stripe);

impl PromotionCodes<'_> {
    /// Returns a list of your promotion codes.
    ///
    /// `GET /v1/promotion_codes`
    ///
    /// Parameters: `active`, `code`, `coupon`, `created`, `customer`, `customer_account`, `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/promotion_codes", params).await
    }

    /// A promotion code points to an underlying promotion.
    ///
    /// `POST /v1/promotion_codes`
    ///
    /// Required: `promotion`.
    ///
    /// Parameters: `active`, `code`, `customer`, `customer_account`, `expand`, `expires_at`, `max_redemptions`, `metadata`, `restrictions`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/promotion_codes", params.into())
            .await
    }

    /// Retrieves the promotion code with the given ID.
    ///
    /// `GET /v1/promotion_codes/{promotion_code}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(
        &self,
        promotion_code: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/promotion_codes/{}", segment(promotion_code)),
                params.into(),
            )
            .await
    }

    /// Updates the specified promotion code by setting the values of the parameters passed.
    ///
    /// `POST /v1/promotion_codes/{promotion_code}`
    ///
    /// Parameters: `active`, `expand`, `metadata`, `restrictions`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, promotion_code: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/promotion_codes/{}", segment(promotion_code)),
                params.into(),
            )
            .await
    }
}
