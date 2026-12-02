// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/sigma/scheduled_query_runs`.
pub struct SigmaScheduledQueryRuns<'a>(pub(crate) &'a Stripe);

impl SigmaScheduledQueryRuns<'_> {
    /// Returns a list of scheduled query runs.
    ///
    /// `GET /v1/sigma/scheduled_query_runs`
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/sigma/scheduled_query_runs", params).await
    }

    /// Retrieves the details of a scheduled query run.
    ///
    /// `GET /v1/sigma/scheduled_query_runs/{scheduled_query_run}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(
        &self,
        scheduled_query_run: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!(
                    "/v1/sigma/scheduled_query_runs/{}",
                    segment(scheduled_query_run)
                ),
                params.into(),
            )
            .await
    }
}
