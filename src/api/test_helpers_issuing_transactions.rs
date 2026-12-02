// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/test_helpers/issuing/transactions`.
pub struct TestHelpersIssuingTransactions<'a>(pub(crate) &'a Stripe);

impl TestHelpersIssuingTransactions<'_> {
    /// Allows the user to capture an arbitrary amount, also known as a forced capture.
    ///
    /// `POST /v1/test_helpers/issuing/transactions/create_force_capture`
    ///
    /// Required: `amount`, `card`.
    ///
    /// Parameters: `currency`, `expand`, `merchant_data`, `purchase_details`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create_force_capture(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                "/v1/test_helpers/issuing/transactions/create_force_capture",
                params.into(),
            )
            .await
    }

    /// Allows the user to refund an arbitrary amount, also known as a unlinked refund.
    ///
    /// `POST /v1/test_helpers/issuing/transactions/create_unlinked_refund`
    ///
    /// Required: `amount`, `card`.
    ///
    /// Parameters: `currency`, `expand`, `merchant_data`, `purchase_details`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create_unlinked_refund(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                "/v1/test_helpers/issuing/transactions/create_unlinked_refund",
                params.into(),
            )
            .await
    }

    /// Refund a test-mode Transaction.
    ///
    /// `POST /v1/test_helpers/issuing/transactions/{transaction}/refund`
    ///
    /// Parameters: `expand`, `refund_amount`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn refund(&self, transaction: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/test_helpers/issuing/transactions/{}/refund",
                    segment(transaction)
                ),
                params.into(),
            )
            .await
    }
}
