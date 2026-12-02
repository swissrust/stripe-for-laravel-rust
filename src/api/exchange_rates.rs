// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/exchange_rates`.
pub struct ExchangeRates<'a>(pub(crate) &'a Stripe);

impl ExchangeRates<'_> {
    /// \[Deprecated\] The ExchangeRate APIs are deprecated.
    ///
    /// `GET /v1/exchange_rates`
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/exchange_rates", params).await
    }

    /// \[Deprecated\] The ExchangeRate APIs are deprecated.
    ///
    /// `GET /v1/exchange_rates/{rate_id}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, rate_id: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/exchange_rates/{}", segment(rate_id)),
                params.into(),
            )
            .await
    }
}
