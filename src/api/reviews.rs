// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/reviews`.
pub struct Reviews<'a>(pub(crate) &'a Stripe);

impl Reviews<'_> {
    /// Returns a list of Review objects that have open set to true.
    ///
    /// `GET /v1/reviews`
    ///
    /// Parameters: `created`, `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/reviews", params).await
    }

    /// Retrieves a Review object.
    ///
    /// `GET /v1/reviews/{review}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, review: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/reviews/{}", segment(review)),
                params.into(),
            )
            .await
    }

    /// Approves a Review object, closing it and removing it from the list of reviews.
    ///
    /// `POST /v1/reviews/{review}/approve`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn approve(&self, review: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/reviews/{}/approve", segment(review)),
                params.into(),
            )
            .await
    }
}
