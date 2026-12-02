// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::error::Result;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/billing/meter_event_adjustments`.
pub struct BillingMeterEventAdjustments<'a>(pub(crate) &'a Stripe);

impl BillingMeterEventAdjustments<'_> {
    /// Creates a billing meter event adjustment.
    ///
    /// `POST /v1/billing/meter_event_adjustments`
    ///
    /// Required: `event_name`, `type`.
    ///
    /// Parameters: `cancel`, `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                "/v1/billing/meter_event_adjustments",
                params.into(),
            )
            .await
    }
}
