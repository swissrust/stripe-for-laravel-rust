// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/invoice_rendering_templates`.
pub struct InvoiceRenderingTemplates<'a>(pub(crate) &'a Stripe);

impl InvoiceRenderingTemplates<'_> {
    /// List all templates, ordered by creation date, with the most recently created template appearing first.
    ///
    /// `GET /v1/invoice_rendering_templates`
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`, `status`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/invoice_rendering_templates", params).await
    }

    /// Retrieves an invoice rendering template with the given ID.
    ///
    /// `GET /v1/invoice_rendering_templates/{template}`
    ///
    /// Parameters: `expand`, `version`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, template: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/invoice_rendering_templates/{}", segment(template)),
                params.into(),
            )
            .await
    }

    /// Updates the status of an invoice rendering template to ‘archived’ so no new Stripe objects (customers, invoices, etc.) can reference it.
    ///
    /// `POST /v1/invoice_rendering_templates/{template}/archive`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn archive(&self, template: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/invoice_rendering_templates/{}/archive",
                    segment(template)
                ),
                params.into(),
            )
            .await
    }

    /// Unarchive an invoice rendering template so it can be used on new Stripe objects again.
    ///
    /// `POST /v1/invoice_rendering_templates/{template}/unarchive`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn unarchive(&self, template: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/invoice_rendering_templates/{}/unarchive",
                    segment(template)
                ),
                params.into(),
            )
            .await
    }
}
