// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/test_helpers/issuing/cards`.
pub struct TestHelpersIssuingCards<'a>(pub(crate) &'a Stripe);

impl TestHelpersIssuingCards<'_> {
    /// Updates the shipping status of the specified Issuing Card object to delivered.
    ///
    /// `POST /v1/test_helpers/issuing/cards/{card}/shipping/deliver`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn deliver_card(&self, card: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/test_helpers/issuing/cards/{}/shipping/deliver",
                    segment(card)
                ),
                params.into(),
            )
            .await
    }

    /// Updates the shipping status of the specified Issuing Card object to failure.
    ///
    /// `POST /v1/test_helpers/issuing/cards/{card}/shipping/fail`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn fail_card(&self, card: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/test_helpers/issuing/cards/{}/shipping/fail",
                    segment(card)
                ),
                params.into(),
            )
            .await
    }

    /// Updates the shipping status of the specified Issuing Card object to returned.
    ///
    /// `POST /v1/test_helpers/issuing/cards/{card}/shipping/return`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn return_card(&self, card: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/test_helpers/issuing/cards/{}/shipping/return",
                    segment(card)
                ),
                params.into(),
            )
            .await
    }

    /// Updates the shipping status of the specified Issuing Card object to shipped.
    ///
    /// `POST /v1/test_helpers/issuing/cards/{card}/shipping/ship`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn ship_card(&self, card: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/test_helpers/issuing/cards/{}/shipping/ship",
                    segment(card)
                ),
                params.into(),
            )
            .await
    }

    /// Updates the shipping status of the specified Issuing Card object to submitted.
    ///
    /// `POST /v1/test_helpers/issuing/cards/{card}/shipping/submit`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn submit_card(&self, card: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/test_helpers/issuing/cards/{}/shipping/submit",
                    segment(card)
                ),
                params.into(),
            )
            .await
    }
}
