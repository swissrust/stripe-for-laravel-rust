// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/issuing/cardholders`.
pub struct IssuingCardholders<'a>(pub(crate) &'a Stripe);

impl IssuingCardholders<'_> {
    /// Returns a list of Issuing Cardholder objects.
    ///
    /// `GET /v1/issuing/cardholders`
    ///
    /// Parameters: `created`, `email`, `ending_before`, `expand`, `limit`, `phone_number`, `starting_after`, `status`, `type`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/issuing/cardholders", params).await
    }

    /// Creates a new Issuing Cardholder object that can be issued cards.
    ///
    /// `POST /v1/issuing/cardholders`
    ///
    /// Required: `billing`, `name`.
    ///
    /// Parameters: `company`, `email`, `expand`, `individual`, `metadata`, `phone_number`, `preferred_locales`, `spending_controls`, `status`, `type`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/issuing/cardholders", params.into())
            .await
    }

    /// Retrieves an Issuing Cardholder object.
    ///
    /// `GET /v1/issuing/cardholders/{cardholder}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, cardholder: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/issuing/cardholders/{}", segment(cardholder)),
                params.into(),
            )
            .await
    }

    /// Updates the specified Issuing Cardholder object by setting the values of the parameters passed.
    ///
    /// `POST /v1/issuing/cardholders/{cardholder}`
    ///
    /// Parameters: `billing`, `company`, `email`, `expand`, `individual`, `metadata`, `phone_number`, `preferred_locales`, `spending_controls`, `status`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, cardholder: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/issuing/cardholders/{}", segment(cardholder)),
                params.into(),
            )
            .await
    }
}
