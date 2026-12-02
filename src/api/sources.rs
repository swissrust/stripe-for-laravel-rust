// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/sources`.
pub struct Sources<'a>(pub(crate) &'a Stripe);

impl Sources<'_> {
    /// Creates a new source object.
    ///
    /// `POST /v1/sources`
    ///
    /// Parameters: `amount`, `currency`, `customer`, `expand`, `flow`, `mandate`, `metadata`, `original_source`, `owner`, `receiver`, `redirect`, `source_order`, `statement_descriptor`, `token`, and 2 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/sources", params.into())
            .await
    }

    /// Retrieves an existing source object.
    ///
    /// `GET /v1/sources/{source}`
    ///
    /// Parameters: `client_secret`, `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, source: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/sources/{}", segment(source)),
                params.into(),
            )
            .await
    }

    /// Updates the specified source by setting the values of the parameters passed.
    ///
    /// `POST /v1/sources/{source}`
    ///
    /// Parameters: `amount`, `expand`, `mandate`, `metadata`, `owner`, `source_order`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, source: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/sources/{}", segment(source)),
                params.into(),
            )
            .await
    }

    /// List source transactions for a given source.
    ///
    /// `GET /v1/sources/{source}/source_transactions`
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn source_transactions(
        &self,
        source: &str,
        params: impl Into<Params>,
    ) -> Result<List> {
        self.0
            .list(
                &format!("/v1/sources/{}/source_transactions", segment(source)),
                params,
            )
            .await
    }

    /// Verify a given source.
    ///
    /// `POST /v1/sources/{source}/verify`
    ///
    /// Required: `values`.
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn verify(&self, source: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/sources/{}/verify", segment(source)),
                params.into(),
            )
            .await
    }
}
