// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/payment_records`.
pub struct PaymentRecords<'a>(pub(crate) &'a Stripe);

impl PaymentRecords<'_> {
    /// List all the Payment Records for a given merchant.
    ///
    /// `GET /v1/payment_records`
    ///
    /// Parameters: `created_after`, `created_before`, `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/payment_records", params).await
    }

    /// Report a new Payment Record.
    ///
    /// `POST /v1/payment_records/report_payment`
    ///
    /// Required: `amount_requested`, `initiated_at`, `payment_method_details`.
    ///
    /// Parameters: `canceled`, `customer_details`, `customer_presence`, `description`, `expand`, `failed`, `guaranteed`, `metadata`, `outcome`, `processor_details`, `shipping_details`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn report_payment(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                "/v1/payment_records/report_payment",
                params.into(),
            )
            .await
    }

    /// Retrieves a Payment Record with the given ID
    ///
    /// `GET /v1/payment_records/{id}`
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
                &format!("/v1/payment_records/{}", segment(id)),
                params.into(),
            )
            .await
    }

    /// Report a new payment attempt on the specified Payment Record.
    ///
    /// `POST /v1/payment_records/{id}/report_payment_attempt`
    ///
    /// Required: `initiated_at`.
    ///
    /// Parameters: `canceled`, `description`, `expand`, `failed`, `guaranteed`, `metadata`, `outcome`, `payment_method_details`, `shipping_details`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn report_payment_attempt(
        &self,
        id: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/payment_records/{}/report_payment_attempt", segment(id)),
                params.into(),
            )
            .await
    }

    /// Report that the most recent payment attempt on the specified Payment Record was canceled.
    ///
    /// `POST /v1/payment_records/{id}/report_payment_attempt_canceled`
    ///
    /// Required: `canceled_at`.
    ///
    /// Parameters: `expand`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn report_payment_attempt_canceled(
        &self,
        id: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/payment_records/{}/report_payment_attempt_canceled",
                    segment(id)
                ),
                params.into(),
            )
            .await
    }

    /// Report that the most recent payment attempt on the specified Payment Record failed or errored.
    ///
    /// `POST /v1/payment_records/{id}/report_payment_attempt_failed`
    ///
    /// Required: `failed_at`.
    ///
    /// Parameters: `expand`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn report_payment_attempt_failed(
        &self,
        id: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/payment_records/{}/report_payment_attempt_failed",
                    segment(id)
                ),
                params.into(),
            )
            .await
    }

    /// Report that the most recent payment attempt on the specified Payment Record was guaranteed.
    ///
    /// `POST /v1/payment_records/{id}/report_payment_attempt_guaranteed`
    ///
    /// Required: `guaranteed_at`.
    ///
    /// Parameters: `expand`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn report_payment_attempt_guaranteed(
        &self,
        id: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/payment_records/{}/report_payment_attempt_guaranteed",
                    segment(id)
                ),
                params.into(),
            )
            .await
    }

    /// Report informational updates on the specified Payment Record.
    ///
    /// `POST /v1/payment_records/{id}/report_payment_attempt_informational`
    ///
    /// Parameters: `customer_details`, `description`, `expand`, `metadata`, `shipping_details`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn report_payment_attempt_informational(
        &self,
        id: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/payment_records/{}/report_payment_attempt_informational",
                    segment(id)
                ),
                params.into(),
            )
            .await
    }

    /// Report that the most recent payment attempt on the specified Payment Record was refunded.
    ///
    /// `POST /v1/payment_records/{id}/report_refund`
    ///
    /// Required: `outcome`, `processor_details`.
    ///
    /// Parameters: `amount`, `expand`, `initiated_at`, `metadata`, `refunded`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn report_refund(&self, id: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/payment_records/{}/report_refund", segment(id)),
                params.into(),
            )
            .await
    }
}
