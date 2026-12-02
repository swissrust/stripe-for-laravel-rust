// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/subscriptions`.
pub struct Subscriptions<'a>(pub(crate) &'a Stripe);

impl Subscriptions<'_> {
    /// By default, returns a list of subscriptions that have not been canceled.
    ///
    /// `GET /v1/subscriptions`
    ///
    /// Parameters: `automatic_tax`, `collection_method`, `created`, `current_period_end`, `current_period_start`, `customer`, `customer_account`, `ending_before`, `expand`, `limit`, `plan`, `price`, `starting_after`, `status`, and 1 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/subscriptions", params).await
    }

    /// Creates a new subscription on an existing customer.
    ///
    /// `POST /v1/subscriptions`
    ///
    /// Parameters: `add_invoice_items`, `application_fee_percent`, `automatic_tax`, `backdate_start_date`, `billing_cycle_anchor`, `billing_cycle_anchor_config`, `billing_mode`, `billing_schedules`, `billing_thresholds`, `cancel_at`, `cancel_at_period_end`, `collection_method`, `currency`, `customer`, and 22 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/subscriptions", params.into())
            .await
    }

    /// Search for subscriptions you’ve previously created using Stripe’s Search Query Language.
    ///
    /// `GET /v1/subscriptions/search`
    ///
    /// Required: `query`.
    ///
    /// Parameters: `expand`, `limit`, `page`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn search(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/subscriptions/search", params).await
    }

    /// Cancels a customer’s subscription immediately.
    ///
    /// `DELETE /v1/subscriptions/{subscription_exposed_id}`
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn cancel(
        &self,
        subscription_exposed_id: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::DELETE,
                &format!("/v1/subscriptions/{}", segment(subscription_exposed_id)),
                params.into(),
            )
            .await
    }

    /// Retrieves the subscription with the given ID.
    ///
    /// `GET /v1/subscriptions/{subscription_exposed_id}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(
        &self,
        subscription_exposed_id: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/subscriptions/{}", segment(subscription_exposed_id)),
                params.into(),
            )
            .await
    }

    /// Updates an existing subscription to match the specified parameters.
    ///
    /// `POST /v1/subscriptions/{subscription_exposed_id}`
    ///
    /// Parameters: `add_invoice_items`, `application_fee_percent`, `automatic_tax`, `billing_cycle_anchor`, `billing_schedules`, `billing_thresholds`, `cancel_at`, `cancel_at_period_end`, `cancellation_details`, `collection_method`, `days_until_due`, `default_payment_method`, `default_source`, `default_tax_rates`, and 18 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(
        &self,
        subscription_exposed_id: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/subscriptions/{}", segment(subscription_exposed_id)),
                params.into(),
            )
            .await
    }

    /// Removes the currently applied discount on a subscription.
    ///
    /// `DELETE /v1/subscriptions/{subscription_exposed_id}/discount`
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn delete_discount(
        &self,
        subscription_exposed_id: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::DELETE,
                &format!(
                    "/v1/subscriptions/{}/discount",
                    segment(subscription_exposed_id)
                ),
                params.into(),
            )
            .await
    }

    /// Upgrade the billing_mode of an existing subscription.
    ///
    /// `POST /v1/subscriptions/{subscription}/migrate`
    ///
    /// Required: `billing_mode`.
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn migrate(&self, subscription: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/subscriptions/{}/migrate", segment(subscription)),
                params.into(),
            )
            .await
    }

    /// Pauses a subscription by transitioning it to the paused status.
    ///
    /// `POST /v1/subscriptions/{subscription}/pause`
    ///
    /// Parameters: `bill_for`, `expand`, `invoicing_behavior`, `type`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn pause(&self, subscription: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/subscriptions/{}/pause", segment(subscription)),
                params.into(),
            )
            .await
    }

    /// Initiates resumption of a paused subscription, optionally resetting the billing cycle anchor and creating prorations.
    ///
    /// `POST /v1/subscriptions/{subscription}/resume`
    ///
    /// Parameters: `billing_cycle_anchor`, `expand`, `payment_behavior`, `proration_behavior`, `proration_date`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn resume(&self, subscription: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/subscriptions/{}/resume", segment(subscription)),
                params.into(),
            )
            .await
    }
}
