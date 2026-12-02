// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/issuing/authorizations`.
pub struct IssuingAuthorizations<'a>(pub(crate) &'a Stripe);

impl IssuingAuthorizations<'_> {
    /// Returns a list of Issuing Authorization objects.
    ///
    /// `GET /v1/issuing/authorizations`
    ///
    /// Parameters: `card`, `cardholder`, `created`, `ending_before`, `expand`, `limit`, `starting_after`, `status`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/issuing/authorizations", params).await
    }

    /// Retrieves an Issuing Authorization object.
    ///
    /// `GET /v1/issuing/authorizations/{authorization}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, authorization: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/issuing/authorizations/{}", segment(authorization)),
                params.into(),
            )
            .await
    }

    /// Updates the specified Issuing Authorization object by setting the values of the parameters passed.
    ///
    /// `POST /v1/issuing/authorizations/{authorization}`
    ///
    /// Parameters: `expand`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, authorization: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/issuing/authorizations/{}", segment(authorization)),
                params.into(),
            )
            .await
    }

    /// \[Deprecated\] Approves a pending Issuing Authorization object.
    ///
    /// `POST /v1/issuing/authorizations/{authorization}/approve`
    ///
    /// Parameters: `amount`, `expand`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn approve(&self, authorization: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/issuing/authorizations/{}/approve",
                    segment(authorization)
                ),
                params.into(),
            )
            .await
    }

    /// \[Deprecated\] Declines a pending Issuing Authorization object.
    ///
    /// `POST /v1/issuing/authorizations/{authorization}/decline`
    ///
    /// Parameters: `expand`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn decline(&self, authorization: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/issuing/authorizations/{}/decline",
                    segment(authorization)
                ),
                params.into(),
            )
            .await
    }
}
