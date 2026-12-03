---
name: stripe
description: Calls the Stripe API (payments, Checkout, customers, subscriptions, invoices, refunds, payouts, Connect) and verifies Stripe webhooks in a Laravel for Rust application, through the stripe-for-laravel-rust package (the `stripe` crate), which has a method for each of the 559 operations of Stripe's `/v1` API. Use when the user asks to take a payment, add a checkout or "pay" button, create a payment intent, charge or refund a customer, start, change, or cancel a subscription, open the billing portal, handle a Stripe webhook such as `checkout.session.completed` or `invoice.paid`, read anything from a Stripe account, set up `STRIPE_SECRET` or `STRIPE_WEBHOOK_SECRET`, or handle a declined card or another Stripe error.
---

# Stripe

Reach for the `stripe` crate for every call to Stripe and every webhook from it. Never build requests to `api.stripe.com` with the HTTP client, never check a webhook's signature yourself, and never add another Stripe crate: the package sets the idempotency key, retries, pins the API version, and keeps the key out of logs.

It is not the right tool for these:

- Stripe's objects as typed structs: there are none. Answers are read by Stripe's field names, or into a struct of your own with `.to()`.
- Keeping subscriptions or customers in the database: the package has no models and no migrations. Store Stripe's IDs in your own models.
- The card form in the browser: that is Stripe.js or Checkout. Never take or store card numbers yourself; keep Stripe's IDs.
- The `/v2` API: it isn't covered.

## Connecting

```rust
let stripe = stripe::client().await?;              // STRIPE_SECRET, with stripe::StripeServiceProvider registered
let for_shop = stripe.for_account("acct_1Qx");     // Connect: the same connection, acting for a connected account
```

- `laravel stripe:check` prints `Connected to Bergbahn AG in test mode, API version 2026-11-18.endive.`, or the reason it isn't, such as `STRIPE_SECRET isn't set.`
- Calls return `stripe::Result<T>`. In a handler that returns `laravel::Result`, `?` converts the error.
- Configuration: `STRIPE_SECRET` (a secret `sk_...` or restricted `rk_...` key; a publishable `pk_...` key is refused), `STRIPE_WEBHOOK_SECRET` (`whsec_...`; without it every webhook is refused), `STRIPE_MAX_RETRIES` (`2`), `STRIPE_ACCOUNT` (a connected account every request acts for), `STRIPE_MCP` (`false`). The README's "Configuration" section has the rest. Never put `STRIPE_SECRET` in code, logs, or anything sent to the browser: the browser gets the publishable key, from your own configuration.

## Finding the method

`stripe.<part>().<method>(ids.., params)`. The part is the path in snake case: `/v1/payment_intents` is `payment_intents()`, `/v1/checkout/sessions` is `checkout_sessions()`, `/v1/billing_portal/sessions` is `billing_portal_sessions()`.

- Methods are `list`, `create`, `retrieve`, `update`, `delete`, `search`, plus a part's own: `payment_intents().confirm`, `capture`, `cancel`; `subscriptions().cancel`; `invoices().finalize_invoice`, `pay`, `send_invoice`, `void_invoice`; `customers().list_payment_methods`.
- IDs in the path are `&str` arguments, in order. The last argument is always the parameters: `json!({..})`, `()` for none, or `stripe::Params::new().set("limit", 10).expand("customer")`. Don't leave it out.
- `docs/operations.md` of the package and `stripe::api::OPERATIONS` (`method`, `path`, `call`, `summary`) list every method. Each method's doc comment in `src/api/<part>.rs` names its required and optional parameters.
- Parameter and field names are exactly those of Stripe's API reference. They are not checked when compiling: a wrong parameter is an error from Stripe, a wrong field reads as `None`.

## Taking a payment

```rust
use serde_json::json;

// Order 7: two day passes at CHF 49.00, paid on Stripe's page.
let session = stripe
    .checkout_sessions()
    .create(json!({
        "mode": "payment",
        "line_items": [{ "quantity": 2, "price_data": { "currency": "chf", "unit_amount": 4900, "product_data": { "name": "Day pass" } } }],
        "client_reference_id": "7",
        "success_url": "https://example.com/orders/7/thanks",
    }))
    .await?;
let url = session.str("url");   // Some("https://checkout.stripe.com/c/pay/cs_test_..."): redirect the customer there

