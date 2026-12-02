use std::ops::Index;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::client::Stripe;
use crate::error::{Error, Result};
use crate::params::Params;

/// Something Stripe answered with: a customer, a payment intent, an invoice.
///
/// Stripe's objects have hundreds of fields that differ by API version and by what you ask to
/// expand, so an object is read by the names Stripe documents, with dots for what is nested:
///
/// ```
/// use serde_json::json;
/// use stripe::Object;
///
/// let intent = Object::from(json!({
///     "id": "pi_1", "object": "payment_intent", "amount": 2000, "status": "succeeded",
///     "metadata": { "order": "7" },
///     "latest_charge": { "id": "ch_1", "paid": true },
/// }));
///
/// assert_eq!(intent.id(), "pi_1");
/// assert_eq!(intent.str("status"), Some("succeeded"));
/// assert_eq!(intent.i64("amount"), Some(2000));
/// assert_eq!(intent.str("metadata.order"), Some("7"));
/// assert_eq!(intent.bool("latest_charge.paid"), Some(true));
/// ```
///
/// To read it as a type of your own, with the fields you care about, use [`Object::to`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Object(Value);

static NULL: Value = Value::Null;

impl Object {
    /// The object's ID, such as `cus_…`. Empty for the few objects that have none.
    pub fn id(&self) -> &str {
        self.str("id").unwrap_or_default()
    }

    /// What the object is, such as `customer` or `payment_intent`.
    pub fn kind(&self) -> &str {
        self.str("object").unwrap_or_default()
    }

    /// Whether Stripe says the object was deleted.
    pub fn is_deleted(&self) -> bool {
        self.bool("deleted").unwrap_or(false)
    }

    /// The value at a path, such as `metadata.order` or `lines.data.0.amount`.
    pub fn get(&self, path: &str) -> Option<&Value> {
        path.split('.')
            .try_fold(&self.0, |value, part| match value {
                Value::Object(map) => map.get(part),
                Value::Array(items) => items.get(part.parse::<usize>().ok()?),
                _ => None,
            })
    }

    /// The text at a path.
    pub fn str(&self, path: &str) -> Option<&str> {
        self.get(path)?.as_str()
    }

    /// The whole number at a path. Amounts are in the currency's smallest unit: `2000` is
    /// CHF 20.00.
    pub fn i64(&self, path: &str) -> Option<i64> {
        self.get(path)?.as_i64()
    }

    /// The number at a path.
    pub fn f64(&self, path: &str) -> Option<f64> {
        self.get(path)?.as_f64()
    }

    /// The yes or no at a path.
    pub fn bool(&self, path: &str) -> Option<bool> {
        self.get(path)?.as_bool()
    }

    /// The object at a path: an expanded `customer`, or a nested one such as `card`.
    pub fn object(&self, path: &str) -> Option<Self> {
        self.get(path)
            .filter(|value| value.is_object())
            .cloned()
            .map(Self)
    }

    /// The objects at a path, whether Stripe sends them as a plain list or as a list object
    /// with `data`, such as an invoice's `lines`.
    pub fn list(&self, path: &str) -> Vec<Self> {
        let items = match self.get(path) {
            Some(Value::Array(items)) => items.as_slice(),
            Some(Value::Object(map)) => map
                .get("data")
                .and_then(Value::as_array)
                .map_or(&[][..], Vec::as_slice),
            _ => &[],
        };

        items.iter().cloned().map(Self).collect()
    }

    /// The object as a type of your own.
    ///
    /// ```
    /// # use serde_json::json;
    /// #[derive(serde::Deserialize)]
    /// struct Customer {
    ///     id: String,
    ///     email: Option<String>,
    /// }
    ///
    /// let object = stripe::Object::from(json!({ "id": "cus_1", "email": "anna@example.com", "balance": 0 }));
    /// let customer: Customer = object.to().unwrap();
    ///
    /// assert_eq!(customer.email.as_deref(), Some("anna@example.com"));
    /// ```
    ///
    /// # Errors
    ///
    /// Fails when the object doesn't fit the type.
    pub fn to<T: DeserializeOwned>(&self) -> Result<T> {
        T::deserialize(&self.0).map_err(|source| Error::Decode {
            request: format!("a {}", self.kind()),
            source,
        })
    }

    /// The JSON Stripe sent.
    pub fn as_value(&self) -> &Value {
        &self.0
    }

    /// The JSON Stripe sent.
    pub fn into_value(self) -> Value {
        self.0
    }
}

impl From<Value> for Object {
    fn from(value: Value) -> Self {
        Self(value)
    }
}

impl Index<&str> for Object {
    type Output = Value;

    /// The value of a field, or `null` when there is none.
    fn index(&self, field: &str) -> &Value {
        self.0.get(field).unwrap_or(&NULL)
    }
}

/// One page of a list, or of a search.
#[derive(Debug, Clone, PartialEq)]
pub struct List {
    /// The objects on this page.
    pub data: Vec<Object>,
    /// Whether there are more after these.
    pub has_more: bool,
    /// A search's marker for its next page.
    pub next_page: Option<String>,
    /// The total, when a search was asked for it.
    pub total_count: Option<u64>,
    pub(crate) path: String,
    pub(crate) params: Params,
}

impl List {
    pub(crate) fn read(answer: Value, path: &str, params: Params) -> Self {
        let object = Object(answer);

        Self {
            data: object.list("data"),
            has_more: object.bool("has_more").unwrap_or(false),
            next_page: object.str("next_page").map(ToOwned::to_owned),
            total_count: object.get("total_count").and_then(Value::as_u64),
            path: path.to_owned(),
            params,
        }
    }

    /// The page after this one, or `None` when this was the last.
    ///
    /// # Errors
    ///
    /// Fails as the request that listed fails.
    pub async fn next(&self, stripe: &Stripe) -> Result<Option<Self>> {
        if !self.has_more {
            return Ok(None);
        }
        let params = match (&self.next_page, self.data.last()) {
            (Some(page), _) => self.params.clone().set("page", page),
            (None, Some(last)) if !last.id().is_empty() => {
                self.params.clone().set("starting_after", last.id())
            }
            _ => return Ok(None),
        };

        stripe.list(&self.path, params).await.map(Some)
    }

    /// Every object from this page on, however many pages that takes. On an account with a
    /// million customers, that is a million customers: filter the list, or page yourself with
    /// [`List::next`].
    ///
    /// # Errors
    ///
    /// Fails as the request that listed fails.
    pub async fn all(self, stripe: &Stripe) -> Result<Vec<Object>> {
        let mut page = self;
        let mut every = Vec::new();

        loop {
            let next = page.next(stripe).await?;
            every.append(&mut page.data);
            match next {
                Some(next) => page = next,
                None => return Ok(every),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn lists_are_read_in_both_of_stripes_shapes() {
        let invoice = Object::from(json!({
            "lines": { "object": "list", "data": [{ "id": "il_1" }, { "id": "il_2" }] },
            "default_tax_rates": [{ "id": "txr_1" }],
            "customer": "cus_1",
        }));

        assert_eq!(invoice.list("lines").len(), 2);
        assert_eq!(invoice.list("default_tax_rates")[0].id(), "txr_1");
        assert!(invoice.list("customer").is_empty());
        assert_eq!(invoice.str("lines.data.1.id"), Some("il_2"));
        assert_eq!(invoice.object("customer"), None);
        assert_eq!(invoice["customer"], "cus_1");
        assert!(invoice["nothing"].is_null());
    }
}
