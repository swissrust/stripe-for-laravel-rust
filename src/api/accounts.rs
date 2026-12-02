// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/accounts`.
pub struct Accounts<'a>(pub(crate) &'a Stripe);

impl Accounts<'_> {
    /// Returns a list of accounts connected to your platform via Connect.
    ///
    /// `GET /v1/accounts`
    ///
    /// Parameters: `created`, `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/accounts", params).await
    }

    /// With Connect, you can create Stripe accounts for your users.
    ///
    /// `POST /v1/accounts`
    ///
    /// Parameters: `account_token`, `business_profile`, `business_type`, `capabilities`, `company`, `controller`, `country`, `default_currency`, `documents`, `email`, `expand`, `external_account`, `groups`, `individual`, and 4 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/accounts", params.into())
            .await
    }

    /// With Connect, you can delete accounts you manage.
    ///
    /// `DELETE /v1/accounts/{account}`
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn delete(&self, account: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::DELETE,
                &format!("/v1/accounts/{}", segment(account)),
                params.into(),
            )
            .await
    }

    /// Retrieves the details of an account.
    ///
    /// `GET /v1/accounts/{account}`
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
                &format!("/v1/accounts/{}", segment(account)),
                params.into(),
            )
            .await
    }

    /// Updates a connected account by setting the values of the parameters passed.
    ///
    /// `POST /v1/accounts/{account}`
    ///
    /// Parameters: `account_token`, `business_profile`, `business_type`, `capabilities`, `company`, `default_currency`, `documents`, `email`, `expand`, `external_account`, `groups`, `individual`, `metadata`, `settings`, and 1 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, account: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/accounts/{}", segment(account)),
                params.into(),
            )
            .await
    }

    /// Returns a list of capabilities associated with the account.
    ///
    /// `GET /v1/accounts/{account}/capabilities`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list_capabilities(
        &self,
        account: &str,
        params: impl Into<Params>,
    ) -> Result<List> {
        self.0
            .list(
                &format!("/v1/accounts/{}/capabilities", segment(account)),
                params,
            )
            .await
    }

    /// Retrieves information about the specified Account Capability.
    ///
    /// `GET /v1/accounts/{account}/capabilities/{capability}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve_capability(
        &self,
        account: &str,
        capability: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!(
                    "/v1/accounts/{}/capabilities/{}",
                    segment(account),
                    segment(capability)
                ),
                params.into(),
            )
            .await
    }

    /// Updates an existing Account Capability.
    ///
    /// `POST /v1/accounts/{account}/capabilities/{capability}`
    ///
    /// Parameters: `expand`, `requested`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update_capability(
        &self,
        account: &str,
        capability: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/accounts/{}/capabilities/{}",
                    segment(account),
                    segment(capability)
                ),
                params.into(),
            )
            .await
    }

    /// List external accounts for an account.
    ///
    /// `GET /v1/accounts/{account}/external_accounts`
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `object`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list_external_accounts(
        &self,
        account: &str,
        params: impl Into<Params>,
    ) -> Result<List> {
        self.0
            .list(
                &format!("/v1/accounts/{}/external_accounts", segment(account)),
                params,
            )
            .await
    }

    /// Create an external account for a given account.
    ///
    /// `POST /v1/accounts/{account}/external_accounts`
    ///
    /// Required: `external_account`.
    ///
    /// Parameters: `default_for_currency`, `expand`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create_external_account(
        &self,
        account: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/accounts/{}/external_accounts", segment(account)),
                params.into(),
            )
            .await
    }

    /// Delete a specified external account for a given account.
    ///
    /// `DELETE /v1/accounts/{account}/external_accounts/{id}`
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn delete_external_account(
        &self,
        account: &str,
        id: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::DELETE,
                &format!(
                    "/v1/accounts/{}/external_accounts/{}",
                    segment(account),
                    segment(id)
                ),
                params.into(),
            )
            .await
    }

    /// Retrieve a specified external account for a given account.
    ///
    /// `GET /v1/accounts/{account}/external_accounts/{id}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve_external_account(
        &self,
        account: &str,
        id: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!(
                    "/v1/accounts/{}/external_accounts/{}",
                    segment(account),
                    segment(id)
                ),
                params.into(),
            )
            .await
    }

    /// Updates the metadata, account holder name, account holder type of a bank account belonging to a connected account and optionally sets it as the default for its currency.
    ///
    /// `POST /v1/accounts/{account}/external_accounts/{id}`
    ///
    /// Parameters: `account_holder_name`, `account_holder_type`, `account_type`, `address_city`, `address_country`, `address_line1`, `address_line2`, `address_state`, `address_zip`, `default_for_currency`, `documents`, `exp_month`, `exp_year`, `expand`, and 2 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update_external_account(
        &self,
        account: &str,
        id: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/accounts/{}/external_accounts/{}",
                    segment(account),
                    segment(id)
                ),
                params.into(),
            )
            .await
    }

    /// Creates a login link for a connected account to access the Express Dashboard.
    ///
    /// `POST /v1/accounts/{account}/login_links`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create_login_link(
        &self,
        account: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/accounts/{}/login_links", segment(account)),
                params.into(),
            )
            .await
    }

    /// Returns a list of people associated with the account’s legal entity.
    ///
    /// `GET /v1/accounts/{account}/persons`
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `relationship`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list_persons(&self, account: &str, params: impl Into<Params>) -> Result<List> {
        self.0
            .list(
                &format!("/v1/accounts/{}/persons", segment(account)),
                params,
            )
            .await
    }

    /// Creates a new person.
    ///
    /// `POST /v1/accounts/{account}/persons`
    ///
    /// Parameters: `additional_tos_acceptances`, `address`, `address_kana`, `address_kanji`, `dob`, `documents`, `email`, `expand`, `first_name`, `first_name_kana`, `first_name_kanji`, `full_name_aliases`, `gender`, `id_number`, and 15 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create_person(&self, account: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/accounts/{}/persons", segment(account)),
                params.into(),
            )
            .await
    }

    /// Deletes an existing person’s relationship to the account’s legal entity.
    ///
    /// `DELETE /v1/accounts/{account}/persons/{person}`
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn delete_person(
        &self,
        account: &str,
        person: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::DELETE,
                &format!(
                    "/v1/accounts/{}/persons/{}",
                    segment(account),
                    segment(person)
                ),
                params.into(),
            )
            .await
    }

    /// Retrieves an existing person.
    ///
    /// `GET /v1/accounts/{account}/persons/{person}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve_person(
        &self,
        account: &str,
        person: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!(
                    "/v1/accounts/{}/persons/{}",
                    segment(account),
                    segment(person)
                ),
                params.into(),
            )
            .await
    }

    /// Updates an existing person.
    ///
    /// `POST /v1/accounts/{account}/persons/{person}`
    ///
    /// Parameters: `additional_tos_acceptances`, `address`, `address_kana`, `address_kanji`, `dob`, `documents`, `email`, `expand`, `first_name`, `first_name_kana`, `first_name_kanji`, `full_name_aliases`, `gender`, `id_number`, and 15 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update_person(
        &self,
        account: &str,
        person: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/accounts/{}/persons/{}",
                    segment(account),
                    segment(person)
                ),
                params.into(),
            )
            .await
    }

    /// With Connect, you can reject accounts that you have flagged as suspicious.
    ///
    /// `POST /v1/accounts/{account}/reject`
    ///
    /// Required: `reason`.
    ///
    /// Parameters: `expand`, `payouts_action`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn reject(&self, account: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/accounts/{}/reject", segment(account)),
                params.into(),
            )
            .await
    }

    /// With Connect, you can unreject accounts that you have previously rejected.
    ///
    /// `POST /v1/accounts/{account}/unreject`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn unreject(&self, account: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/accounts/{}/unreject", segment(account)),
                params.into(),
            )
            .await
    }
}
