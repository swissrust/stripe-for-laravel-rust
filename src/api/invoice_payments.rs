// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/invoice_payments`.
pub struct InvoicePayments<'a>(pub(crate) &'a Stripe);

impl InvoicePayments<'_> {
    /// When retrieving an invoice, there is an includable payments property containing the first handful of those items.
    ///
    /// `GET /v1/invoice_payments`
    ///
    /// Parameters: `created`, `ending_before`, `expand`, `invoice`, `limit`, `payment`, `starting_after`, `status`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/invoice_payments", params).await
    }

    /// Retrieves the invoice payment with the given ID.
    ///
    /// `GET /v1/invoice_payments/{invoice_payment}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(
        &self,
        invoice_payment: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/invoice_payments/{}", segment(invoice_payment)),
                params.into(),
            )
            .await
    }
}
