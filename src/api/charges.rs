// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/charges`.
pub struct Charges<'a>(pub(crate) &'a Stripe);

impl Charges<'_> {
    /// Returns a list of charges you’ve previously created.
    ///
    /// `GET /v1/charges`
    ///
    /// Parameters: `created`, `customer`, `ending_before`, `expand`, `limit`, `payment_intent`, `starting_after`, `transfer_group`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/charges", params).await
    }

    /// This method is deprecated and will be removed soon.
    ///
    /// `POST /v1/charges`
    ///
    /// Parameters: `amount`, `application_fee`, `application_fee_amount`, `capture`, `currency`, `customer`, `description`, `destination`, `expand`, `metadata`, `on_behalf_of`, `radar_options`, `receipt_email`, `shipping`, and 5 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/charges", params.into())
            .await
    }

    /// Search for charges you’ve previously created using Stripe’s Search Query Language.
    ///
    /// `GET /v1/charges/search`
    ///
    /// Required: `query`.
    ///
    /// Parameters: `expand`, `limit`, `page`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn search(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/charges/search", params).await
    }

    /// Retrieves the details of a charge that has previously been created.
    ///
    /// `GET /v1/charges/{charge}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, charge: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/charges/{}", segment(charge)),
                params.into(),
            )
            .await
    }

    /// Updates the specified charge by setting the values of the parameters passed.
    ///
    /// `POST /v1/charges/{charge}`
    ///
    /// Parameters: `customer`, `description`, `expand`, `fraud_details`, `metadata`, `receipt_email`, `shipping`, `transfer_group`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, charge: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/charges/{}", segment(charge)),
                params.into(),
            )
            .await
    }

    /// This method is deprecated and will be removed soon.
    ///
    /// `POST /v1/charges/{charge}/capture`
    ///
    /// Parameters: `amount`, `application_fee`, `application_fee_amount`, `expand`, `receipt_email`, `statement_descriptor`, `statement_descriptor_suffix`, `transfer_data`, `transfer_group`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn capture(&self, charge: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/charges/{}/capture", segment(charge)),
                params.into(),
            )
            .await
    }

    /// You can see a list of the refunds belonging to a specific charge.
    ///
    /// `GET /v1/charges/{charge}/refunds`
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list_refunds(&self, charge: &str, params: impl Into<Params>) -> Result<List> {
        self.0
            .list(&format!("/v1/charges/{}/refunds", segment(charge)), params)
            .await
    }

    /// Retrieves the details of an existing refund.
    ///
    /// `GET /v1/charges/{charge}/refunds/{refund}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve_refund(
        &self,
        charge: &str,
        refund: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!(
                    "/v1/charges/{}/refunds/{}",
                    segment(charge),
                    segment(refund)
                ),
                params.into(),
            )
            .await
    }
}
