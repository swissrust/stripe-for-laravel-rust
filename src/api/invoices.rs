// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/invoices`.
pub struct Invoices<'a>(pub(crate) &'a Stripe);

impl Invoices<'_> {
    /// You can list all invoices, or list the invoices for a specific customer.
    ///
    /// `GET /v1/invoices`
    ///
    /// Parameters: `collection_method`, `created`, `customer`, `customer_account`, `due_date`, `ending_before`, `expand`, `limit`, `starting_after`, `status`, `subscription`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/invoices", params).await
    }

    /// This endpoint creates a draft invoice for a given customer.
    ///
    /// `POST /v1/invoices`
    ///
    /// Parameters: `account_tax_ids`, `application_fee_amount`, `auto_advance`, `automatic_tax`, `automatically_finalizes_at`, `collection_method`, `currency`, `custom_fields`, `customer`, `customer_account`, `days_until_due`, `default_payment_method`, `default_source`, `default_tax_rates`, and 19 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/invoices", params.into())
            .await
    }

    /// At any time, you can preview the upcoming invoice for a subscription or subscription schedule.
    ///
    /// `POST /v1/invoices/create_preview`
    ///
    /// Parameters: `automatic_tax`, `currency`, `customer`, `customer_account`, `customer_details`, `discounts`, `expand`, `invoice_items`, `issuer`, `on_behalf_of`, `preview_mode`, `schedule`, `schedule_details`, `subscription`, and 1 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create_preview(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/invoices/create_preview", params.into())
            .await
    }

    /// Search for invoices you’ve previously created using Stripe’s Search Query Language.
    ///
    /// `GET /v1/invoices/search`
    ///
    /// Required: `query`.
    ///
    /// Parameters: `expand`, `limit`, `page`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn search(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/invoices/search", params).await
    }

    /// Permanently deletes a one-off invoice draft.
    ///
    /// `DELETE /v1/invoices/{invoice}`
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn delete(&self, invoice: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::DELETE,
                &format!("/v1/invoices/{}", segment(invoice)),
                params.into(),
            )
            .await
    }

    /// Retrieves the invoice with the given ID.
    ///
    /// `GET /v1/invoices/{invoice}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, invoice: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/invoices/{}", segment(invoice)),
                params.into(),
            )
            .await
    }

    /// Draft invoices are fully editable.
    ///
    /// `POST /v1/invoices/{invoice}`
    ///
    /// Parameters: `account_tax_ids`, `application_fee_amount`, `auto_advance`, `automatic_tax`, `automatically_finalizes_at`, `collection_method`, `custom_fields`, `days_until_due`, `default_payment_method`, `default_source`, `default_tax_rates`, `description`, `discounts`, `due_date`, and 13 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, invoice: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/invoices/{}", segment(invoice)),
                params.into(),
            )
            .await
    }

    /// Adds multiple line items to an invoice.
    ///
    /// `POST /v1/invoices/{invoice}/add_lines`
    ///
    /// Required: `lines`.
    ///
    /// Parameters: `expand`, `invoice_metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn add_lines(&self, invoice: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/invoices/{}/add_lines", segment(invoice)),
                params.into(),
            )
            .await
    }

    /// Attaches a PaymentIntent or an Out of Band Payment to the invoice, adding it to the list of payments.
    ///
    /// `POST /v1/invoices/{invoice}/attach_payment`
    ///
    /// Parameters: `expand`, `payment_intent`, `payment_record`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn attach_payment(&self, invoice: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/invoices/{}/attach_payment", segment(invoice)),
                params.into(),
            )
            .await
    }

    /// Stripe automatically finalizes drafts before sending and attempting payment on invoices.
    ///
    /// `POST /v1/invoices/{invoice}/finalize`
    ///
    /// Parameters: `auto_advance`, `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn finalize_invoice(
        &self,
        invoice: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/invoices/{}/finalize", segment(invoice)),
                params.into(),
            )
            .await
    }

    /// When retrieving an invoice, you’ll get a lines property containing the total count of line items and the first handful of those items.
    ///
    /// `GET /v1/invoices/{invoice}/lines`
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list_lines(&self, invoice: &str, params: impl Into<Params>) -> Result<List> {
        self.0
            .list(&format!("/v1/invoices/{}/lines", segment(invoice)), params)
            .await
    }

    /// Updates an invoice’s line item.
    ///
    /// `POST /v1/invoices/{invoice}/lines/{line_item_id}`
    ///
    /// Parameters: `amount`, `description`, `discountable`, `discounts`, `expand`, `metadata`, `period`, `price_data`, `pricing`, `quantity`, `quantity_decimal`, `tax_amounts`, `tax_rates`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update_line(
        &self,
        invoice: &str,
        line_item_id: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/invoices/{}/lines/{}",
                    segment(invoice),
                    segment(line_item_id)
                ),
                params.into(),
            )
            .await
    }

    /// Marking an invoice as uncollectible is useful for keeping track of bad debts that can be written off for accounting purposes.
    ///
    /// `POST /v1/invoices/{invoice}/mark_uncollectible`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn mark_uncollectible(
        &self,
        invoice: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/invoices/{}/mark_uncollectible", segment(invoice)),
                params.into(),
            )
            .await
    }

    /// Stripe automatically creates and then attempts to collect payment on invoices for customers on subscriptions according to your subscriptions settings.
    ///
    /// `POST /v1/invoices/{invoice}/pay`
    ///
    /// Parameters: `expand`, `forgive`, `mandate`, `off_session`, `paid_out_of_band`, `payment_method`, `source`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn pay(&self, invoice: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/invoices/{}/pay", segment(invoice)),
                params.into(),
            )
            .await
    }

    /// Removes multiple line items from an invoice.
    ///
    /// `POST /v1/invoices/{invoice}/remove_lines`
    ///
    /// Required: `lines`.
    ///
    /// Parameters: `expand`, `invoice_metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn remove_lines(&self, invoice: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/invoices/{}/remove_lines", segment(invoice)),
                params.into(),
            )
            .await
    }

    /// Stripe will automatically send invoices to customers according to your subscriptions settings.
    ///
    /// `POST /v1/invoices/{invoice}/send`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn send_invoice(&self, invoice: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/invoices/{}/send", segment(invoice)),
                params.into(),
            )
            .await
    }

    /// Updates multiple line items on an invoice.
    ///
    /// `POST /v1/invoices/{invoice}/update_lines`
    ///
    /// Required: `lines`.
    ///
    /// Parameters: `expand`, `invoice_metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update_lines(&self, invoice: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/invoices/{}/update_lines", segment(invoice)),
                params.into(),
            )
            .await
    }

    /// Mark a finalized invoice as void.
    ///
    /// `POST /v1/invoices/{invoice}/void`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn void_invoice(&self, invoice: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/invoices/{}/void", segment(invoice)),
                params.into(),
            )
            .await
    }
}
