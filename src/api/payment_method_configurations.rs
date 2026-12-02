// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/payment_method_configurations`.
pub struct PaymentMethodConfigurations<'a>(pub(crate) &'a Stripe);

impl PaymentMethodConfigurations<'_> {
    /// List payment method configurations
    ///
    /// `GET /v1/payment_method_configurations`
    ///
    /// Parameters: `active`, `application`, `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0
            .list("/v1/payment_method_configurations", params)
            .await
    }

    /// Creates a payment method configuration
    ///
    /// `POST /v1/payment_method_configurations`
    ///
    /// Parameters: `acss_debit`, `affirm`, `afterpay_clearpay`, `alipay`, `alma`, `amazon_pay`, `apple_pay`, `apple_pay_later`, `au_becs_debit`, `bacs_debit`, `bancontact`, `billie`, `bizum`, `blik`, and 51 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                "/v1/payment_method_configurations",
                params.into(),
            )
            .await
    }

    /// Retrieve payment method configuration
    ///
    /// `GET /v1/payment_method_configurations/{configuration}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, configuration: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!(
                    "/v1/payment_method_configurations/{}",
                    segment(configuration)
                ),
                params.into(),
            )
            .await
    }

    /// Update payment method configuration
    ///
    /// `POST /v1/payment_method_configurations/{configuration}`
    ///
    /// Parameters: `acss_debit`, `active`, `affirm`, `afterpay_clearpay`, `alipay`, `alma`, `amazon_pay`, `apple_pay`, `apple_pay_later`, `au_becs_debit`, `bacs_debit`, `bancontact`, `billie`, `bizum`, and 51 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, configuration: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/payment_method_configurations/{}",
                    segment(configuration)
                ),
                params.into(),
            )
            .await
    }
}
