// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/reporting/report_types`.
pub struct ReportingReportTypes<'a>(pub(crate) &'a Stripe);

impl ReportingReportTypes<'_> {
    /// Returns a full list of Report Types.
    ///
    /// `GET /v1/reporting/report_types`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/reporting/report_types", params).await
    }

    /// Retrieves the details of a Report Type.
    ///
    /// `GET /v1/reporting/report_types/{report_type}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, report_type: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/reporting/report_types/{}", segment(report_type)),
                params.into(),
            )
            .await
    }
}
