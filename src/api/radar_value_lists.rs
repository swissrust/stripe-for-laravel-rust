// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/radar/value_lists`.
pub struct RadarValueLists<'a>(pub(crate) &'a Stripe);

impl RadarValueLists<'_> {
    /// Returns a list of ValueList objects.
    ///
    /// `GET /v1/radar/value_lists`
    ///
    /// Parameters: `alias`, `contains`, `created`, `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/radar/value_lists", params).await
    }

    /// Creates a new ValueList object, which can then be referenced in rules.
    ///
    /// `POST /v1/radar/value_lists`
    ///
    /// Required: `alias`, `name`.
    ///
    /// Parameters: `expand`, `item_type`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/radar/value_lists", params.into())
            .await
    }

    /// Deletes a ValueList object, also deleting any items contained within the value list.
    ///
    /// `DELETE /v1/radar/value_lists/{value_list}`
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn delete(&self, value_list: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::DELETE,
                &format!("/v1/radar/value_lists/{}", segment(value_list)),
                params.into(),
            )
            .await
    }

    /// Retrieves a ValueList object.
    ///
    /// `GET /v1/radar/value_lists/{value_list}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, value_list: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/radar/value_lists/{}", segment(value_list)),
                params.into(),
            )
            .await
    }

    /// Updates a ValueList object by setting the values of the parameters passed.
    ///
    /// `POST /v1/radar/value_lists/{value_list}`
    ///
    /// Parameters: `alias`, `expand`, `metadata`, `name`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, value_list: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/radar/value_lists/{}", segment(value_list)),
                params.into(),
            )
            .await
    }
}
