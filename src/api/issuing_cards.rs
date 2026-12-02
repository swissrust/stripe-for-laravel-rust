// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/issuing/cards`.
pub struct IssuingCards<'a>(pub(crate) &'a Stripe);

impl IssuingCards<'_> {
    /// Returns a list of Issuing Card objects.
    ///
    /// `GET /v1/issuing/cards`
    ///
    /// Parameters: `cardholder`, `created`, `ending_before`, `exp_month`, `exp_year`, `expand`, `last4`, `limit`, `personalization_design`, `starting_after`, `status`, `type`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/issuing/cards", params).await
    }

    /// Creates an Issuing Card object.
    ///
    /// `POST /v1/issuing/cards`
    ///
    /// Required: `currency`, `type`.
    ///
    /// Parameters: `cardholder`, `exp_month`, `exp_year`, `expand`, `financial_account`, `lifecycle_controls`, `metadata`, `personalization_design`, `pin`, `replacement_for`, `replacement_reason`, `second_line`, `shipping`, `spending_controls`, and 1 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/issuing/cards", params.into())
            .await
    }

    /// Retrieves an Issuing Card object.
    ///
    /// `GET /v1/issuing/cards/{card}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, card: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/issuing/cards/{}", segment(card)),
                params.into(),
            )
            .await
    }

    /// Updates the specified Issuing Card object by setting the values of the parameters passed.
    ///
    /// `POST /v1/issuing/cards/{card}`
    ///
    /// Parameters: `cancellation_reason`, `expand`, `financial_account`, `metadata`, `personalization_design`, `pin`, `shipping`, `spending_controls`, `status`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, card: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/issuing/cards/{}", segment(card)),
                params.into(),
            )
            .await
    }
}
