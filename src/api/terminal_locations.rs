// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/terminal/locations`.
pub struct TerminalLocations<'a>(pub(crate) &'a Stripe);

impl TerminalLocations<'_> {
    /// Returns a list of Location objects.
    ///
    /// `GET /v1/terminal/locations`
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/terminal/locations", params).await
    }

    /// Creates a new Location object.
    ///
    /// `POST /v1/terminal/locations`
    ///
    /// Parameters: `address`, `address_kana`, `address_kanji`, `configuration_overrides`, `display_name`, `display_name_kana`, `display_name_kanji`, `expand`, `metadata`, `phone`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/terminal/locations", params.into())
            .await
    }

    /// Deletes a Location object.
    ///
    /// `DELETE /v1/terminal/locations/{location}`
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn delete(&self, location: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::DELETE,
                &format!("/v1/terminal/locations/{}", segment(location)),
                params.into(),
            )
            .await
    }

    /// Retrieves a Location object.
    ///
    /// `GET /v1/terminal/locations/{location}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, location: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/terminal/locations/{}", segment(location)),
                params.into(),
            )
            .await
    }

    /// Updates a Location object by setting the values of the parameters passed.
    ///
    /// `POST /v1/terminal/locations/{location}`
    ///
    /// Parameters: `address`, `address_kana`, `address_kanji`, `configuration_overrides`, `display_name`, `display_name_kana`, `display_name_kanji`, `expand`, `metadata`, `phone`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, location: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/terminal/locations/{}", segment(location)),
                params.into(),
            )
            .await
    }
}
