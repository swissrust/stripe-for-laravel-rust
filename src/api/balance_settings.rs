// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::error::Result;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/balance_settings`.
pub struct BalanceSettings<'a>(pub(crate) &'a Stripe);

impl BalanceSettings<'_> {
    /// Retrieves balance settings for a given connected account.
    ///
    /// `GET /v1/balance_settings`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::GET, "/v1/balance_settings", params.into())
            .await
    }

    /// Updates balance settings for a given connected account.
    ///
    /// `POST /v1/balance_settings`
    ///
    /// Parameters: `expand`, `payments`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/balance_settings", params.into())
            .await
    }
}
