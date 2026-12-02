// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/test_helpers/test_clocks`.
pub struct TestHelpersTestClocks<'a>(pub(crate) &'a Stripe);

impl TestHelpersTestClocks<'_> {
    /// Returns a list of your test clocks.
    ///
    /// `GET /v1/test_helpers/test_clocks`
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/test_helpers/test_clocks", params).await
    }

    /// Creates a new test clock that can be attached to new customers and quotes.
    ///
    /// `POST /v1/test_helpers/test_clocks`
    ///
    /// Required: `frozen_time`.
    ///
    /// Parameters: `customer`, `expand`, `name`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/test_helpers/test_clocks", params.into())
            .await
    }

    /// Deletes a test clock.
    ///
    /// `DELETE /v1/test_helpers/test_clocks/{test_clock}`
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn delete(&self, test_clock: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::DELETE,
                &format!("/v1/test_helpers/test_clocks/{}", segment(test_clock)),
                params.into(),
            )
            .await
    }

    /// Retrieves a test clock.
    ///
    /// `GET /v1/test_helpers/test_clocks/{test_clock}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, test_clock: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/test_helpers/test_clocks/{}", segment(test_clock)),
                params.into(),
            )
            .await
    }

    /// Starts advancing a test clock to a specified time in the future.
    ///
    /// `POST /v1/test_helpers/test_clocks/{test_clock}/advance`
    ///
    /// Required: `frozen_time`.
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn advance(&self, test_clock: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/test_helpers/test_clocks/{}/advance",
                    segment(test_clock)
                ),
                params.into(),
            )
            .await
    }
}
