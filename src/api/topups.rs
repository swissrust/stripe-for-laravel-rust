// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/topups`.
pub struct Topups<'a>(pub(crate) &'a Stripe);

impl Topups<'_> {
    /// Returns a list of top-ups.
    ///
    /// `GET /v1/topups`
    ///
    /// Parameters: `amount`, `created`, `ending_before`, `expand`, `limit`, `starting_after`, `status`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/topups", params).await
    }

    /// Top up the balance of an account
    ///
    /// `POST /v1/topups`
    ///
    /// Required: `amount`, `currency`.
    ///
    /// Parameters: `description`, `expand`, `metadata`, `payment_method`, `payment_method_options`, `source`, `statement_descriptor`, `transfer_group`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/topups", params.into())
            .await
    }

    /// Retrieves the details of a top-up that has previously been created.
    ///
    /// `GET /v1/topups/{topup}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, topup: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/topups/{}", segment(topup)),
                params.into(),
            )
            .await
    }

    /// Updates the metadata of a top-up.
    ///
    /// `POST /v1/topups/{topup}`
    ///
    /// Parameters: `description`, `expand`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, topup: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/topups/{}", segment(topup)),
                params.into(),
            )
            .await
    }

    /// Cancels a top-up.
    ///
    /// `POST /v1/topups/{topup}/cancel`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn cancel(&self, topup: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/topups/{}/cancel", segment(topup)),
                params.into(),
            )
            .await
    }
}
