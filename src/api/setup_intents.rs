// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/setup_intents`.
pub struct SetupIntents<'a>(pub(crate) &'a Stripe);

impl SetupIntents<'_> {
    /// Returns a list of SetupIntents.
    ///
    /// `GET /v1/setup_intents`
    ///
    /// Parameters: `attach_to_self`, `created`, `customer`, `customer_account`, `ending_before`, `expand`, `limit`, `payment_method`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/setup_intents", params).await
    }

    /// Creates a SetupIntent object.
    ///
    /// `POST /v1/setup_intents`
    ///
    /// Parameters: `allowed_payment_method_types`, `attach_to_self`, `automatic_payment_methods`, `confirm`, `confirmation_token`, `customer`, `customer_account`, `description`, `excluded_payment_method_types`, `expand`, `flow_directions`, `mandate_data`, `metadata`, `on_behalf_of`, and 8 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/setup_intents", params.into())
            .await
    }

    /// Retrieves the details of a SetupIntent that has previously been created.
    ///
    /// `GET /v1/setup_intents/{intent}`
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
                &format!("/v1/setup_intents/{}", segment(intent)),
                params.into(),
            )
            .await
    }

    /// Updates a SetupIntent object.
    ///
    /// `POST /v1/setup_intents/{intent}`
    ///
    /// Parameters: `allowed_payment_method_types`, `attach_to_self`, `customer`, `customer_account`, `description`, `excluded_payment_method_types`, `expand`, `flow_directions`, `metadata`, `payment_method`, `payment_method_configuration`, `payment_method_data`, `payment_method_options`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, intent: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/setup_intents/{}", segment(intent)),
                params.into(),
            )
            .await
    }

    /// You can cancel a SetupIntent object when it’s in one of these statuses: requires_payment_method, requires_confirmation, or requires_action.
    ///
    /// `POST /v1/setup_intents/{intent}/cancel`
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
                &format!("/v1/setup_intents/{}/cancel", segment(intent)),
                params.into(),
            )
            .await
    }

    /// Confirm that your customer intends to set up the current or provided payment method.
    ///
    /// `POST /v1/setup_intents/{intent}/confirm`
    ///
    /// Parameters: `allowed_payment_method_types`, `confirmation_token`, `expand`, `mandate_data`, `payment_method`, `payment_method_data`, `payment_method_options`, `return_url`, `use_stripe_sdk`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn confirm(&self, intent: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/setup_intents/{}/confirm", segment(intent)),
                params.into(),
            )
            .await
    }

    /// Verifies microdeposits on a SetupIntent object.
    ///
    /// `POST /v1/setup_intents/{intent}/verify_microdeposits`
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
                &format!("/v1/setup_intents/{}/verify_microdeposits", segment(intent)),
                params.into(),
            )
            .await
    }
}
