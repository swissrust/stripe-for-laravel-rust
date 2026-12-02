// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/invoiceitems`.
pub struct InvoiceItems<'a>(pub(crate) &'a Stripe);

impl InvoiceItems<'_> {
    /// Returns a list of your invoice items.
    ///
    /// `GET /v1/invoiceitems`
    ///
    /// Parameters: `created`, `customer`, `customer_account`, `ending_before`, `expand`, `invoice`, `limit`, `pending`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/invoiceitems", params).await
    }

    /// Creates an item to be added to a draft invoice (up to 250 items per invoice).
    ///
    /// `POST /v1/invoiceitems`
    ///
    /// Parameters: `amount`, `currency`, `customer`, `customer_account`, `description`, `discountable`, `discounts`, `expand`, `invoice`, `metadata`, `period`, `price_data`, `pricing`, `quantity`, and 6 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/invoiceitems", params.into())
            .await
    }

    /// Deletes an invoice item, removing it from an invoice.
    ///
    /// `DELETE /v1/invoiceitems/{invoiceitem}`
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn delete(&self, invoiceitem: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::DELETE,
                &format!("/v1/invoiceitems/{}", segment(invoiceitem)),
                params.into(),
            )
            .await
    }

    /// Retrieves the invoice item with the given ID.
    ///
    /// `GET /v1/invoiceitems/{invoiceitem}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, invoiceitem: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/invoiceitems/{}", segment(invoiceitem)),
                params.into(),
            )
            .await
    }

    /// Updates the amount or description of an invoice item on an upcoming invoice.
    ///
    /// `POST /v1/invoiceitems/{invoiceitem}`
    ///
    /// Parameters: `amount`, `description`, `discountable`, `discounts`, `expand`, `invoicing_rules`, `metadata`, `period`, `price_data`, `pricing`, `quantity`, `quantity_decimal`, `tax_behavior`, `tax_code`, and 2 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, invoiceitem: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/invoiceitems/{}", segment(invoiceitem)),
                params.into(),
            )
            .await
    }
}
