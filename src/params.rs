use serde::Serialize;
use serde_json::Value;

/// What a request carries, in the form Stripe reads: `metadata[order]=7`, `items[0][price]=…`.
///
/// Anything that serializes to a JSON object becomes parameters, so the usual way to write them
/// is `json!`:
///
/// ```
/// use serde_json::json;
/// use stripe::Params;
///
/// let params = Params::from(json!({
///     "amount": 2000,
///     "currency": "chf",
///     "metadata": { "order": "7" },
///     "expand": ["customer"],
/// }));
///
/// assert_eq!(params.pairs()[2], ("metadata[order]".to_owned(), "7".to_owned()));
/// assert_eq!(params.pairs()[3], ("expand[0]".to_owned(), "customer".to_owned()));
/// ```
///
/// Where a method takes parameters and you have none, pass `()`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Params(Vec<(String, String)>);

impl Params {
    /// No parameters.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a parameter. A nested value is written out as Stripe expects it, and setting a name
    /// again replaces what was there.
    ///
    /// ```
    /// use stripe::Params;
    ///
    /// let params = Params::new().set("limit", 10).set("created", serde_json::json!({ "gte": 1700000000 }));
    ///
    /// assert_eq!(params.pairs(), [("limit".into(), "10".into()), ("created[gte]".into(), "1700000000".into())]);
    /// ```
    #[must_use]
    pub fn set(mut self, name: &str, value: impl Serialize) -> Self {
        let nested = format!("{name}[");
        self.0
            .retain(|(existing, _)| existing != name && !existing.starts_with(&nested));
        flatten(
            name.to_owned(),
            &serde_json::to_value(value).unwrap_or(Value::Null),
            &mut self.0,
        );
        self
    }

    /// Asks Stripe to answer with a related object in full instead of its ID, such as
    /// `customer` or `data.customer` on a list.
    #[must_use]
    pub fn expand(mut self, field: &str) -> Self {
        let already = self
            .0
            .iter()
            .filter(|(name, _)| name.starts_with("expand["))
            .count();
        self.0
            .push((format!("expand[{already}]"), field.to_owned()));
        self
    }

    /// The parameters as Stripe receives them.
    pub fn pairs(&self) -> &[(String, String)] {
        &self.0
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(crate) fn has(&self, name: &str) -> bool {
        self.0.iter().any(|(existing, _)| existing == name)
    }
}

fn flatten(name: String, value: &Value, pairs: &mut Vec<(String, String)>) {
    match value {
        Value::Object(map) => {
            for (key, value) in map {
                flatten(
                    if name.is_empty() {
                        key.clone()
                    } else {
                        format!("{name}[{key}]")
                    },
                    value,
                    pairs,
                );
            }
        }
        // An empty list is sent as an empty value, which is how Stripe is told to empty one.
        Value::Array(items) if items.is_empty() => pairs.push((name, String::new())),
        Value::Array(items) => {
            for (index, value) in items.iter().enumerate() {
                flatten(format!("{name}[{index}]"), value, pairs);
            }
        }
        // An empty value unsets a field.
        Value::Null => pairs.push((name, String::new())),
        Value::String(text) => pairs.push((name, text.clone())),
        other => pairs.push((name, other.to_string())),
    }
}

impl From<()> for Params {
    fn from((): ()) -> Self {
        Self::default()
    }
}

impl From<Value> for Params {
    fn from(value: Value) -> Self {
        Self::from(&value)
    }
}

impl From<&Value> for Params {
    fn from(value: &Value) -> Self {
        let mut pairs = Vec::new();
        if value.is_object() {
            flatten(String::new(), value, &mut pairs);
        }

        Self(pairs)
    }
}

impl From<&Params> for Params {
    fn from(params: &Params) -> Self {
        params.clone()
    }
}

impl<K: Into<String>, V: Into<String>> From<Vec<(K, V)>> for Params {
    fn from(pairs: Vec<(K, V)>) -> Self {
        Self(
            pairs
                .into_iter()
                .map(|(name, value)| (name.into(), value.into()))
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn written(params: &Params) -> Vec<String> {
        params
            .pairs()
            .iter()
            .map(|(name, value)| format!("{name}={value}"))
            .collect()
    }

    #[test]
    fn nested_values_are_written_as_stripe_reads_them() {
        let params = Params::from(json!({
            "line_items": [{ "price": "price_1", "quantity": 2 }],
            "automatic_tax": { "enabled": true },
            "description": null,
            "default_tax_rates": [],
        }));

        assert_eq!(
            written(&params),
            [
                "line_items[0][price]=price_1",
                "line_items[0][quantity]=2",
                "automatic_tax[enabled]=true",
                "description=",
                "default_tax_rates=",
            ]
        );
    }

    #[test]
    fn setting_again_replaces_and_expanding_adds() {
        let params = Params::new()
            .set("metadata", json!({ "a": "1", "b": "2" }))
            .set("metadata", json!({ "c": "3" }))
            .expand("customer")
            .expand("invoice");

        assert_eq!(
            written(&params),
            ["metadata[c]=3", "expand[0]=customer", "expand[1]=invoice"]
        );
    }

    #[test]
    fn what_is_no_object_is_no_parameters() {
        assert!(Params::from(json!("text")).is_empty());
        assert!(Params::from(()).is_empty());
        assert_eq!(written(&Params::from(vec![("limit", "3")])), ["limit=3"]);
    }
}
