// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/radar/value_list_items`.
pub struct RadarValueListItems<'a>(pub(crate) &'a Stripe);

impl RadarValueListItems<'_> {
    /// Returns a list of ValueListItem objects.
    ///
    /// `GET /v1/radar/value_list_items`
    ///
    /// Required: `value_list`.
    ///
    /// Parameters: `created`, `ending_before`, `expand`, `limit`, `starting_after`, `value`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/radar/value_list_items", params).await
    }

    /// Creates a new ValueListItem object, which is added to the specified parent value list.
    ///
    /// `POST /v1/radar/value_list_items`
    ///
    /// Required: `value`, `value_list`.
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/radar/value_list_items", params.into())
            .await
    }

    /// Deletes a ValueListItem object, removing it from its parent value list.
    ///
    /// `DELETE /v1/radar/value_list_items/{item}`
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn delete(&self, item: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::DELETE,
                &format!("/v1/radar/value_list_items/{}", segment(item)),
                params.into(),
            )
            .await
    }

    /// Retrieves a ValueListItem object.
    ///
    /// `GET /v1/radar/value_list_items/{item}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, item: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/radar/value_list_items/{}", segment(item)),
                params.into(),
            )
            .await
    }
}
