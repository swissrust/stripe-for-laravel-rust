// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::error::Result;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/billing/meter_events`.
pub struct BillingMeterEvents<'a>(pub(crate) &'a Stripe);

impl BillingMeterEvents<'_> {
    /// Creates a billing meter event.
    ///
    /// `POST /v1/billing/meter_events`
    ///
    /// Required: `event_name`, `payload`.
    ///
    /// Parameters: `expand`, `identifier`, `timestamp`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/billing/meter_events", params.into())
            .await
    }
}
