// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/identity/verification_reports`.
pub struct IdentityVerificationReports<'a>(pub(crate) &'a Stripe);

impl IdentityVerificationReports<'_> {
    /// List all verification reports.
    ///
    /// `GET /v1/identity/verification_reports`
    ///
    /// Parameters: `client_reference_id`, `created`, `ending_before`, `expand`, `limit`, `starting_after`, `type`, `verification_session`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0
            .list("/v1/identity/verification_reports", params)
            .await
    }

    /// Retrieves an existing VerificationReport
    ///
    /// `GET /v1/identity/verification_reports/{report}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, report: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/identity/verification_reports/{}", segment(report)),
                params.into(),
            )
            .await
    }
}
