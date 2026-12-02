// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/radar/early_fraud_warnings`.
pub struct RadarEarlyFraudWarnings<'a>(pub(crate) &'a Stripe);

impl RadarEarlyFraudWarnings<'_> {
    /// Returns a list of early fraud warnings.
    ///
    /// `GET /v1/radar/early_fraud_warnings`
    ///
    /// Parameters: `charge`, `created`, `ending_before`, `expand`, `limit`, `payment_intent`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/radar/early_fraud_warnings", params).await
    }

    /// Retrieves the details of an early fraud warning that has previously been created.
    ///
    /// `GET /v1/radar/early_fraud_warnings/{early_fraud_warning}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(
        &self,
        early_fraud_warning: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!(
                    "/v1/radar/early_fraud_warnings/{}",
                    segment(early_fraud_warning)
                ),
                params.into(),
            )
            .await
    }
}
