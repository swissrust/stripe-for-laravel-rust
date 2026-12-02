// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/three_d_secure/authentications`.
pub struct ThreeDSecureAuthentications<'a>(pub(crate) &'a Stripe);

impl ThreeDSecureAuthentications<'_> {
    /// Returns a list of 3D Secure Authentications.
    ///
    /// `GET /v1/three_d_secure/authentications`
    ///
    /// Parameters: `created`, `ending_before`, `expand`, `limit`, `starting_after`, `status`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0
            .list("/v1/three_d_secure/authentications", params)
            .await
    }

    /// This endpoint creates a 3DS Authentication.
    ///
    /// `POST /v1/three_d_secure/authentications`
    ///
    /// Required: `channel`, `message_category`.
    ///
    /// Parameters: `acquirer_details`, `amount`, `currency`, `directory_server`, `expand`, `flow_preference`, `future_usage`, `metadata`, `payment_method`, `payment_method_data`, `reason`, `shipping_address`, `submit`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                "/v1/three_d_secure/authentications",
                params.into(),
            )
            .await
    }

    /// This endpoint retrieves a 3DS Authentication.
    ///
    /// `GET /v1/three_d_secure/authentications/{authentication}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(
        &self,
        authentication: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!(
                    "/v1/three_d_secure/authentications/{}",
                    segment(authentication)
                ),
                params.into(),
            )
            .await
    }

    /// This endpoint cancels a 3DS Authentication.
    ///
    /// `POST /v1/three_d_secure/authentications/{authentication}/cancel`
    ///
    /// Parameters: `expand`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn cancel(&self, authentication: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/three_d_secure/authentications/{}/cancel",
                    segment(authentication)
                ),
                params.into(),
            )
            .await
    }

    /// This endpoint submits a 3DS Authentication.
    ///
    /// `POST /v1/three_d_secure/authentications/{authentication}/submit`
    ///
    /// Parameters: `expand`, `fingerprinting_result`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn submit(&self, authentication: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/three_d_secure/authentications/{}/submit",
                    segment(authentication)
                ),
                params.into(),
            )
            .await
    }
}
