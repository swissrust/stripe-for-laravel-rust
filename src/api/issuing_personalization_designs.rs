// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/issuing/personalization_designs`.
pub struct IssuingPersonalizationDesigns<'a>(pub(crate) &'a Stripe);

impl IssuingPersonalizationDesigns<'_> {
    /// Returns a list of personalization design objects.
    ///
    /// `GET /v1/issuing/personalization_designs`
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `lookup_keys`, `preferences`, `starting_after`, `status`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0
            .list("/v1/issuing/personalization_designs", params)
            .await
    }

    /// Creates a personalization design object.
    ///
    /// `POST /v1/issuing/personalization_designs`
    ///
    /// Required: `physical_bundle`.
    ///
    /// Parameters: `card_logo`, `carrier_text`, `expand`, `lookup_key`, `metadata`, `name`, `preferences`, `transfer_lookup_key`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                "/v1/issuing/personalization_designs",
                params.into(),
            )
            .await
    }

    /// Retrieves a personalization design object.
    ///
    /// `GET /v1/issuing/personalization_designs/{personalization_design}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(
        &self,
        personalization_design: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!(
                    "/v1/issuing/personalization_designs/{}",
                    segment(personalization_design)
                ),
                params.into(),
            )
            .await
    }

    /// Updates a card personalization object.
    ///
    /// `POST /v1/issuing/personalization_designs/{personalization_design}`
    ///
    /// Parameters: `card_logo`, `carrier_text`, `expand`, `lookup_key`, `metadata`, `name`, `physical_bundle`, `preferences`, `transfer_lookup_key`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(
        &self,
        personalization_design: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/issuing/personalization_designs/{}",
                    segment(personalization_design)
                ),
                params.into(),
            )
            .await
    }
}
