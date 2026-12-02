// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/refunds`.
pub struct Refunds<'a>(pub(crate) &'a Stripe);

impl Refunds<'_> {
    /// Returns a list of all refunds you created.
    ///
    /// `GET /v1/refunds`
    ///
    /// Parameters: `charge`, `created`, `ending_before`, `expand`, `limit`, `payment_intent`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/refunds", params).await
    }

    /// When you create a new refund, you must specify a Charge or a PaymentIntent object on which to create it.
    ///
    /// `POST /v1/refunds`
    ///
    /// Parameters: `amount`, `charge`, `currency`, `customer`, `expand`, `instructions_email`, `metadata`, `origin`, `payment_intent`, `reason`, `refund_application_fee`, `reverse_transfer`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/refunds", params.into())
            .await
    }

    /// Retrieves the details of an existing refund.
    ///
    /// `GET /v1/refunds/{refund}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, refund: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/refunds/{}", segment(refund)),
                params.into(),
            )
            .await
    }

    /// Updates the refund that you specify by setting the values of the passed parameters.
    ///
    /// `POST /v1/refunds/{refund}`
    ///
    /// Parameters: `expand`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, refund: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/refunds/{}", segment(refund)),
                params.into(),
            )
            .await
    }

    /// Cancels a refund with a status of requires_action.
    ///
    /// `POST /v1/refunds/{refund}/cancel`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn cancel(&self, refund: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/refunds/{}/cancel", segment(refund)),
                params.into(),
            )
            .await
    }
}
