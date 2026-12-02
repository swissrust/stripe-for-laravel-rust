// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/test_helpers/issuing/personalization_designs`.
pub struct TestHelpersIssuingPersonalizationDesigns<'a>(pub(crate) &'a Stripe);

impl TestHelpersIssuingPersonalizationDesigns<'_> {
    /// Updates the status of the specified testmode personalization design object to active.
    ///
    /// `POST /v1/test_helpers/issuing/personalization_designs/{personalization_design}/activate`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn activate(
        &self,
        personalization_design: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/test_helpers/issuing/personalization_designs/{}/activate",
                    segment(personalization_design)
                ),
                params.into(),
            )
            .await
    }

    /// Updates the status of the specified testmode personalization design object to inactive.
    ///
    /// `POST /v1/test_helpers/issuing/personalization_designs/{personalization_design}/deactivate`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn deactivate(
        &self,
        personalization_design: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/test_helpers/issuing/personalization_designs/{}/deactivate",
                    segment(personalization_design)
                ),
                params.into(),
            )
            .await
    }

    /// Updates the status of the specified testmode personalization design object to rejected.
    ///
    /// `POST /v1/test_helpers/issuing/personalization_designs/{personalization_design}/reject`
    ///
    /// Required: `rejection_reasons`.
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn reject(
        &self,
        personalization_design: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/test_helpers/issuing/personalization_designs/{}/reject",
                    segment(personalization_design)
                ),
                params.into(),
            )
            .await
    }
}
