// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/tax_rates`.
pub struct TaxRates<'a>(pub(crate) &'a Stripe);

impl TaxRates<'_> {
    /// Returns a list of your tax rates.
    ///
    /// `GET /v1/tax_rates`
    ///
    /// Parameters: `active`, `created`, `ending_before`, `expand`, `inclusive`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/tax_rates", params).await
    }

    /// Creates a new tax rate.
    ///
    /// `POST /v1/tax_rates`
    ///
    /// Required: `display_name`, `inclusive`, `percentage`.
    ///
    /// Parameters: `active`, `country`, `description`, `expand`, `jurisdiction`, `metadata`, `state`, `tax_type`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/tax_rates", params.into())
            .await
    }

    /// Retrieves a tax rate with the given ID
    ///
    /// `GET /v1/tax_rates/{tax_rate}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, tax_rate: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/tax_rates/{}", segment(tax_rate)),
                params.into(),
            )
            .await
    }

    /// Updates an existing tax rate.
    ///
    /// `POST /v1/tax_rates/{tax_rate}`
    ///
    /// Parameters: `active`, `country`, `description`, `display_name`, `expand`, `jurisdiction`, `metadata`, `state`, `tax_type`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, tax_rate: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/tax_rates/{}", segment(tax_rate)),
                params.into(),
            )
            .await
    }
}
