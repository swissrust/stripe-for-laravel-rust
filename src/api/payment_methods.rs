// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/payment_methods`.
pub struct PaymentMethods<'a>(pub(crate) &'a Stripe);

impl PaymentMethods<'_> {
    /// Returns a list of all PaymentMethods.
    ///
    /// `GET /v1/payment_methods`
    ///
    /// Parameters: `allow_redisplay`, `customer`, `customer_account`, `ending_before`, `expand`, `limit`, `starting_after`, `type`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/payment_methods", params).await
    }

    /// Creates a PaymentMethod object.
    ///
    /// `POST /v1/payment_methods`
    ///
    /// Parameters: `acss_debit`, `affirm`, `afterpay_clearpay`, `alipay`, `allow_redisplay`, `alma`, `amazon_pay`, `au_becs_debit`, `bacs_debit`, `bancontact`, `billie`, `billing_details`, `bizum`, `blik`, and 52 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/payment_methods", params.into())
            .await
    }

    /// Retrieves a PaymentMethod object attached to the StripeAccount.
    ///
    /// `GET /v1/payment_methods/{payment_method}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(
        &self,
        payment_method: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/payment_methods/{}", segment(payment_method)),
                params.into(),
            )
            .await
    }

    /// Updates a PaymentMethod object.
    ///
    /// `POST /v1/payment_methods/{payment_method}`
    ///
    /// Parameters: `allow_redisplay`, `billing_details`, `card`, `expand`, `metadata`, `us_bank_account`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, payment_method: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/payment_methods/{}", segment(payment_method)),
                params.into(),
            )
            .await
    }

    /// Attaches a PaymentMethod object to a Customer.
    ///
    /// `POST /v1/payment_methods/{payment_method}/attach`
    ///
    /// Parameters: `customer`, `customer_account`, `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn attach(&self, payment_method: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/payment_methods/{}/attach", segment(payment_method)),
                params.into(),
            )
            .await
    }

    /// Detaches a PaymentMethod object from a Customer.
    ///
    /// `POST /v1/payment_methods/{payment_method}/detach`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn detach(&self, payment_method: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/payment_methods/{}/detach", segment(payment_method)),
                params.into(),
            )
            .await
    }
}
