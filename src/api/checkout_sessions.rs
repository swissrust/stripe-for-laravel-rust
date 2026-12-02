// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/checkout/sessions`.
pub struct CheckoutSessions<'a>(pub(crate) &'a Stripe);

impl CheckoutSessions<'_> {
    /// Returns a list of Checkout Sessions.
    ///
    /// `GET /v1/checkout/sessions`
    ///
    /// Parameters: `created`, `customer`, `customer_account`, `customer_details`, `ending_before`, `expand`, `limit`, `payment_intent`, `payment_link`, `starting_after`, `status`, `subscription`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/checkout/sessions", params).await
    }

    /// Creates a Checkout Session object.
    ///
    /// `POST /v1/checkout/sessions`
    ///
    /// Parameters: `adaptive_pricing`, `after_expiration`, `allow_promotion_codes`, `allowed_payment_method_types`, `automatic_tax`, `billing_address_collection`, `branding_settings`, `cancel_url`, `client_reference_id`, `consent_collection`, `currency`, `custom_fields`, `custom_text`, `customer`, and 37 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/checkout/sessions", params.into())
            .await
    }

    /// Retrieves a Checkout Session object.
    ///
    /// `GET /v1/checkout/sessions/{session}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, session: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/checkout/sessions/{}", segment(session)),
                params.into(),
            )
            .await
    }

    /// Updates a Checkout Session object.
    ///
    /// `POST /v1/checkout/sessions/{session}`
    ///
    /// Parameters: `collected_information`, `expand`, `line_items`, `metadata`, `payment_intent_data`, `shipping_options`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, session: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/checkout/sessions/{}", segment(session)),
                params.into(),
            )
            .await
    }

    /// A Checkout Session can be expired when it is in one of these statuses: open After it expires, a customer can’t complete a Checkout Session and customers loading the Checkout Session see a message saying the Checkout Session is expired.
    ///
    /// `POST /v1/checkout/sessions/{session}/expire`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn expire(&self, session: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/checkout/sessions/{}/expire", segment(session)),
                params.into(),
            )
            .await
    }

    /// When retrieving a Checkout Session, there is an includable line_items property containing the first handful of those items.
    ///
    /// `GET /v1/checkout/sessions/{session}/line_items`
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list_line_items(&self, session: &str, params: impl Into<Params>) -> Result<List> {
        self.0
            .list(
                &format!("/v1/checkout/sessions/{}/line_items", segment(session)),
                params,
            )
            .await
    }
}
