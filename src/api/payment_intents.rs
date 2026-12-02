// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/payment_intents`.
pub struct PaymentIntents<'a>(pub(crate) &'a Stripe);

impl PaymentIntents<'_> {
    /// Returns a list of PaymentIntents.
    ///
    /// `GET /v1/payment_intents`
    ///
    /// Parameters: `created`, `customer`, `customer_account`, `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/payment_intents", params).await
    }

    /// Creates a PaymentIntent object.
    ///
    /// `POST /v1/payment_intents`
    ///
    /// Required: `amount`, `currency`.
    ///
    /// Parameters: `allowed_payment_method_types`, `amount_details`, `application_fee_amount`, `automatic_payment_methods`, `capture_method`, `confirm`, `confirmation_method`, `confirmation_token`, `customer`, `customer_account`, `description`, `error_on_requires_action`, `excluded_payment_method_types`, `expand`, and 21 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/payment_intents", params.into())
            .await
    }

    /// Search for PaymentIntents you’ve previously created using Stripe’s Search Query Language.
    ///
    /// `GET /v1/payment_intents/search`
    ///
    /// Required: `query`.
    ///
    /// Parameters: `expand`, `limit`, `page`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn search(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/payment_intents/search", params).await
    }

    /// Retrieves the details of a PaymentIntent that has previously been created.
    ///
    /// `GET /v1/payment_intents/{intent}`
    ///
    /// Parameters: `client_secret`, `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, intent: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/payment_intents/{}", segment(intent)),
                params.into(),
            )
            .await
    }

    /// Updates properties on a PaymentIntent object without confirming.
    ///
    /// `POST /v1/payment_intents/{intent}`
    ///
    /// Parameters: `allowed_payment_method_types`, `amount`, `amount_details`, `application_fee_amount`, `capture_method`, `currency`, `customer`, `customer_account`, `description`, `excluded_payment_method_types`, `expand`, `hooks`, `metadata`, `payment_details`, and 11 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, intent: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/payment_intents/{}", segment(intent)),
                params.into(),
            )
            .await
    }

    /// Lists all LineItems of a given PaymentIntent.
    ///
    /// `GET /v1/payment_intents/{intent}/amount_details_line_items`
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list_amount_details_line_items(
        &self,
        intent: &str,
        params: impl Into<Params>,
    ) -> Result<List> {
        self.0
            .list(
                &format!(
                    "/v1/payment_intents/{}/amount_details_line_items",
                    segment(intent)
                ),
                params,
            )
            .await
    }

    /// Manually reconcile the remaining amount for a customer_balance PaymentIntent.
    ///
    /// `POST /v1/payment_intents/{intent}/apply_customer_balance`
    ///
    /// Parameters: `amount`, `currency`, `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn apply_customer_balance(
        &self,
        intent: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/payment_intents/{}/apply_customer_balance",
                    segment(intent)
                ),
                params.into(),
            )
            .await
    }

    /// You can cancel a PaymentIntent object when it’s in one of these statuses: requires_payment_method, requires_capture, requires_confirmation, requires_action or, in rare cases, processing.
    ///
    /// `POST /v1/payment_intents/{intent}/cancel`
    ///
    /// Parameters: `cancellation_reason`, `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn cancel(&self, intent: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/payment_intents/{}/cancel", segment(intent)),
                params.into(),
            )
            .await
    }

    /// Capture the funds of an existing uncaptured PaymentIntent when its status is requires_capture.
    ///
    /// `POST /v1/payment_intents/{intent}/capture`
    ///
    /// Parameters: `amount_details`, `amount_to_capture`, `application_fee_amount`, `expand`, `final_capture`, `hooks`, `metadata`, `payment_details`, `statement_descriptor`, `statement_descriptor_suffix`, `transfer_data`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn capture(&self, intent: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/payment_intents/{}/capture", segment(intent)),
                params.into(),
            )
            .await
    }

    /// Confirm that your customer intends to pay with current or provided payment method.
    ///
    /// `POST /v1/payment_intents/{intent}/confirm`
    ///
    /// Parameters: `allowed_payment_method_types`, `amount_details`, `amount_to_confirm`, `capture_method`, `confirmation_token`, `error_on_requires_action`, `excluded_payment_method_types`, `expand`, `hooks`, `mandate`, `mandate_data`, `off_session`, `payment_details`, `payment_method`, and 8 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn confirm(&self, intent: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/payment_intents/{}/confirm", segment(intent)),
                params.into(),
            )
            .await
    }

    /// Perform an incremental authorization on an eligible PaymentIntent.
    ///
    /// `POST /v1/payment_intents/{intent}/increment_authorization`
    ///
    /// Required: `amount`.
    ///
    /// Parameters: `amount_details`, `application_fee_amount`, `description`, `expand`, `hooks`, `metadata`, `payment_details`, `statement_descriptor`, `transfer_data`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn increment_authorization(
        &self,
        intent: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/payment_intents/{}/increment_authorization",
                    segment(intent)
                ),
                params.into(),
            )
            .await
    }

    /// Verifies microdeposits on a PaymentIntent object.
    ///
    /// `POST /v1/payment_intents/{intent}/verify_microdeposits`
    ///
    /// Parameters: `amounts`, `descriptor_code`, `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn verify_microdeposits(
        &self,
        intent: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/payment_intents/{}/verify_microdeposits",
                    segment(intent)
                ),
                params.into(),
            )
            .await
    }
}
