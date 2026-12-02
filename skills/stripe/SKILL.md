---
name: stripe
description: Works with the Stripe API (payments, customers, subscriptions, invoices, Checkout, refunds, Connect, webhooks) in a Laravel for Rust application, through the stripe-for-laravel-rust package. Use when taking payments, handling Stripe webhooks, reading or changing anything in a Stripe account, or handling Stripe's errors.
---

# Stripe

The `stripe` crate has a method for every operation of Stripe's `/v1` API. Never build requests to `api.stripe.com` by hand, and never use another Stripe crate alongside it.

## Finding the method

- `stripe.<part>().<method>(..)`: the part is the path in snake case. `/v1/payment_intents` is `payment_intents()`, `/v1/checkout/sessions` is `checkout_sessions()`, `/v1/billing_portal/sessions` is `billing_portal_sessions()`.
- Methods are `list`, `create`, `retrieve`, `update`, `delete`, `search`, plus what a part has of its own (`payment_intents().confirm`, `.capture`, `.cancel`; `subscriptions().cancel`; `invoices().finalize_invoice`, `.pay`; `customers().list_payment_methods`).
- IDs in the path are `&str` arguments, in order. The last argument is always the parameters.
- `stripe::api::OPERATIONS` lists every method with its path; `docs/operations.md` in the package's repository is the same list. Each method's documentation names its required and optional parameters.
- Parameter and field names are exactly those in Stripe's API reference. Don't guess them.

## Connecting

```rust
let stripe = stripe::client().await?;                 // STRIPE_SECRET
let for_shop = stripe.for_account("acct_123");        // Connect
```

`stripe::Result<T>` is the package's own result. In a handler that returns `laravel::Result`, `?` converts it.

## Calling

```rust
use serde_json::json;

let intent = stripe
    .payment_intents()
    .create(json!({ "amount": 2000, "currency": "chf", "metadata": { "order": "7" } }))
    .await?;

let customer = stripe.customers().retrieve("cus_123", ()).await?;      // () for no parameters
let invoice = stripe.invoices().retrieve("in_123", stripe::Params::new().expand("customer")).await?;
```

- Amounts are integers in the smallest unit: `2000` is CHF 20.00. Never floats.
- Answers are `stripe::Object`: `.id()`, `.str("status")`, `.i64("amount")`, `.bool("paid")`, `.str("customer.email")` with dots for nesting, `.list("lines.data")`, `.object("customer")`, `.to::<T>()` into your own struct, `object["field"]` for the raw JSON.
- Lists are `stripe::List`: `.data`, `.has_more`, `.next(&stripe).await?`, `.all(&stripe).await?`.

## Money is moved once

Every `POST` carries an idempotency key and is retried with it. When your own code may run twice (a queued job, a double click), set the key from something of yours:

```rust
stripe.idempotent(format!("order-{}-charge", order.id)).payment_intents().create(params).await?;
```

## Errors

```rust
Err(error) if error.is_card_error() => { /* the customer's card; error.code(), error.api().unwrap().message */ }
```

Also `is_invalid_request()`, `is_not_found()`, `is_rate_limited()`, `status()`. Show a card error's message to the customer; log everything else with `error.api().request_id`.

## Webhooks

```rust
pub async fn store(request: Request) -> laravel::Result<&'static str> {
    let Ok(event) = stripe::webhook::event(&request) else {
        laravel::abort!(400);
    };

    match event.kind() {
        "checkout.session.completed" => { let session = event.object(); /* ... */ }
        _ => {}
    }

    Ok("")
}
```

- The route belongs in the `api` group (no CSRF protection).
- Always go through `stripe::webhook::event`. Never trust a webhook's body without it: anyone can post to the address.
- Fulfil orders from webhooks, not from the page the customer returns to.
- Events arrive more than once and out of order. Make handling idempotent.

## Testing

Fake the framework's HTTP client; no request leaves the machine:

```rust
let http = laravel::http::client::fake().with("api.stripe.com/*", json!({ "id": "pi_1", "status": "succeeded" }));
http.assert_sent(|request| request.data()["amount"] == "2000");   // form fields: "metadata[order]"
```

For a webhook test, sign the payload: `.header("stripe-signature", stripe::webhook::sign(payload, "whsec_test"))`.

## Don't

- Don't put `STRIPE_SECRET` in code, logs, or anything sent to the browser. The browser gets the publishable key, from your own configuration.
- Don't store card numbers. Use Checkout or Elements, and keep Stripe's IDs.
- Don't call a live account from tests.
