// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/file_links`.
pub struct FileLinks<'a>(pub(crate) &'a Stripe);

impl FileLinks<'_> {
    /// Returns a list of file links.
    ///
    /// `GET /v1/file_links`
    ///
    /// Parameters: `created`, `ending_before`, `expand`, `expired`, `file`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/file_links", params).await
    }

    /// Creates a new file link object.
    ///
    /// `POST /v1/file_links`
    ///
    /// Required: `file`.
    ///
    /// Parameters: `expand`, `expires_at`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/file_links", params.into())
            .await
    }

    /// Retrieves the file link with the given ID.
    ///
    /// `GET /v1/file_links/{link}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, link: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/file_links/{}", segment(link)),
                params.into(),
            )
            .await
    }

    /// Updates an existing file link object.
    ///
    /// `POST /v1/file_links/{link}`
    ///
    /// Parameters: `expand`, `expires_at`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, link: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/file_links/{}", segment(link)),
                params.into(),
            )
            .await
    }
}
