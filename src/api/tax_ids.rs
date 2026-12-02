// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/tax_ids`.
pub struct TaxIds<'a>(pub(crate) &'a Stripe);

impl TaxIds<'_> {
    /// Returns a list of tax IDs.
    ///
    /// `GET /v1/tax_ids`
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `owner`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/tax_ids", params).await
    }

    /// Creates a new account or customer tax_id object.
    ///
    /// `POST /v1/tax_ids`
    ///
    /// Required: `type`, `value`.
    ///
    /// Parameters: `expand`, `owner`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/tax_ids", params.into())
            .await
    }

    /// Deletes an existing account or customer tax_id object.
    ///
    /// `DELETE /v1/tax_ids/{id}`
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn delete(&self, id: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::DELETE,
                &format!("/v1/tax_ids/{}", segment(id)),
                params.into(),
            )
            .await
    }

    /// Retrieves an account or customer tax_id object.
    ///
    /// `GET /v1/tax_ids/{id}`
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
                &format!("/v1/tax_ids/{}", segment(id)),
                params.into(),
            )
            .await
    }
}
