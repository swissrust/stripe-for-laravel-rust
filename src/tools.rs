//! What AI agents can do with Stripe, through the application's MCP server. Only with
//! `STRIPE_MCP=true`.

use mcp::Tool;
use serde_json::{Value, json};

use crate::api::{OPERATIONS, Operation};
use crate::config::StripeConfig;
use crate::params::Params;

/// How many results a list is cut to when the agent names no limit.
const DEFAULT_LIMIT: u64 = 20;

pub(crate) fn register() {
    mcp::register(
        Tool::new(
            "stripe_operations",
            "Finds operations of the Stripe API (customers, payment intents, charges, refunds, subscriptions, \
             invoices, products, prices, payouts, Connect accounts, and the rest). Use it first, to learn the path \
             to pass to stripe_get or stripe_write.",
        )
        .optional_text("search", "Words to look for in the operation's name, path, and description, such as `refund create`.")
        .requires("stripe.read")
        .handle(|arguments| async move { Ok(operations(arguments["search"].as_str().unwrap_or_default())) }),
    );

    mcp::register(
        Tool::new(
            "stripe_get",
            "Reads from Stripe: sends a GET request to one of its API's paths, such as `/v1/customers`, \
             `/v1/payment_intents/pi_123`, or `/v1/customers/search`. Lists are cut to 20 results unless `limit` \
             is in the parameters; page with `starting_after`. Amounts are in the currency's smallest unit.",
        )
        .text("path", "The path, with its IDs filled in, such as `/v1/invoices/in_123`.")
        .argument(
            "params",
            json!({ "type": "object", "description": "Parameters, such as `{\"customer\": \"cus_123\", \"limit\": 50, \"expand\": [\"data.customer\"]}`." }),
            false,
        )
        .requires("stripe.read")
        .handle(|arguments| async move {
            let path = arguments["path"].as_str().unwrap_or_default();
            let operation = known("GET", path)?;
            let mut params = Params::from(&arguments["params"]);
            if lists(operation) && !params.has("limit") {
                params = params.set("limit", DEFAULT_LIMIT);
            }

            let stripe = crate::client().await.map_err(|error| error.to_string())?;
            stripe.get(path, params).await.map(|object| object.into_value()).map_err(|error| error.to_string())
        }),
    );

    mcp::register(
        Tool::new(
            "stripe_write",
            "Changes something in Stripe: sends a POST or DELETE request to one of its API's paths. This creates, \
             changes, and deletes real things, and with a live key moves real money: refunds, charges, payouts. Say \
             what you are about to do before you do it. In live mode it only works when the application allows it.",
        )
        .writes()
        .text("method", "`POST` or `DELETE`.")
        .text("path", "The path, with its IDs filled in, such as `/v1/refunds`.")
        .argument("params", json!({ "type": "object", "description": "Parameters, under the names Stripe documents." }), false)
        .optional_text("idempotency_key", "A key that makes sending the same change twice do it once.")
        .requires("stripe.write")
        .handle(|arguments| async move {
            let method = arguments["method"].as_str().unwrap_or_default().to_ascii_uppercase();
            let path = arguments["path"].as_str().unwrap_or_default();
            if !matches!(method.as_str(), "POST" | "DELETE") {
                return Err("The method must be POST or DELETE.".to_owned());
            }
            known(&method, path)?;

            let mut stripe = crate::client().await.map_err(|error| error.to_string())?;
            if stripe.is_live() && !laravel::config::config().section::<StripeConfig>().mcp_live_writes {
                return Err("The key is a live key, and changing a live account isn't allowed here. It takes \
                            STRIPE_MCP_LIVE_WRITES=true, which is the application owner's decision."
                    .to_owned());
            }
            if let Some(key) = arguments["idempotency_key"].as_str().filter(|key| !key.is_empty()) {
                stripe = stripe.idempotent(key);
            }

            let params = Params::from(&arguments["params"]);
            let answer = match method.as_str() {
                "POST" => stripe.post(path, params).await,
                _ => stripe.delete(path, params).await,
            };

            answer.map(|object| object.into_value()).map_err(|error| error.to_string())
        }),
    );
}

fn operations(search: &str) -> Value {
    let words: Vec<String> = search.split_whitespace().map(str::to_lowercase).collect();
    let found: Vec<Value> = OPERATIONS
        .iter()
        .filter(|operation| {
            let text = format!("{} {} {} {}", operation.method, operation.path, operation.call, operation.summary).to_lowercase();
            words.iter().all(|word| text.contains(word))
        })
        .take(40)
        .map(|operation| json!({ "method": operation.method, "path": operation.path, "summary": operation.summary }))
        .collect();

    json!({ "operations": found, "total": OPERATIONS.len() })
}

fn lists(operation: &Operation) -> bool {
    operation.call.contains("().list") || operation.call.ends_with("().search")
}

/// The documented operation a method and a path are, so an agent can't reach anything else on
/// Stripe's host. Each ID must be one plain segment.
fn known(method: &str, path: &str) -> Result<&'static Operation, String> {
    let asked: Vec<&str> = path.split('/').collect();
    let plain = |segment: &str| {
        !segment.is_empty()
            && segment
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'))
    };

    OPERATIONS
        .iter()
        // Files are on another host, and uploading isn't something an agent does through here.
        .filter(|operation| operation.method == method)
        .filter(|operation| !operation.path.ends_with("/pdf") && !(method == "POST" && operation.path == "/v1/files"))
        .find(|operation| {
            let documented: Vec<&str> = operation.path.split('/').collect();
            documented.len() == asked.len()
                && documented.iter().zip(&asked).all(|(documented, asked)| {
                    if documented.starts_with('{') { plain(asked) && *asked != ".." && *asked != "." } else { documented == asked }
                })
        })
        .ok_or_else(|| format!("`{method} {path}` isn't an operation of Stripe's API. Find one with stripe_operations."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_documented_operations_are_known() {
        assert!(known("GET", "/v1/customers").is_ok());
        assert!(known("GET", "/v1/customers/cus_123").is_ok());
        assert!(known("POST", "/v1/refunds").is_ok());
        assert!(known("DELETE", "/v1/customers/cus_123").is_ok());
        assert!(known("GET", "/v1/files").is_ok());

        assert!(known("GET", "/v1/customers/{customer}").is_err());
        assert!(known("GET", "/v1/customers/../charges").is_err());
        assert!(known("GET", "/v1/customers/cus_1?expand=x").is_err());
        assert!(known("GET", "/v1/customers/").is_err());
        assert!(known("PUT", "/v1/customers").is_err());
        assert!(known("POST", "/v1/files").is_err());
        assert!(known("GET", "/v1/quotes/qt_1/pdf").is_err());
        assert!(known("GET", "/v2/anything").is_err());
    }

    #[test]
    fn operations_are_found_by_every_word() {
        let found = operations("refund create");
        let paths: Vec<&str> = found["operations"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|operation| operation["path"].as_str())
            .collect();

        assert!(paths.contains(&"/v1/refunds"));
        assert_eq!(found["total"], OPERATIONS.len());
    }
}
