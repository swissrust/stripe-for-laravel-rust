// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/issuing/disputes`.
pub struct IssuingDisputes<'a>(pub(crate) &'a Stripe);

impl IssuingDisputes<'_> {
    /// Returns a list of Issuing Dispute objects.
    ///
    /// `GET /v1/issuing/disputes`
    ///
    /// Parameters: `created`, `ending_before`, `expand`, `limit`, `starting_after`, `status`, `transaction`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/issuing/disputes", params).await
    }

    /// Creates an Issuing Dispute object.
    ///
    /// `POST /v1/issuing/disputes`
    ///
    /// Parameters: `amount`, `evidence`, `expand`, `metadata`, `transaction`, `treasury`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/issuing/disputes", params.into())
            .await
    }

    /// Retrieves an Issuing Dispute object.
    ///
    /// `GET /v1/issuing/disputes/{dispute}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, dispute: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/issuing/disputes/{}", segment(dispute)),
                params.into(),
            )
            .await
    }

    /// Updates the specified Issuing Dispute object by setting the values of the parameters passed.
    ///
    /// `POST /v1/issuing/disputes/{dispute}`
    ///
    /// Parameters: `amount`, `evidence`, `expand`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, dispute: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/issuing/disputes/{}", segment(dispute)),
                params.into(),
            )
            .await
    }

    /// Submits an Issuing Dispute to the card network.
    ///
    /// `POST /v1/issuing/disputes/{dispute}/submit`
    ///
    /// Parameters: `expand`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn submit(&self, dispute: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/issuing/disputes/{}/submit", segment(dispute)),
                params.into(),
            )
            .await
    }
}
