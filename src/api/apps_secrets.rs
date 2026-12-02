// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/apps/secrets`.
pub struct AppsSecrets<'a>(pub(crate) &'a Stripe);

impl AppsSecrets<'_> {
    /// List all secrets stored on the given scope.
    ///
    /// `GET /v1/apps/secrets`
    ///
    /// Required: `scope`.
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/apps/secrets", params).await
    }

    /// Create or replace a secret in the secret store.
    ///
    /// `POST /v1/apps/secrets`
    ///
    /// Required: `name`, `payload`, `scope`.
    ///
    /// Parameters: `expand`, `expires_at`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/apps/secrets", params.into())
            .await
    }

    /// Deletes a secret from the secret store by name and scope.
    ///
    /// `POST /v1/apps/secrets/delete`
    ///
    /// Required: `name`, `scope`.
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn delete_where(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/apps/secrets/delete", params.into())
            .await
    }

    /// Finds a secret in the secret store by name and scope.
    ///
    /// `GET /v1/apps/secrets/find`
    ///
    /// Required: `name`, `scope`.
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn find(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::GET, "/v1/apps/secrets/find", params.into())
            .await
    }
}
