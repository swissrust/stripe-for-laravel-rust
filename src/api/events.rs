// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/events`.
pub struct Events<'a>(pub(crate) &'a Stripe);

impl Events<'_> {
    /// List events, going back up to 30 days.
    ///
    /// `GET /v1/events`
    ///
    /// Parameters: `created`, `delivery_success`, `ending_before`, `expand`, `limit`, `starting_after`, `type`, `types`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/events", params).await
    }

    /// Retrieves the details of an event if it was created in the last 30 days.
    ///
    /// `GET /v1/events/{id}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, id: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/events/{}", segment(id)),
                params.into(),
            )
            .await
    }
}