let intent = stripe.payment_intents().create(json!({ "amount": 9800, "currency": "chf", "metadata": { "order": "7" } })).await?;
intent.str("client_secret");   // for Stripe.js in the browser
stripe.refunds().create(json!({ "payment_intent": "pi_3Qx", "amount": 4900 })).await?;
stripe.subscriptions().create(json!({ "customer": "cus_Qx", "items": [{ "price": "price_1Qx" }] })).await?;
stripe.subscriptions().cancel("sub_1Qx", ()).await?;
stripe.billing_portal_sessions().create(json!({ "customer": "cus_Qx", "return_url": "https://example.com/account" })).await?;
```

- Amounts are integers in the currency's smallest unit: `9800` is CHF 98.00. Never floats.
- When your own code may run twice (a queued job, a double click), give the key yourself: `stripe.idempotent(format!("order-{}-charge", order.id)).payment_intents().create(params).await?`. Without it, each call gets a new key, which only makes its own retries safe.
- Don't wrap calls in a retry of your own. The package retries what may work the next time (`STRIPE_MAX_RETRIES`, default `2`).

## Reading answers

```rust
let invoice = stripe.invoices().retrieve("in_1Qx", stripe::Params::new().expand("customer")).await?;
invoice.id();                      // "in_1Qx"
invoice.str("status");             // Some("paid")
invoice.i64("amount_due");         // Some(9800)
invoice.str("customer.email");     // dots for what is nested; here because `customer` was expanded
invoice.list("lines");             // Vec<Object>
invoice.object("customer");        // Option<Object>
invoice["metadata"]["order"].as_str();   // Some("7"). The index gives a serde_json::Value
let page = stripe.customers().list(json!({ "limit": 100, "email": "anna@example.com" })).await?;   // stripe::List
page.data.len();                   // data is a Vec<Object>
page.has_more;                     // bool
page.next(&stripe).await?;         // Option<List>
page.all(&stripe).await?;          // Vec<Object>, every page from this one on
```

Also `.bool(path)`, `.f64(path)`, `.get(path)`, `.kind()`, and `.to::<T>()` into a `serde::Deserialize` struct of your own. An `Object` is not a struct: `invoice.status` doesn't compile.

## Errors

```rust
match stripe.payment_intents().confirm("pi_3Qx", ()).await {
    Ok(intent) => { /* intent.str("status") is Some("succeeded") */ }
    Err(error) if error.is_card_error() => {
        let api = error.api().expect("an answer from Stripe");
        // api.message is "Your card has insufficient funds.": show it to the customer.
        // api.decline_code is Some("insufficient_funds").
    }
    Err(error) => return Err(error.into()),
}
```

Also `is_invalid_request()`, `is_not_found()`, `is_unauthorized()`, `is_forbidden()`, `is_rate_limited()`, `is_idempotency_error()`, `status()`, `code()` (`card_declined`, `resource_missing`). `error.api()` is `Option<&ApiError>` with `status`, `kind`, `code`, `decline_code`, `param`, `message`, `request_id`. Show only a card error's message to the customer; log the rest with the `request_id`.

## Webhooks

```rust
use laravel::prelude::*;

pub async fn store(request: Request) -> laravel::Result<&'static str> {
    let Ok(event) = stripe::webhook::event(&request) else {
        laravel::abort!(400);
    };
    match event.kind() {
        "checkout.session.completed" => {
            let session = event.object();                  // the Object it happened to
            session.str("client_reference_id");            // Some("7")
        }
        "customer.subscription.deleted" => { /* ... */ }
        _ => {}
    }
    Ok("")
}
```

- The route belongs in the `api` group, which has no CSRF protection: `routing.api(|route| { route.post("/stripe/webhook", store); })` is `/api/stripe/webhook`. In the `web` group Stripe's request has no CSRF token, and the framework answers it with `419` before the handler runs.
- Always go through `stripe::webhook::event`: it checks the signature against `STRIPE_WEBHOOK_SECRET` and refuses events older than five minutes. Don't parse the body yourself.
- Fulfil orders from the webhook, not from the page the customer returns to.
- Events arrive more than once and out of order. Keep handled `event.id()`s, or make handling one twice harmless.

## Testing

The package has no fake of its own. Fake the framework's HTTP client, so no request leaves the machine. Never call a live account from tests.

```rust
use laravel::http::client;
use serde_json::json;

let http = client::fake().with("api.stripe.com/v1/checkout/sessions", json!({ "id": "cs_1", "url": "https://checkout.stripe.com/c/pay/cs_1" }));
// ... run the code ...
http.assert_sent(|request| request.data()["client_reference_id"] == "7" && request.data()["line_items[0][quantity]"] == "2");
```

- Parameters are form fields: numbers are text, nested names are written out (`metadata[order]`).
- A declined card: `client::response().status(402).body(json!({ "error": { "type": "card_error", "code": "card_declined", "message": "Your card was declined." } }).to_string())`.
- A webhook, with `STRIPE_WEBHOOK_SECRET=whsec_test` in the test's environment:

```rust
let payload = br#"{"id":"evt_1","type":"checkout.session.completed","data":{"object":{"id":"cs_1","client_reference_id":"7"}}}"#;
app.post("/api/stripe/webhook")
    .header("stripe-signature", stripe::webhook::sign(payload, "whsec_test"))
    .header("content-type", "application/json")
    .body(payload.to_vec())
    .await
    .assert_ok();
```

## MCP tools

With `mcp::McpServiceProvider` registered and `STRIPE_MCP=true`:

| Tool | Arguments | |
| --- | --- | --- |
| `stripe_operations` | `search` (words, all must match) | `operations`, 40 at most, each with `method`, `path`, and `summary`, and `total`, the number of operations there are |
| `stripe_get` | `path` (IDs filled in, such as `/v1/customers/cus_123`), `params` (an object) | Any documented `GET`. Stripe's object as it is. Lists are cut to 20 unless `params` has `limit` |
| `stripe_write` | `method` (`POST` or `DELETE`), `path`, `params`, `idempotency_key` | Stripe's object as it is. Only offered with `MCP_ALLOW_WRITES=true`; on a live key only with `STRIPE_MCP_LIVE_WRITES=true` |

A path that isn't a documented operation is refused, and so are file uploads and PDFs. An error of Stripe comes back as the tool's error, such as `Stripe answered GET /v1/customers/cus_x with status 404: No such customer: 'cus_x'`. A caller with a token of its own needs the ability `stripe.read` for the first two and `stripe.write` for the third. The tools are for looking at the account while you work, not for the application's own code.
