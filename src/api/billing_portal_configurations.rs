// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/billing_portal/configurations`.
pub struct BillingPortalConfigurations<'a>(pub(crate) &'a Stripe);

impl BillingPortalConfigurations<'_> {
    /// Returns a list of configurations that describe the functionality of the customer portal.
    ///
    /// `GET /v1/billing_portal/configurations`
    ///
    /// Parameters: `active`, `ending_before`, `expand`, `is_default`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0
            .list("/v1/billing_portal/configurations", params)
            .await
    }

    /// Creates a configuration that describes the functionality and behavior of a PortalSession
    ///
    /// `POST /v1/billing_portal/configurations`
    ///
    /// Required: `features`.
    ///
    /// Parameters: `business_profile`, `default_return_url`, `expand`, `login_page`, `metadata`, `name`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                "/v1/billing_portal/configurations",
                params.into(),
            )
            .await
    }

    /// Retrieves a configuration that describes the functionality of the customer portal.
    ///
    /// `GET /v1/billing_portal/configurations/{configuration}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, configuration: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!(
                    "/v1/billing_portal/configurations/{}",
                    segment(configuration)
                ),
                params.into(),
            )
            .await
    }

    /// Updates a configuration that describes the functionality of the customer portal.
    ///
    /// `POST /v1/billing_portal/configurations/{configuration}`
    ///
    /// Parameters: `active`, `business_profile`, `default_return_url`, `expand`, `features`, `login_page`, `metadata`, `name`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, configuration: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/billing_portal/configurations/{}",
                    segment(configuration)
                ),
                params.into(),
            )
            .await
    }
}
