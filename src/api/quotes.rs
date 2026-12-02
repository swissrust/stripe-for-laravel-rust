// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/quotes`.
pub struct Quotes<'a>(pub(crate) &'a Stripe);

impl Quotes<'_> {
    /// Returns a list of your quotes.
    ///
    /// `GET /v1/quotes`
    ///
    /// Parameters: `customer`, `customer_account`, `ending_before`, `expand`, `limit`, `starting_after`, `status`, `test_clock`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/quotes", params).await
    }

    /// A quote models prices and services for a customer.
    ///
    /// `POST /v1/quotes`
    ///
    /// Parameters: `application_fee_amount`, `application_fee_percent`, `automatic_tax`, `collection_method`, `customer`, `customer_account`, `default_tax_rates`, `description`, `discounts`, `expand`, `expires_at`, `footer`, `from_quote`, `header`, and 7 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/quotes", params.into())
            .await
    }

    /// Retrieves the quote with the given ID.
    ///
    /// `GET /v1/quotes/{quote}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, quote: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/quotes/{}", segment(quote)),
                params.into(),
            )
            .await
    }

    /// A quote models prices and services for a customer.
    ///
    /// `POST /v1/quotes/{quote}`
    ///
    /// Parameters: `application_fee_amount`, `application_fee_percent`, `automatic_tax`, `collection_method`, `customer`, `customer_account`, `default_tax_rates`, `description`, `discounts`, `expand`, `expires_at`, `footer`, `header`, `invoice_settings`, and 5 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, quote: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/quotes/{}", segment(quote)),
                params.into(),
            )
            .await
    }

    /// Accepts the specified quote.
    ///
    /// `POST /v1/quotes/{quote}/accept`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn accept(&self, quote: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/quotes/{}/accept", segment(quote)),
                params.into(),
            )
            .await
    }

    /// Cancels the quote.
    ///
    /// `POST /v1/quotes/{quote}/cancel`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn cancel(&self, quote: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/quotes/{}/cancel", segment(quote)),
                params.into(),
            )
            .await
    }

    /// When retrieving a quote, there is an includable computed.upfront.line_items property containing the first handful of those items.
    ///
    /// `GET /v1/quotes/{quote}/computed_upfront_line_items`
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list_computed_upfront_line_items(
        &self,
        quote: &str,
        params: impl Into<Params>,
    ) -> Result<List> {
        self.0
            .list(
                &format!("/v1/quotes/{}/computed_upfront_line_items", segment(quote)),
                params,
            )
            .await
    }

    /// Finalizes the quote.
    ///
    /// `POST /v1/quotes/{quote}/finalize`
    ///
    /// Parameters: `expand`, `expires_at`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn finalize_quote(&self, quote: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/quotes/{}/finalize", segment(quote)),
                params.into(),
            )
            .await
    }

    /// When retrieving a quote, there is an includable line_items property containing the first handful of those items.
    ///
    /// `GET /v1/quotes/{quote}/line_items`
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list_line_items(&self, quote: &str, params: impl Into<Params>) -> Result<List> {
        self.0
            .list(&format!("/v1/quotes/{}/line_items", segment(quote)), params)
            .await
    }

    /// Download the PDF for a finalized quote.
    ///
    /// `GET /v1/quotes/{quote}/pdf`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn pdf(&self, quote: &str, params: impl Into<Params>) -> Result<Vec<u8>> {
        self.0
            .download(&format!("/v1/quotes/{}/pdf", segment(quote)), params.into())
            .await
    }
}
