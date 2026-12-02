// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/entitlements/features`.
pub struct EntitlementsFeatures<'a>(pub(crate) &'a Stripe);

impl EntitlementsFeatures<'_> {
    /// Retrieve a list of features
    ///
    /// `GET /v1/entitlements/features`
    ///
    /// Parameters: `archived`, `ending_before`, `expand`, `limit`, `lookup_key`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/entitlements/features", params).await
    }

    /// Creates a feature
    ///
    /// `POST /v1/entitlements/features`
    ///
    /// Required: `lookup_key`, `name`.
    ///
    /// Parameters: `expand`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/entitlements/features", params.into())
            .await
    }

    /// Retrieves a feature
    ///
    /// `GET /v1/entitlements/features/{id}`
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
                &format!("/v1/entitlements/features/{}", segment(id)),
                params.into(),
            )
            .await
    }

    /// Update a feature’s metadata or permanently deactivate it.
    ///
    /// `POST /v1/entitlements/features/{id}`
    ///
    /// Parameters: `active`, `expand`, `metadata`, `name`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, id: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/entitlements/features/{}", segment(id)),
                params.into(),
            )
            .await
    }
}
