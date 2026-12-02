// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/issuing/physical_bundles`.
pub struct IssuingPhysicalBundles<'a>(pub(crate) &'a Stripe);

impl IssuingPhysicalBundles<'_> {
    /// Returns a list of physical bundle objects.
    ///
    /// `GET /v1/issuing/physical_bundles`
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`, `status`, `type`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/issuing/physical_bundles", params).await
    }

    /// Retrieves a physical bundle object.
    ///
    /// `GET /v1/issuing/physical_bundles/{physical_bundle}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(
        &self,
        physical_bundle: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/issuing/physical_bundles/{}", segment(physical_bundle)),
                params.into(),
            )
            .await
    }
}
