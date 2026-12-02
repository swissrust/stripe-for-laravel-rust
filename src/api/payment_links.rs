// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/payment_links`.
pub struct PaymentLinks<'a>(pub(crate) &'a Stripe);

impl PaymentLinks<'_> {
    /// Returns a list of your payment links.
    ///
    /// `GET /v1/payment_links`
    ///
    /// Parameters: `active`, `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/payment_links", params).await
    }

    /// Creates a payment link.
    ///
    /// `POST /v1/payment_links`
    ///
    /// Required: `line_items`.
    ///
    /// Parameters: `after_completion`, `allow_promotion_codes`, `application_fee_amount`, `application_fee_percent`, `automatic_tax`, `billing_address_collection`, `consent_collection`, `currency`, `custom_fields`, `custom_text`, `customer_creation`, `expand`, `inactive_message`, `invoice_creation`, and 17 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/payment_links", params.into())
            .await
    }

    /// Retrieve a payment link.
    ///
    /// `GET /v1/payment_links/{payment_link}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, payment_link: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/payment_links/{}", segment(payment_link)),
                params.into(),
            )
            .await
    }

    /// Updates a payment link.
    ///
    /// `POST /v1/payment_links/{payment_link}`
    ///
    /// Parameters: `active`, `after_completion`, `allow_promotion_codes`, `application_fee_amount`, `application_fee_percent`, `automatic_tax`, `billing_address_collection`, `consent_collection`, `custom_fields`, `custom_text`, `customer_creation`, `expand`, `inactive_message`, `invoice_creation`, and 17 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, payment_link: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/payment_links/{}", segment(payment_link)),
                params.into(),
            )
            .await
    }

    /// When retrieving a payment link, there is an includable line_items property containing the first handful of those items.
    ///
    /// `GET /v1/payment_links/{payment_link}/line_items`
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list_line_items(
        &self,
        payment_link: &str,
        params: impl Into<Params>,
    ) -> Result<List> {
        self.0
            .list(
                &format!("/v1/payment_links/{}/line_items", segment(payment_link)),
                params,
            )
            .await
    }
}
