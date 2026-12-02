// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/product_catalog/trial_offers`.
pub struct ProductCatalogTrialOffers<'a>(pub(crate) &'a Stripe);

impl ProductCatalogTrialOffers<'_> {
    /// Returns a list of trial offers.
    ///
    /// `GET /v1/product_catalog/trial_offers`
    ///
    /// Parameters: `active`, `created`, `ending_before`, `expand`, `limit`, `prices`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0
            .list("/v1/product_catalog/trial_offers", params)
            .await
    }

    /// Creates a trial offer.
    ///
    /// `POST /v1/product_catalog/trial_offers`
    ///
    /// Required: `duration`, `end_behavior`, `price`.
    ///
    /// Parameters: `active`, `expand`, `nickname`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                "/v1/product_catalog/trial_offers",
                params.into(),
            )
            .await
    }

    /// Retrieves the trial offer with the given ID.
    ///
    /// `GET /v1/product_catalog/trial_offers/{id}`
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
                &format!("/v1/product_catalog/trial_offers/{}", segment(id)),
                params.into(),
            )
            .await
    }

    /// Updates the specified trial offer by setting the values of the parameters passed.
    ///
    /// `POST /v1/product_catalog/trial_offers/{id}`
    ///
    /// Parameters: `active`, `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, id: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/product_catalog/trial_offers/{}", segment(id)),
                params.into(),
            )
            .await
    }
}
