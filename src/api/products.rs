// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

use crate::client::Stripe;
use crate::client::segment;
use crate::error::Result;
use crate::object::List;
use crate::object::Object;
use crate::params::Params;
use laravel::http::Method;

/// The operations under `/v1/products`.
pub struct Products<'a>(pub(crate) &'a Stripe);

impl Products<'_> {
    /// Returns a list of your products.
    ///
    /// `GET /v1/products`
    ///
    /// Parameters: `active`, `created`, `ending_before`, `expand`, `ids`, `limit`, `shippable`, `starting_after`, `type`, `url`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/products", params).await
    }

    /// Creates a new product object.
    ///
    /// `POST /v1/products`
    ///
    /// Required: `name`.
    ///
    /// Parameters: `active`, `default_price_data`, `description`, `expand`, `id`, `images`, `marketing_features`, `metadata`, `package_dimensions`, `shippable`, `statement_descriptor`, `tax_code`, `tax_details`, `type`, and 2 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create(&self, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(Method::POST, "/v1/products", params.into())
            .await
    }

    /// Search for products you’ve previously created using Stripe’s Search Query Language.
    ///
    /// `GET /v1/products/search`
    ///
    /// Required: `query`.
    ///
    /// Parameters: `expand`, `limit`, `page`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn search(&self, params: impl Into<Params>) -> Result<List> {
        self.0.list("/v1/products/search", params).await
    }

    /// Delete a product.
    ///
    /// `DELETE /v1/products/{id}`
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn delete(&self, id: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::DELETE,
                &format!("/v1/products/{}", segment(id)),
                params.into(),
            )
            .await
    }

    /// Retrieves the details of an existing product.
    ///
    /// `GET /v1/products/{id}`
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
                &format!("/v1/products/{}", segment(id)),
                params.into(),
            )
            .await
    }

    /// Updates the specific product by setting the values of the parameters passed.
    ///
    /// `POST /v1/products/{id}`
    ///
    /// Parameters: `active`, `default_price`, `description`, `expand`, `images`, `marketing_features`, `metadata`, `name`, `package_dimensions`, `shippable`, `statement_descriptor`, `tax_code`, `tax_details`, `unit_label`, and 1 more.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn update(&self, id: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/products/{}", segment(id)),
                params.into(),
            )
            .await
    }

    /// Retrieve a list of features for a product
    ///
    /// `GET /v1/products/{product}/features`
    ///
    /// Parameters: `ending_before`, `expand`, `limit`, `starting_after`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn list_features(&self, product: &str, params: impl Into<Params>) -> Result<List> {
        self.0
            .list(
                &format!("/v1/products/{}/features", segment(product)),
                params,
            )
            .await
    }

    /// Creates a product_feature, which represents a feature attachment to a product
    ///
    /// `POST /v1/products/{product}/features`
    ///
    /// Required: `entitlement_feature`.
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn create_feature(&self, product: &str, params: impl Into<Params>) -> Result<Object> {
        self.0
            .object(
                Method::POST,
                &format!("/v1/products/{}/features", segment(product)),
                params.into(),
            )
            .await
    }

    /// Deletes the feature attachment to a product
    ///
    /// `DELETE /v1/products/{product}/features/{id}`
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn delete_feature(
        &self,
        product: &str,
        id: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::DELETE,
                &format!("/v1/products/{}/features/{}", segment(product), segment(id)),
                params.into(),
            )
            .await
    }

    /// Retrieves a product_feature, which represents a feature attachment to a product
    ///
    /// `GET /v1/products/{product}/features/{id}`
    ///
    /// Parameters: `expand`.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn retrieve_feature(
        &self,
        product: &str,
        id: &str,
        params: impl Into<Params>,
    ) -> Result<Object> {
        self.0
            .object(
                Method::GET,
                &format!("/v1/products/{}/features/{}", segment(product), segment(id)),
                params.into(),
            )
            .await
    }
}
