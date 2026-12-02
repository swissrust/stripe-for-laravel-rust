// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/reporting/report_runs`.
pub struct ReportingReportRuns<'a>(pub(crate) &'a Stripe);

impl ReportingReportRuns<'_> {
    /// Returns a list of Report Runs, with the most recent appearing first.
    ///
    /// `GET /v1/reporting/report_runs`
    ///
    /// Parameters: `created`, `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/reporting/report_runs", params).await
    }

    /// Creates a new object and begin running the report.
    ///
    /// `POST /v1/reporting/report_runs`
    ///
    /// Required: `report_type`.
    ///
    /// Parameters: `expand`, `parameters`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/reporting/report_runs", params.into())
            .await
    }

    /// Retrieves the details of an existing Report Run.
    ///
    /// `GET /v1/reporting/report_runs/{report_run}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, report_run: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/reporting/report_runs/{}", segment(report_run)),
                params.into(),
            )
            .await
    }
}
