// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/credit_notes`.
pub struct CreditNotes<'a>(pub(crate) &'a Stripe);

impl CreditNotes<'_> {
    /// Returns a list of credit notes.
    ///
    /// `GET /v1/credit_notes`
    ///
    /// Parameters: `created`, `customer`, `customer_account`, `ending_before`, `expand`, `invoice`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/credit_notes", params).await
    }

    /// Issue a credit note to adjust the amount of a finalized invoice.
    ///
    /// `POST /v1/credit_notes`
    ///
    /// Required: `invoice`.
    ///
    /// Parameters: `amount`, `credit_amount`, `effective_at`, `email_type`, `expand`, `lines`, `memo`, `metadata`, `out_of_band_amount`, `reason`, `refund_amount`, `refunds`, `shipping_cost`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/credit_notes", params.into())
            .await
    }

    /// Get a preview of a credit note without creating it.
    ///
    /// `GET /v1/credit_notes/preview`
    ///
    /// Required: `invoice`.
    ///
    /// Parameters: `amount`, `credit_amount`, `effective_at`, `email_type`, `expand`, `lines`, `memo`, `metadata`, `out_of_band_amount`, `reason`, `refund_amount`, `refunds`, `shipping_cost`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn preview(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::GET, "/v1/credit_notes/preview", params.into())
            .await
    }

    /// When retrieving a credit note preview, you’ll get a lines property containing the first handful of those items.
    ///
    /// `GET /v1/credit_notes/preview/lines`
    ///
    /// Required: `invoice`.
    ///
    /// Parameters: `amount`, `credit_amount`, `effective_at`, `email_type`, `ending_before`, `expand`, `limit`, `lines`, `memo`, `metadata`, `out_of_band_amount`, `reason`, `refund_amount`, `refunds`, and 2 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn preview_lines(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/credit_notes/preview/lines", params).await
    }

    /// When retrieving a credit note, you’ll get a lines property containing the first handful of those items.
    ///
    /// `GET /v1/credit_notes/{credit_note}/lines`
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list_lines(&self, credit_note: &str, params: impl Into<Params>) -> Result<List> {
        self.0
            .list(
                &format!("/v1/credit_notes/{}/lines", segment(credit_note)),
                params,
            )
            .await
    }

    /// Retrieves the credit note object with the given identifier.
    ///
    /// `GET /v1/credit_notes/{id}`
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
                &format!("/v1/credit_notes/{}", segment(id)),
                params.into(),
            )
            .await
    }

    /// Updates an existing credit note.
    ///
    /// `POST /v1/credit_notes/{id}`
    ///
    /// Parameters: `expand`, `memo`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, id: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/credit_notes/{}", segment(id)),
                params.into(),
            )
            .await
    }

    /// Marks a credit note as void.
    ///
    /// `POST /v1/credit_notes/{id}/void`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn void_credit_note(&self, id: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/credit_notes/{}/void", segment(id)),
                params.into(),
            )
            .await
    }
}
