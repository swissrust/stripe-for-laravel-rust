// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/application_fees`.
pub struct ApplicationFees<'a>(pub(crate) &'a Stripe);

impl ApplicationFees<'_> {
    /// Returns a list of application fees you’ve previously collected.
    ///
    /// `GET /v1/application_fees`
    ///
    /// Parameters: `charge`, `created`, `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/application_fees", params).await
    }

    /// By default, you can see the 10 most recent refunds stored directly on the application fee object, but you can also retrieve details about a specific refund stored on the application fee.
    ///
    /// `GET /v1/application_fees/{fee}/refunds/{id}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve_refund(
        &self,
        fee: &str,
        id: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!(
                    "/v1/application_fees/{}/refunds/{}",
                    segment(fee),
                    segment(id)
                ),
                params.into(),
            )
            .await
    }

    /// Updates the specified application fee refund by setting the values of the parameters passed.
    ///
    /// `POST /v1/application_fees/{fee}/refunds/{id}`
    ///
    /// Parameters: `expand`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update_refund(
        &self,
        fee: &str,
        id: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/application_fees/{}/refunds/{}",
                    segment(fee),
                    segment(id)
                ),
                params.into(),
            )
            .await
    }

    /// Retrieves the details of an application fee that your account has collected.
    ///
    /// `GET /v1/application_fees/{id}`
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
                &format!("/v1/application_fees/{}", segment(id)),
                params.into(),
            )
            .await
    }

    /// You can see a list of the refunds belonging to a specific application fee.
    ///
    /// `GET /v1/application_fees/{id}/refunds`
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list_refunds(&self, id: &str, params: impl Into<Params>) -> Result<List> {
        self.0
            .list(
                &format!("/v1/application_fees/{}/refunds", segment(id)),
                params,
            )
            .await
    }

    /// Refunds an application fee that has previously been collected but not yet refunded.
    ///
    /// `POST /v1/application_fees/{id}/refunds`
    ///
    /// Parameters: `amount`, `expand`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create_refund(&self, id: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/application_fees/{}/refunds", segment(id)),
                params.into(),
            )
            .await
    }
}
