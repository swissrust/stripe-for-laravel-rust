// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/subscription_items`.
pub struct SubscriptionItems<'a>(pub(crate) &'a Stripe);

impl SubscriptionItems<'_> {
    /// Returns a list of your subscription items for a given subscription.
    ///
    /// `GET /v1/subscription_items`
    ///
    /// Required: `subscription`.
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/subscription_items", params).await
    }

    /// Adds a new item to an existing subscription.
    ///
    /// `POST /v1/subscription_items`
    ///
    /// Required: `subscription`.
    ///
    /// Parameters: `billing_thresholds`, `current_trial`, `discounts`, `expand`, `metadata`, `payment_behavior`, `plan`, `price`, `price_data`, `proration_behavior`, `proration_date`, `quantity`, `tax_rates`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/subscription_items", params.into())
            .await
    }

    /// Deletes an item from the subscription.
    ///
    /// `DELETE /v1/subscription_items/{item}`
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn delete(&self, item: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::DELETE,
                &format!("/v1/subscription_items/{}", segment(item)),
                params.into(),
            )
            .await
    }

    /// Retrieves the subscription item with the given ID.
    ///
    /// `GET /v1/subscription_items/{item}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, item: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/subscription_items/{}", segment(item)),
                params.into(),
            )
            .await
    }

    /// Updates the plan or quantity of an item on a current subscription.
    ///
    /// `POST /v1/subscription_items/{item}`
    ///
    /// Parameters: `billing_thresholds`, `current_trial`, `discounts`, `expand`, `metadata`, `off_session`, `payment_behavior`, `plan`, `price`, `price_data`, `proration_behavior`, `proration_date`, `quantity`, `tax_rates`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, item: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/subscription_items/{}", segment(item)),
                params.into(),
            )
            .await
    }
}
