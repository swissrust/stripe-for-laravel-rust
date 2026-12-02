// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/entitlements/active_entitlements`.
pub struct EntitlementsActiveEntitlements<'a>(pub(crate) &'a Stripe);

impl EntitlementsActiveEntitlements<'_> {
    /// Retrieve a list of active entitlements for a customer
    ///
    /// `GET /v1/entitlements/active_entitlements`
    ///
    /// Required: `customer`.
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0
            .list("/v1/entitlements/active_entitlements", params)
            .await
    }

    /// Retrieve an active entitlement
    ///
    /// `GET /v1/entitlements/active_entitlements/{id}`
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
                &format!("/v1/entitlements/active_entitlements/{}", segment(id)),
                params.into(),
            )
            .await
    }
}
