// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/tax/transactions`.
pub struct TaxTransactions<'a>(pub(crate) &'a Stripe);

impl TaxTransactions<'_> {
    /// Creates a Tax Transaction from a calculation, if that calculation hasn’t expired.
    ///
    /// `POST /v1/tax/transactions/create_from_calculation`
    ///
    /// Required: `calculation`, `reference`.
    ///
    /// Parameters: `expand`, `metadata`, `posted_at`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create_from_calculation(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                "/v1/tax/transactions/create_from_calculation",
                params.into(),
            )
            .await
    }

    /// Partially or fully reverses a previously created Transaction.
    ///
    /// `POST /v1/tax/transactions/create_reversal`
    ///
    /// Required: `mode`, `original_transaction`, `reference`.
    ///
    /// Parameters: `expand`, `flat_amount`, `line_items`, `metadata`, `shipping_cost`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create_reversal(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                "/v1/tax/transactions/create_reversal",
                params.into(),
            )
            .await
    }

    /// Retrieves a Tax Transaction object.
    ///
    /// `GET /v1/tax/transactions/{transaction}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, transaction: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/tax/transactions/{}", segment(transaction)),
                params.into(),
            )
            .await
    }

    /// Retrieves the line items of a committed standalone transaction as a collection.
    ///
    /// `GET /v1/tax/transactions/{transaction}/line_items`
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list_line_items(
        &self,
        transaction: &str,
        params: impl Into<Params>,
    ) -> Result<List> {
        self.0
            .list(
                &format!("/v1/tax/transactions/{}/line_items", segment(transaction)),
                params,
            )
            .await
    }
}
