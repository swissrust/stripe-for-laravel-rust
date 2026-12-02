// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/treasury/financial_accounts`.
pub struct TreasuryFinancialAccounts<'a>(pub(crate) &'a Stripe);

impl TreasuryFinancialAccounts<'_> {
    /// Returns a list of FinancialAccounts.
    ///
    /// `GET /v1/treasury/financial_accounts`
    ///
    /// Parameters: `created`, `ending_before`, `expand`, `limit`, `starting_after`, `status`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/treasury/financial_accounts", params).await
    }

    /// Creates a new FinancialAccount.
    ///
    /// `POST /v1/treasury/financial_accounts`
    ///
    /// Required: `supported_currencies`.
    ///
    /// Parameters: `expand`, `features`, `metadata`, `nickname`, `platform_restrictions`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                "/v1/treasury/financial_accounts",
                params.into(),
            )
            .await
    }

    /// Retrieves the details of a FinancialAccount.
    ///
    /// `GET /v1/treasury/financial_accounts/{financial_account}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(
        &self,
        financial_account: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!(
                    "/v1/treasury/financial_accounts/{}",
                    segment(financial_account)
                ),
                params.into(),
            )
            .await
    }

    /// Updates the details of a FinancialAccount.
    ///
    /// `POST /v1/treasury/financial_accounts/{financial_account}`
    ///
    /// Parameters: `expand`, `features`, `forwarding_settings`, `metadata`, `nickname`, `platform_restrictions`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(
        &self,
        financial_account: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/treasury/financial_accounts/{}",
                    segment(financial_account)
                ),
                params.into(),
            )
            .await
    }

    /// Closes a FinancialAccount.
    ///
    /// `POST /v1/treasury/financial_accounts/{financial_account}/close`
    ///
    /// Parameters: `expand`, `forwarding_settings`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn close(
        &self,
        financial_account: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/treasury/financial_accounts/{}/close",
                    segment(financial_account)
                ),
                params.into(),
            )
            .await
    }

    /// Retrieves Features information associated with the FinancialAccount.
    ///
    /// `GET /v1/treasury/financial_accounts/{financial_account}/features`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve_features(
        &self,
        financial_account: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!(
                    "/v1/treasury/financial_accounts/{}/features",
                    segment(financial_account)
                ),
                params.into(),
            )
            .await
    }

    /// Updates the Features associated with a FinancialAccount.
    ///
    /// `POST /v1/treasury/financial_accounts/{financial_account}/features`
    ///
    /// Parameters: `card_issuing`, `deposit_insurance`, `expand`, `financial_addresses`, `inbound_transfers`, `intra_stripe_flows`, `outbound_payments`, `outbound_transfers`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update_features(
        &self,
        financial_account: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/treasury/financial_accounts/{}/features",
                    segment(financial_account)
                ),
                params.into(),
            )
            .await
    }
}
