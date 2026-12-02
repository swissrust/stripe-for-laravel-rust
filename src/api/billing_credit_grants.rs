// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/billing/credit_grants`.
pub struct BillingCreditGrants<'a>(pub(crate) &'a Stripe);

impl BillingCreditGrants<'_> {
    /// Retrieve a list of credit grants.
    ///
    /// `GET /v1/billing/credit_grants`
    ///
    /// Parameters: `customer`, `customer_account`, `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/billing/credit_grants", params).await
    }

    /// Creates a credit grant.
    ///
    /// `POST /v1/billing/credit_grants`
    ///
    /// Required: `amount`, `applicability_config`.
    ///
    /// Parameters: `category`, `customer`, `customer_account`, `effective_at`, `expand`, `expires_at`, `metadata`, `name`, `priority`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/billing/credit_grants", params.into())
            .await
    }

    /// Retrieves a credit grant.
    ///
    /// `GET /v1/billing/credit_grants/{id}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, id: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/billing/credit_grants/{}", segment(id)),
                params.into(),
            )
            .await
    }

    /// Updates a credit grant.
    ///
    /// `POST /v1/billing/credit_grants/{id}`
    ///
    /// Parameters: `expand`, `expires_at`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, id: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/billing/credit_grants/{}", segment(id)),
                params.into(),
            )
            .await
    }

    /// Expires a credit grant.
    ///
    /// `POST /v1/billing/credit_grants/{id}/expire`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn expire(&self, id: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/billing/credit_grants/{}/expire", segment(id)),
                params.into(),
            )
            .await
    }

    /// Voids a credit grant.
    ///
    /// `POST /v1/billing/credit_grants/{id}/void`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn void_grant(&self, id: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/billing/credit_grants/{}/void", segment(id)),
                params.into(),
            )
            .await
    }
}
