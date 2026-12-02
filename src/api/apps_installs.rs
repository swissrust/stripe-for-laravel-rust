// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/apps/installs`.
pub struct AppsInstalls<'a>(pub(crate) &'a Stripe);

impl AppsInstalls<'_> {
    /// Returns a list of app installs.
    ///
    /// `GET /v1/apps/installs`
    ///
    /// Parameters: `account`, `app`, `approval_required`, `channel`, `created`, `created_by`, `ending_before`, `expand`, `limit`, `starting_after`, `status`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/apps/installs", params).await
    }

    /// Creates an app install.
    ///
    /// `POST /v1/apps/installs`
    ///
    /// Required: `app`.
    ///
    /// Parameters: `channel`, `code_challenge`, `code_challenge_method`, `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/apps/installs", params.into())
            .await
    }

    /// Retrieves an app install.
    ///
    /// `GET /v1/apps/installs/{id}`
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
                &format!("/v1/apps/installs/{}", segment(id)),
                params.into(),
            )
            .await
    }

    /// Reauthorizes an app install.
    ///
    /// `POST /v1/apps/installs/{id}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, id: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/apps/installs/{}", segment(id)),
                params.into(),
            )
            .await
    }

    /// Uninstalls an app from the account that installed it.
    ///
    /// `POST /v1/apps/installs/{id}/uninstall`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn uninstall(&self, id: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/apps/installs/{}/uninstall", segment(id)),
                params.into(),
            )
            .await
    }
}
