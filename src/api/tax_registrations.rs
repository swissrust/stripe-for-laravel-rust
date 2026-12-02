// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/tax/registrations`.
pub struct TaxRegistrations<'a>(pub(crate) &'a Stripe);

impl TaxRegistrations<'_> {
    /// Returns a list of Tax Registration objects.
    ///
    /// `GET /v1/tax/registrations`
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`, `status`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/tax/registrations", params).await
    }

    /// Creates a new Tax Registration object.
    ///
    /// `POST /v1/tax/registrations`
    ///
    /// Required: `active_from`, `country`, `country_options`.
    ///
    /// Parameters: `expand`, `expires_at`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/tax/registrations", params.into())
            .await
    }

    /// Returns a Tax Registration object.
    ///
    /// `GET /v1/tax/registrations/{id}`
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
                &format!("/v1/tax/registrations/{}", segment(id)),
                params.into(),
            )
            .await
    }

    /// Updates an existing Tax Registration object.
    ///
    /// `POST /v1/tax/registrations/{id}`
    ///
    /// Parameters: `active_from`, `expand`, `expires_at`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, id: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/tax/registrations/{}", segment(id)),
                params.into(),
            )
            .await
    }
}
