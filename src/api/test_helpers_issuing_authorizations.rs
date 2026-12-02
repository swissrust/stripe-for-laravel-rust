// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/test_helpers/issuing/authorizations`.
pub struct TestHelpersIssuingAuthorizations<'a>(pub(crate) &'a Stripe);

impl TestHelpersIssuingAuthorizations<'_> {
    /// Create a test-mode authorization.
    ///
    /// `POST /v1/test_helpers/issuing/authorizations`
    ///
    /// Required: `card`.
    ///
    /// Parameters: `amount`, `amount_details`, `authorization_method`, `currency`, `expand`, `fleet`, `fraud_disputability_likelihood`, `fuel`, `is_amount_controllable`, `merchant_amount`, `merchant_currency`, `merchant_data`, `network_data`, `risk_assessment`, and 2 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                "/v1/test_helpers/issuing/authorizations",
                params.into(),
            )
            .await
    }

    /// Capture a test-mode authorization.
    ///
    /// `POST /v1/test_helpers/issuing/authorizations/{authorization}/capture`
    ///
    /// Parameters: `capture_amount`, `close_authorization`, `expand`, `purchase_details`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn capture(&self, authorization: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/test_helpers/issuing/authorizations/{}/capture",
                    segment(authorization)
                ),
                params.into(),
            )
            .await
    }

    /// Expire a test-mode Authorization.
    ///
    /// `POST /v1/test_helpers/issuing/authorizations/{authorization}/expire`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn expire(&self, authorization: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/test_helpers/issuing/authorizations/{}/expire",
                    segment(authorization)
                ),
                params.into(),
            )
            .await
    }

    /// Finalize the amount on an Authorization prior to capture, when the initial authorization was for an estimated amount.
    ///
    /// `POST /v1/test_helpers/issuing/authorizations/{authorization}/finalize_amount`
    ///
    /// Required: `final_amount`.
    ///
    /// Parameters: `expand`, `fleet`, `fuel`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn finalize_amount(
        &self,
        authorization: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/test_helpers/issuing/authorizations/{}/finalize_amount",
                    segment(authorization)
                ),
                params.into(),
            )
            .await
    }

    /// Respond to a fraud challenge on a testmode Issuing authorization, simulating either a confirmation of fraud or a correction of legitimacy.
    ///
    /// `POST /v1/test_helpers/issuing/authorizations/{authorization}/fraud_challenges/respond`
    ///
    /// Required: `confirmed`.
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn respond(&self, authorization: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/test_helpers/issuing/authorizations/{}/fraud_challenges/respond",
                    segment(authorization)
                ),
                params.into(),
            )
            .await
    }

    /// Increment a test-mode Authorization.
    ///
    /// `POST /v1/test_helpers/issuing/authorizations/{authorization}/increment`
    ///
    /// Required: `increment_amount`.
    ///
    /// Parameters: `expand`, `is_amount_controllable`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn increment(
        &self,
        authorization: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/test_helpers/issuing/authorizations/{}/increment",
                    segment(authorization)
                ),
                params.into(),
            )
            .await
    }

    /// Reverse a test-mode Authorization.
    ///
    /// `POST /v1/test_helpers/issuing/authorizations/{authorization}/reverse`
    ///
    /// Parameters: `expand`, `reverse_amount`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn reverse(&self, authorization: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/test_helpers/issuing/authorizations/{}/reverse",
                    segment(authorization)
                ),
                params.into(),
            )
            .await
    }
}
