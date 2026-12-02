// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/customers`.
pub struct Customers<'a>(pub(crate) &'a Stripe);

impl Customers<'_> {
    /// Returns a list of your customers.
    ///
    /// `GET /v1/customers`
    ///
    /// Parameters: `created`, `email`, `ending_before`, `expand`, `limit`, `starting_after`, `test_clock`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/customers", params).await
    }

    /// Creates a new customer object.
    ///
    /// `POST /v1/customers`
    ///
    /// Parameters: `address`, `balance`, `business_name`, `cash_balance`, `description`, `email`, `expand`, `individual_name`, `invoice_prefix`, `invoice_settings`, `metadata`, `name`, `next_invoice_sequence`, `payment_method`, and 9 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/customers", params.into())
            .await
    }

    /// Search for customers you’ve previously created using Stripe’s Search Query Language.
    ///
    /// `GET /v1/customers/search`
    ///
    /// Required: `query`.
    ///
    /// Parameters: `expand`, `limit`, `page`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn search(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/customers/search", params).await
    }

    /// Permanently deletes a customer.
    ///
    /// `DELETE /v1/customers/{customer}`
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn delete(&self, customer: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::DELETE,
                &format!("/v1/customers/{}", segment(customer)),
                params.into(),
            )
            .await
    }

    /// Retrieves a Customer object.
    ///
    /// `GET /v1/customers/{customer}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve(&self, customer: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/customers/{}", segment(customer)),
                params.into(),
            )
            .await
    }

    /// Updates the specified customer by setting the values of the parameters passed.
    ///
    /// `POST /v1/customers/{customer}`
    ///
    /// Parameters: `address`, `balance`, `business_name`, `cash_balance`, `default_source`, `description`, `email`, `expand`, `individual_name`, `invoice_prefix`, `invoice_settings`, `metadata`, `name`, `next_invoice_sequence`, and 7 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, customer: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/customers/{}", segment(customer)),
                params.into(),
            )
            .await
    }

    /// Returns a list of transactions that updated the customer’s balances.
    ///
    /// `GET /v1/customers/{customer}/balance_transactions`
    ///
    /// Parameters: `created`, `ending_before`, `expand`, `invoice`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list_balance_transactions(
        &self,
        customer: &str,
        params: impl Into<Params>,
    ) -> Result<List> {
        self.0
            .list(
                &format!("/v1/customers/{}/balance_transactions", segment(customer)),
                params,
            )
            .await
    }

    /// Creates an immutable transaction that updates the customer’s credit balance.
    ///
    /// `POST /v1/customers/{customer}/balance_transactions`
    ///
    /// Required: `amount`, `currency`.
    ///
    /// Parameters: `description`, `expand`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create_balance_transaction(
        &self,
        customer: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/customers/{}/balance_transactions", segment(customer)),
                params.into(),
            )
            .await
    }

    /// Retrieves a specific customer balance transaction that updated the customer’s balances.
    ///
    /// `GET /v1/customers/{customer}/balance_transactions/{transaction}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve_balance_transaction(
        &self,
        customer: &str,
        transaction: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!(
                    "/v1/customers/{}/balance_transactions/{}",
                    segment(customer),
                    segment(transaction)
                ),
                params.into(),
            )
            .await
    }

    /// Most credit balance transaction fields are immutable, but you may update its description and metadata.
    ///
    /// `POST /v1/customers/{customer}/balance_transactions/{transaction}`
    ///
    /// Parameters: `description`, `expand`, `metadata`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update_balance_transaction(
        &self,
        customer: &str,
        transaction: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/customers/{}/balance_transactions/{}",
                    segment(customer),
                    segment(transaction)
                ),
                params.into(),
            )
            .await
    }

    /// Retrieves a customer’s cash balance.
    ///
    /// `GET /v1/customers/{customer}/cash_balance`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve_cash_balance(
        &self,
        customer: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/customers/{}/cash_balance", segment(customer)),
                params.into(),
            )
            .await
    }

    /// Changes the settings on a customer’s cash balance.
    ///
    /// `POST /v1/customers/{customer}/cash_balance`
    ///
    /// Parameters: `expand`, `settings`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update_cash_balance(
        &self,
        customer: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/customers/{}/cash_balance", segment(customer)),
                params.into(),
            )
            .await
    }

    /// Returns a list of transactions that modified the customer’s cash balance.
    ///
    /// `GET /v1/customers/{customer}/cash_balance_transactions`
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list_cash_balance_transactions(
        &self,
        customer: &str,
        params: impl Into<Params>,
    ) -> Result<List> {
        self.0
            .list(
                &format!(
                    "/v1/customers/{}/cash_balance_transactions",
                    segment(customer)
                ),
                params,
            )
            .await
    }

    /// Retrieves a specific cash balance transaction, which updated the customer’s cash balance.
    ///
    /// `GET /v1/customers/{customer}/cash_balance_transactions/{transaction}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve_cash_balance_transaction(
        &self,
        customer: &str,
        transaction: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!(
                    "/v1/customers/{}/cash_balance_transactions/{}",
                    segment(customer),
                    segment(transaction)
                ),
                params.into(),
            )
            .await
    }

    /// Removes the currently applied discount on a customer.
    ///
    /// `DELETE /v1/customers/{customer}/discount`
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn delete_discount(
        &self,
        customer: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::DELETE,
                &format!("/v1/customers/{}/discount", segment(customer)),
                params.into(),
            )
            .await
    }

    /// Retrieve funding instructions for a customer cash balance.
    ///
    /// `POST /v1/customers/{customer}/funding_instructions`
    ///
    /// Required: `bank_transfer`, `currency`, `funding_type`.
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create_funding_instructions(
        &self,
        customer: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/customers/{}/funding_instructions", segment(customer)),
                params.into(),
            )
            .await
    }

    /// Returns a list of PaymentMethods for a given Customer
    ///
    /// `GET /v1/customers/{customer}/payment_methods`
    ///
    /// Parameters: `allow_redisplay`, `ending_before`, `expand`, `limit`, `starting_after`, `type`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list_payment_methods(
        &self,
        customer: &str,
        params: impl Into<Params>,
    ) -> Result<List> {
        self.0
            .list(
                &format!("/v1/customers/{}/payment_methods", segment(customer)),
                params,
            )
            .await
    }

    /// Retrieves a PaymentMethod object for a given Customer.
    ///
    /// `GET /v1/customers/{customer}/payment_methods/{payment_method}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve_payment_method(
        &self,
        customer: &str,
        payment_method: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!(
                    "/v1/customers/{}/payment_methods/{}",
                    segment(customer),
                    segment(payment_method)
                ),
                params.into(),
            )
            .await
    }

    /// List sources for a specified customer.
    ///
    /// `GET /v1/customers/{customer}/sources`
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `object`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list_sources(&self, customer: &str, params: impl Into<Params>) -> Result<List> {
        self.0
            .list(
                &format!("/v1/customers/{}/sources", segment(customer)),
                params,
            )
            .await
    }

    /// When you create a new credit card, you must specify a customer or recipient on which to create it.
    ///
    /// `POST /v1/customers/{customer}/sources`
    ///
    /// Required: `source`.
    ///
    /// Parameters: `expand`, `metadata`, `validate`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create_source(&self, customer: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/customers/{}/sources", segment(customer)),
                params.into(),
            )
            .await
    }

    /// Delete a specified source for a given customer.
    ///
    /// `DELETE /v1/customers/{customer}/sources/{id}`
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn delete_source(
        &self,
        customer: &str,
        id: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::DELETE,
                &format!(
                    "/v1/customers/{}/sources/{}",
                    segment(customer),
                    segment(id)
                ),
                params.into(),
            )
            .await
    }

    /// Retrieve a specified source for a given customer.
    ///
    /// `GET /v1/customers/{customer}/sources/{id}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve_source(
        &self,
        customer: &str,
        id: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!(
                    "/v1/customers/{}/sources/{}",
                    segment(customer),
                    segment(id)
                ),
                params.into(),
            )
            .await
    }

    /// Update a specified source for a given customer.
    ///
    /// `POST /v1/customers/{customer}/sources/{id}`
    ///
    /// Parameters: `account_holder_name`, `account_holder_type`, `address_city`, `address_country`, `address_line1`, `address_line2`, `address_state`, `address_zip`, `exp_month`, `exp_year`, `expand`, `metadata`, `name`, `owner`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update_source(
        &self,
        customer: &str,
        id: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/customers/{}/sources/{}",
                    segment(customer),
                    segment(id)
                ),
                params.into(),
            )
            .await
    }

    /// Verify a specified bank account for a given customer.
    ///
    /// `POST /v1/customers/{customer}/sources/{id}/verify`
    ///
    /// Parameters: `amounts`, `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn verify_source(
        &self,
        customer: &str,
        id: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!(
                    "/v1/customers/{}/sources/{}/verify",
                    segment(customer),
                    segment(id)
                ),
                params.into(),
            )
            .await
    }

    /// Returns a list of tax IDs for a customer.
    ///
    /// `GET /v1/customers/{customer}/tax_ids`
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list_tax_ids(&self, customer: &str, params: impl Into<Params>) -> Result<List> {
        self.0
            .list(
                &format!("/v1/customers/{}/tax_ids", segment(customer)),
                params,
            )
            .await
    }

    /// Creates a new tax_id object for a customer.
    ///
    /// `POST /v1/customers/{customer}/tax_ids`
    ///
    /// Required: `type`, `value`.
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create_tax_id(&self, customer: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/customers/{}/tax_ids", segment(customer)),
                params.into(),
            )
            .await
    }

    /// Deletes an existing tax_id object.
    ///
    /// `DELETE /v1/customers/{customer}/tax_ids/{id}`
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn delete_tax_id(
        &self,
        customer: &str,
        id: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::DELETE,
                &format!(
                    "/v1/customers/{}/tax_ids/{}",
                    segment(customer),
                    segment(id)
                ),
                params.into(),
            )
            .await
    }

    /// Retrieves the tax_id object with the given identifier.
    ///
    /// `GET /v1/customers/{customer}/tax_ids/{id}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve_tax_id(
        &self,
        customer: &str,
        id: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!(
                    "/v1/customers/{}/tax_ids/{}",
                    segment(customer),
                    segment(id)
                ),
                params.into(),
            )
            .await
    }
}
