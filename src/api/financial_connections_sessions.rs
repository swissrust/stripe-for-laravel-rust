// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/financial_connections/sessions`.
pub struct FinancialConnectionsSessions<'a>(pub(crate) &'a Stripe);

impl FinancialConnectionsSessions<'_> {
    /// To launch the Financial Connections authorization flow, create a Session.
    ///
    /// `POST /v1/financial_connections/sessions`
    ///
    /// Required: `account_holder`, `permissions`.
    ///
    /// Parameters: `expand`, `filters`, `limits`, `manual_entry`, `prefetch`, `return_url`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                "/v1/financial_connections/sessions",
                params.into(),
            )
            .await
    }

    /// Retrieves the details of a Financial Connections Session
    ///
    /// `GET /v1/financial_connections/sessions/{session}`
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
                &format!("/v1/financial_connections/sessions/{}", segment(session)),
                params.into(),
            )
            .await
    }
}
