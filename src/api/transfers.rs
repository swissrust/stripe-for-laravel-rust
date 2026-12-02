// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/transfers`.
pub struct Transfers<'a>(pub(crate) &'a Stripe);

impl Transfers<'_> {
    /// Returns a list of existing transfers sent to connected accounts.
    ///
    /// `GET /v1/transfers`
    ///
    /// Parameters: `created`, `destination`, `ending_before`, `expand`, `limit`, `starting_after`, `transfer_group`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/transfers", params).await
    }

    /// To send funds from your Stripe account to a connected account, you create a new transfer object.
    ///
    /// `POST /v1/transfers`
    ///
    /// Required: `currency`, `destination`.
    ///
    /// Parameters: `amount`, `description`, `expand`, `metadata`, `source_transaction`, `source_type`, `transfer_group`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/transfers", params.into())
            .await
    }

    /// You can see a list of the reversals belonging to a specific transfer.
    ///
    /// `GET /v1/transfers/{id}/reversals`
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list_reversals(&self, id: &str, params: impl Into<Params>) -> Result<List> {
        self.0
            .list(&format!("/v1/transfers/{}/reversals", segment(id)), params)
            .await
    }

    /// When you create a new reversal, you must specify a transfer to create it on.
    ///
    /// `POST /v1/transfers/{id}/reversals`
    ///
    /// Parameters: `amount`, `description`, `expand`, `metadata`, `refund_application_fee`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create_reversal(&self, id: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/transfers/{}/reversals", segment(id)),
                params.into(),
            )
            .await
    }

    /// Retrieves the details of an existing transfer.
    ///
    /// `GET /v1/transfers/{transfer}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, transfer: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/transfers/{}", segment(transfer)),
                params.into(),
            )
            .await
    }

    /// Updates the specified transfer by setting the values of the parameters passed.
    ///
    /// `POST /v1/transfers/{transfer}`
    ///
    /// Parameters: `description`, `expand`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, transfer: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/transfers/{}", segment(transfer)),
                params.into(),
            )
            .await
    }

    /// By default, you can see the 10 most recent reversals stored directly on the transfer object, but you can also retrieve details about a specific reversal stored on the transfer.
    ///
    /// `GET /v1/transfers/{transfer}/reversals/{id}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve_reversal(
        &self,
        transfer: &str,
        id: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!(
                    "/v1/transfers/{}/reversals/{}",
                    segment(transfer),
                    segment(id)
                ),
                params.into(),
            )
            .await
    }

    /// Updates the specified reversal by setting the values of the parameters passed.
    ///
    /// `POST /v1/transfers/{transfer}/reversals/{id}`
    ///
    /// Parameters: `expand`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update_reversal(
        &self,
        transfer: &str,
        id: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/transfers/{}/reversals/{}",
                    segment(transfer),
                    segment(id)
                ),
                params.into(),
            )
            .await
    }
}
