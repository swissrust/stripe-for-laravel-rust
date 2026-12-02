// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::error::Result;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/radar/payment_evaluations`.
pub struct RadarPaymentEvaluations<'a>(pub(crate) &'a Stripe);

impl RadarPaymentEvaluations<'_> {
    /// Request a Radar API fraud risk score from Stripe for a payment before sending it for external processor authorization.
    ///
    /// `POST /v1/radar/payment_evaluations`
    ///
    /// Required: `customer_details`, `payment_details`.
    ///
    /// Parameters: `client_device_metadata_details`, `expand`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/radar/payment_evaluations", params.into())
            .await
    }
}
