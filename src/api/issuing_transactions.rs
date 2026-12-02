// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/issuing/transactions`.
pub struct IssuingTransactions<'a>(pub(crate) &'a Stripe);

impl IssuingTransactions<'_> {
    /// Returns a list of Issuing Transaction objects.
    ///
    /// `GET /v1/issuing/transactions`
    ///
    /// Parameters: `card`, `cardholder`, `created`, `ending_before`, `expand`, `limit`, `starting_after`, `type`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/issuing/transactions", params).await
    }

    /// Retrieves an Issuing Transaction object.
    ///
    /// `GET /v1/issuing/transactions/{transaction}`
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
                &format!("/v1/issuing/transactions/{}", segment(transaction)),
                params.into(),
            )
            .await
    }

    /// Updates the specified Issuing Transaction object by setting the values of the parameters passed.
    ///
    /// `POST /v1/issuing/transactions/{transaction}`
    ///
    /// Parameters: `expand`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, transaction: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/issuing/transactions/{}", segment(transaction)),
                params.into(),
            )
            .await
    }
}
