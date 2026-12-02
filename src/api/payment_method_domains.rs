// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/payment_method_domains`.
pub struct PaymentMethodDomains<'a>(pub(crate) &'a Stripe);

impl PaymentMethodDomains<'_> {
    /// Lists the details of existing payment method domains.
    ///
    /// `GET /v1/payment_method_domains`
    ///
    /// Parameters: `domain_name`, `enabled`, `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/payment_method_domains", params).await
    }

    /// Creates a payment method domain.
    ///
    /// `POST /v1/payment_method_domains`
    ///
    /// Required: `domain_name`.
    ///
    /// Parameters: `enabled`, `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/payment_method_domains", params.into())
            .await
    }

    /// Retrieves the details of an existing payment method domain.
    ///
    /// `GET /v1/payment_method_domains/{payment_method_domain}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(
        &self,
        payment_method_domain: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!(
                    "/v1/payment_method_domains/{}",
                    segment(payment_method_domain)
                ),
                params.into(),
            )
            .await
    }

    /// Updates an existing payment method domain.
    ///
    /// `POST /v1/payment_method_domains/{payment_method_domain}`
    ///
    /// Parameters: `enabled`, `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(
        &self,
        payment_method_domain: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/payment_method_domains/{}",
                    segment(payment_method_domain)
                ),
                params.into(),
            )
            .await
    }

    /// Some payment methods might require additional steps to register a domain.
    ///
    /// `POST /v1/payment_method_domains/{payment_method_domain}/validate`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn validate(
        &self,
        payment_method_domain: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/payment_method_domains/{}/validate",
                    segment(payment_method_domain)
                ),
                params.into(),
            )
            .await
    }
}
