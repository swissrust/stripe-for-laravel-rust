// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/financial_connections/accounts`.
pub struct FinancialConnectionsAccounts<'a>(pub(crate) &'a Stripe);

impl FinancialConnectionsAccounts<'_> {
    /// Returns a list of Financial Connections Account objects.
    ///
    /// `GET /v1/financial_connections/accounts`
    ///
    /// Parameters: `account_holder`, `ending_before`, `expand`, `limit`, `session`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0
            .list("/v1/financial_connections/accounts", params)
            .await
    }

    /// Retrieves the details of a Financial Connections Account.
    ///
    /// `GET /v1/financial_connections/accounts/{account}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, account: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/financial_connections/accounts/{}", segment(account)),
                params.into(),
            )
            .await
    }

    /// Disables your access to a Financial Connections Account.
    ///
    /// `POST /v1/financial_connections/accounts/{account}/disconnect`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn disconnect(&self, account: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/financial_connections/accounts/{}/disconnect",
                    segment(account)
                ),
                params.into(),
            )
            .await
    }

    /// Lists all owners for a given Account
    ///
    /// `GET /v1/financial_connections/accounts/{account}/owners`
    ///
    /// Required: `ownership`.
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list_owners(&self, account: &str, params: impl Into<Params>) -> Result<List> {
        self.0
            .list(
                &format!(
                    "/v1/financial_connections/accounts/{}/owners",
                    segment(account)
                ),
                params,
            )
            .await
    }

    /// Refreshes the data associated with a Financial Connections Account.
    ///
    /// `POST /v1/financial_connections/accounts/{account}/refresh`
    ///
    /// Required: `features`.
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn refresh(&self, account: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/financial_connections/accounts/{}/refresh",
                    segment(account)
                ),
                params.into(),
            )
            .await
    }

    /// Subscribes to periodic refreshes of data associated with a Financial Connections Account.
    ///
    /// `POST /v1/financial_connections/accounts/{account}/subscribe`
    ///
    /// Required: `features`.
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn subscribe(&self, account: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/financial_connections/accounts/{}/subscribe",
                    segment(account)
                ),
                params.into(),
            )
            .await
    }

    /// Unsubscribes from periodic refreshes of data associated with a Financial Connections Account.
    ///
    /// `POST /v1/financial_connections/accounts/{account}/unsubscribe`
    ///
    /// Required: `features`.
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn unsubscribe(&self, account: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/financial_connections/accounts/{}/unsubscribe",
                    segment(account)
                ),
                params.into(),
            )
            .await
    }
}
