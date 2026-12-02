// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/test_helpers/terminal/readers`.
pub struct TestHelpersTerminalReaders<'a>(pub(crate) &'a Stripe);

impl TestHelpersTerminalReaders<'_> {
    /// Presents a payment method on a simulated reader.
    ///
    /// `POST /v1/test_helpers/terminal/readers/{reader}/present_payment_method`
    ///
    /// Parameters: `amount_tip`, `card`, `card_present`, `expand`, `interac_present`, `type`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn present_payment_method(
        &self,
        reader: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/test_helpers/terminal/readers/{}/present_payment_method",
                    segment(reader)
                ),
                params.into(),
            )
            .await
    }

    /// Use this endpoint to trigger a successful input collection on a simulated reader.
    ///
    /// `POST /v1/test_helpers/terminal/readers/{reader}/succeed_input_collection`
    ///
    /// Parameters: `expand`, `skip_non_required_inputs`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn succeed_input_collection(
        &self,
        reader: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/test_helpers/terminal/readers/{}/succeed_input_collection",
                    segment(reader)
                ),
                params.into(),
            )
            .await
    }

    /// Use this endpoint to complete an input collection with a timeout error on a simulated reader.
    ///
    /// `POST /v1/test_helpers/terminal/readers/{reader}/timeout_input_collection`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn timeout_input_collection(
        &self,
        reader: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/test_helpers/terminal/readers/{}/timeout_input_collection",
                    segment(reader)
                ),
                params.into(),
            )
            .await
    }
}
