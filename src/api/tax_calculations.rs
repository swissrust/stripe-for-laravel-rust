// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/tax/calculations`.
pub struct TaxCalculations<'a>(pub(crate) &'a Stripe);

impl TaxCalculations<'_> {
    /// Calculates tax based on the input and returns a Tax Calculation object.
    ///
    /// `POST /v1/tax/calculations`
    ///
    /// Required: `currency`, `line_items`.
    ///
    /// Parameters: `customer`, `customer_details`, `expand`, `ship_from_details`, `shipping_cost`, `tax_date`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/tax/calculations", params.into())
            .await
    }

    /// Retrieves a Tax Calculation object, if the calculation hasn’t expired.
    ///
    /// `GET /v1/tax/calculations/{calculation}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, calculation: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/tax/calculations/{}", segment(calculation)),
                params.into(),
            )
            .await
    }

    /// Retrieves the line items of a tax calculation as a collection, if the calculation hasn’t expired.
    ///
    /// `GET /v1/tax/calculations/{calculation}/line_items`
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list_line_items(
        &self,
        calculation: &str,
        params: impl Into<Params>,
    ) -> Result<List> {
        self.0
            .list(
                &format!("/v1/tax/calculations/{}/line_items", segment(calculation)),
                params,
            )
            .await
    }
}
