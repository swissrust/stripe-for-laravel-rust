// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/identity/verification_sessions`.
pub struct IdentityVerificationSessions<'a>(pub(crate) &'a Stripe);

impl IdentityVerificationSessions<'_> {
    /// Returns a list of VerificationSessions
    ///
    /// `GET /v1/identity/verification_sessions`
    ///
    /// Parameters: `client_reference_id`, `created`, `ending_before`, `expand`, `limit`, `related_customer`, `related_customer_account`, `starting_after`, `status`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0
            .list("/v1/identity/verification_sessions", params)
            .await
    }

    /// Creates a VerificationSession object.
    ///
    /// `POST /v1/identity/verification_sessions`
    ///
    /// Parameters: `client_reference_id`, `expand`, `metadata`, `options`, `provided_details`, `related_customer`, `related_customer_account`, `related_person`, `return_url`, `type`, `verification_flow`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                "/v1/identity/verification_sessions",
                params.into(),
            )
            .await
    }

    /// Retrieves the details of a VerificationSession that was previously created.
    ///
    /// `GET /v1/identity/verification_sessions/{session}`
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
                &format!("/v1/identity/verification_sessions/{}", segment(session)),
                params.into(),
            )
            .await
    }

    /// Updates a VerificationSession object.
    ///
    /// `POST /v1/identity/verification_sessions/{session}`
    ///
    /// Parameters: `expand`, `metadata`, `options`, `provided_details`, `type`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, session: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/identity/verification_sessions/{}", segment(session)),
                params.into(),
            )
            .await
    }

    /// A VerificationSession object can be canceled when it is in requires_input status.
    ///
    /// `POST /v1/identity/verification_sessions/{session}/cancel`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn cancel(&self, session: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/identity/verification_sessions/{}/cancel",
                    segment(session)
                ),
                params.into(),
            )
            .await
    }

    /// Redact a VerificationSession to remove all collected information from Stripe.
    ///
    /// `POST /v1/identity/verification_sessions/{session}/redact`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn redact(&self, session: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/identity/verification_sessions/{}/redact",
                    segment(session)
                ),
                params.into(),
            )
            .await
    }
}
