// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/terminal/configurations`.
pub struct TerminalConfigurations<'a>(pub(crate) &'a Stripe);

impl TerminalConfigurations<'_> {
    /// Returns a list of Configuration objects.
    ///
    /// `GET /v1/terminal/configurations`
    ///
    /// Parameters: `ending_before`, `expand`, `is_account_default`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/terminal/configurations", params).await
    }

    /// Creates a new Configuration object.
    ///
    /// `POST /v1/terminal/configurations`
    ///
    /// Parameters: `bbpos_wisepad3`, `bbpos_wisepos_e`, `cellular`, `expand`, `name`, `offline`, `reader_security`, `reboot_window`, `stripe_s700`, `stripe_s710`, `stripe_t600`, `tipping`, `verifone_m425`, `verifone_p400`, and 4 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/terminal/configurations", params.into())
            .await
    }

    /// Deletes a Configuration object.
    ///
    /// `DELETE /v1/terminal/configurations/{configuration}`
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn delete(&self, configuration: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::DELETE,
                &format!("/v1/terminal/configurations/{}", segment(configuration)),
                params.into(),
            )
            .await
    }

    /// Retrieves a Configuration object.
    ///
    /// `GET /v1/terminal/configurations/{configuration}`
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
                &format!("/v1/terminal/configurations/{}", segment(configuration)),
                params.into(),
            )
            .await
    }

    /// Updates a new Configuration object.
    ///
    /// `POST /v1/terminal/configurations/{configuration}`
    ///
    /// Parameters: `bbpos_wisepad3`, `bbpos_wisepos_e`, `cellular`, `expand`, `name`, `offline`, `reader_security`, `reboot_window`, `stripe_s700`, `stripe_s710`, `stripe_t600`, `tipping`, `verifone_m425`, `verifone_p400`, and 4 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, configuration: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/terminal/configurations/{}", segment(configuration)),
                params.into(),
            )
            .await
    }
}
