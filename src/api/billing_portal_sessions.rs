// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::error::Result;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/billing_portal/sessions`.
pub struct BillingPortalSessions<'a>(pub(crate) &'a Stripe);

impl BillingPortalSessions<'_> {
    /// Creates a session of the customer portal.
    ///
    /// `POST /v1/billing_portal/sessions`
    ///
    /// Parameters: `after_expiration`, `configuration`, `customer`, `customer_account`, `expand`, `flow_data`, `locale`, `on_behalf_of`, `return_url`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/billing_portal/sessions", params.into())
            .await
    }
}
