// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/terminal/readers`.
pub struct TerminalReaders<'a>(pub(crate) &'a Stripe);

impl TerminalReaders<'_> {
    /// Returns a list of Reader objects.
    ///
    /// `GET /v1/terminal/readers`
    ///
    /// Parameters: `device_type`, `ending_before`, `expand`, `limit`, `location`, `serial_number`, `starting_after`, `status`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/terminal/readers", params).await
    }

    /// Creates a new Reader object.
    ///
    /// `POST /v1/terminal/readers`
    ///
    /// Required: `registration_code`.
    ///
    /// Parameters: `expand`, `label`, `location`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/terminal/readers", params.into())
            .await
    }

    /// Deletes a Reader object.
    ///
    /// `DELETE /v1/terminal/readers/{reader}`
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn delete(&self, reader: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::DELETE,
                &format!("/v1/terminal/readers/{}", segment(reader)),
                params.into(),
            )
            .await
    }

    /// Retrieves a Reader object.
    ///
    /// `GET /v1/terminal/readers/{reader}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, reader: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/terminal/readers/{}", segment(reader)),
                params.into(),
            )
            .await
    }

    /// Updates a Reader object by setting the values of the parameters passed.
    ///
    /// `POST /v1/terminal/readers/{reader}`
    ///
    /// Parameters: `expand`, `label`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, reader: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/terminal/readers/{}", segment(reader)),
                params.into(),
            )
            .await
    }

    /// Cancels the current reader action.
    ///
    /// `POST /v1/terminal/readers/{reader}/cancel_action`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn cancel_action(&self, reader: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/terminal/readers/{}/cancel_action", segment(reader)),
                params.into(),
            )
            .await
    }

    /// Initiates an input collection flow on a Reader to display input forms and collect information from your customers.
    ///
    /// `POST /v1/terminal/readers/{reader}/collect_inputs`
    ///
    /// Required: `inputs`.
    ///
    /// Parameters: `expand`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn collect_inputs(&self, reader: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/terminal/readers/{}/collect_inputs", segment(reader)),
                params.into(),
            )
            .await
    }

    /// Initiates a payment flow on a Reader and updates the PaymentIntent with card details before manual confirmation.
    ///
    /// `POST /v1/terminal/readers/{reader}/collect_payment_method`
    ///
    /// Required: `payment_intent`.
    ///
    /// Parameters: `collect_config`, `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn collect_payment_method(
        &self,
        reader: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/terminal/readers/{}/collect_payment_method",
                    segment(reader)
                ),
                params.into(),
            )
            .await
    }

    /// Finalizes a payment on a Reader.
    ///
    /// `POST /v1/terminal/readers/{reader}/confirm_payment_intent`
    ///
    /// Required: `payment_intent`.
    ///
    /// Parameters: `confirm_config`, `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn confirm_payment_intent(
        &self,
        reader: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/terminal/readers/{}/confirm_payment_intent",
                    segment(reader)
                ),
                params.into(),
            )
            .await
    }

    /// Initiates a payment flow on a Reader.
    ///
    /// `POST /v1/terminal/readers/{reader}/process_payment_intent`
    ///
    /// Required: `payment_intent`.
    ///
    /// Parameters: `expand`, `process_config`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn process_payment_intent(
        &self,
        reader: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/terminal/readers/{}/process_payment_intent",
                    segment(reader)
                ),
                params.into(),
            )
            .await
    }

    /// Initiates a SetupIntent flow on a Reader.
    ///
    /// `POST /v1/terminal/readers/{reader}/process_setup_intent`
    ///
    /// Required: `allow_redisplay`, `setup_intent`.
    ///
    /// Parameters: `expand`, `process_config`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn process_setup_intent(
        &self,
        reader: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/terminal/readers/{}/process_setup_intent",
                    segment(reader)
                ),
                params.into(),
            )
            .await
    }

    /// Initiates an in-person refund on a Reader.
    ///
    /// `POST /v1/terminal/readers/{reader}/refund_payment`
    ///
    /// Parameters: `amount`, `charge`, `expand`, `metadata`, `payment_intent`, `refund_application_fee`, `refund_payment_config`, `reverse_transfer`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn refund_payment(&self, reader: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/terminal/readers/{}/refund_payment", segment(reader)),
                params.into(),
            )
            .await
    }

    /// Sets the reader display to show cart details.
    ///
    /// `POST /v1/terminal/readers/{reader}/set_reader_display`
    ///
    /// Required: `type`.
    ///
    /// Parameters: `cart`, `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn set_reader_display(
        &self,
        reader: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/terminal/readers/{}/set_reader_display",
                    segment(reader)
                ),
                params.into(),
            )
            .await
    }
}
