// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::Upload;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/files`.
pub struct Files<'a>(pub(crate) &'a Stripe);

impl Files<'_> {
    /// Returns a list of the files that your account has access to.
    ///
    /// `GET /v1/files`
    ///
    /// Parameters: `created`, `ending_before`, `expand`, `limit`, `purpose`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/files", params).await
    }

    /// To upload a file to Stripe, you need to send a request of type multipart/form-data.
    ///
    /// `POST /v1/files`
    ///
    /// Required: `purpose`.
    ///
    /// Parameters: `expand`, `file_link_data`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, file: &Upload, params: impl Into<Params>) -> Result<Object> {
        self.0.upload("/v1/files", file, params.into()).await
    }

    /// Retrieves the details of an existing file object.
    ///
    /// `GET /v1/files/{file}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, file: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/files/{}", segment(file)),
                params.into(),
            )
            .await
    }
}
