// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::error::Result;
use crate::object::List;
use crate::params::Params;

/// The operations under `/v1/setup_attempts`.
pub struct SetupAttempts<'a>(pub(crate) &'a Stripe);

impl SetupAttempts<'_> {
    /// Returns a list of SetupAttempts that associate with a provided SetupIntent.
    ///
    /// `GET /v1/setup_attempts`
    ///
    /// Required: `setup_intent`.
    ///
    /// Parameters: `created`, `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/setup_attempts", params).await
    }
}
