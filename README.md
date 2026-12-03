# Stripe for Laravel Rust

[![Tests](https://github.com/swissrust/stripe-for-laravel-rust/actions/workflows/tests.yml/badge.svg)](https://github.com/swissrust/stripe-for-laravel-rust/actions/workflows/tests.yml)
[![Crates.io](https://img.shields.io/crates/v/stripe-for-laravel-rust.svg)](https://crates.io/crates/stripe-for-laravel-rust)
[![License](https://img.shields.io/crates/l/stripe-for-laravel-rust.svg)](LICENSE.md)

The whole [Stripe](https://stripe.com) API for [Laravel for Rust](https://laravel.com/rust) applications. Every one of its 559 operations is a method: payments, customers, subscriptions, invoices, Checkout, Connect, Terminal, Issuing, Treasury, and the rest.

```rust
use serde_json::json;

let stripe = stripe::client().await?;

let intent = stripe
    .payment_intents()
    .create(json!({
        "amount": 2000,
        "currency": "chf",
        "automatic_payment_methods": { "enabled": true },
        "metadata": { "order": "7" },
    }))
    .await?;

let customer = stripe.customers().retrieve("cus_123", ()).await?;
println!("{:?}", customer.str("email"));
```

- **Complete.** The methods are written from Stripe's own description of its API, so none is missing. [docs/operations.md](docs/operations.md) lists them all.
- **Safe to retry.** Every `POST` carries an idempotency key, and a request that may work the next time is sent again with the same key. A lost answer doesn't charge a customer twice.
- **Verified webhooks.** One call checks the signature and its age, and hands you the event.
- **Pinned.** Requests ask for the API version the package was written for, so nothing changes until you upgrade.
- **Ready for agents.** Claude Code can read your Stripe account through the application's MCP server, if you turn that on.

It works like [stripe-php](https://github.com/stripe/stripe-php), which Laravel developers know: parameters go in under the names Stripe documents, and answers are read by those names. There are no typed structs for Stripe's objects. Stripe has several hundred of them and changes them with every API version; the names in [its API reference](https://docs.stripe.com/api) are the ones to use here.

> This package isn't made or endorsed by Stripe, Inc.

## Installation

```sh
cargo add stripe-for-laravel-rust
```

Register the provider in `src/app.rs`:

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(stripe::StripeServiceProvider);
    })
```

Set the keys, from the [Stripe dashboard](https://dashboard.stripe.com/apikeys):

```ini
STRIPE_SECRET=sk_test_...
STRIPE_WEBHOOK_SECRET=whsec_...
```

And check the connection:

```sh
laravel stripe:check
# Connected to Bergbahn AG in test mode, API version 2026-11-18.endive.
```

Use a [restricted key](https://docs.stripe.com/keys#limit-access) (`rk_...`) that may only do what your application does. A publishable key (`pk_...`) is refused.

## Calling the API

Every part of the API is a method on the connection, named like its path: `/v1/payment_intents` is `stripe.payment_intents()`, `/v1/billing_portal/sessions` is `stripe.billing_portal_sessions()`. The methods are `list`, `create`, `retrieve`, `update`, `delete`, `search`, and what a part has of its own:

```rust
stripe.payment_intents().confirm("pi_123", json!({ "payment_method": "pm_card_visa" })).await?;
stripe.payment_intents().capture("pi_123", ()).await?;
stripe.refunds().create(json!({ "payment_intent": "pi_123", "amount": 500 })).await?;
stripe.subscriptions().cancel("sub_123", ()).await?;
stripe.customers().list_payment_methods("cus_123", json!({ "type": "card" })).await?;
stripe.checkout_sessions().create(json!({
    "mode": "payment",
    "line_items": [{ "price": "price_123", "quantity": 1 }],
    "success_url": "https://example.com/thanks",
})).await?;
```

Parameters are `json!`, `()` for none, or `Params`:

```rust
use stripe::Params;

stripe.invoices().retrieve("in_123", Params::new().expand("customer").expand("lines.data.price")).await?;
```

### Reading answers

An answer is an `Object`, read by path:

```rust
let invoice = stripe.invoices().retrieve("in_123", ()).await?;

invoice.id();                              // "in_123"
invoice.str("status");                     // Some("paid")
invoice.i64("amount_due");                 // Some(2000)
invoice.bool("paid");
invoice.str("customer_address.country");   // nested, with dots
invoice.list("lines.data");                // Vec<Object>
invoice["metadata"]["order"];              // serde_json::Value

#[derive(serde::Deserialize)]
struct Totals { amount_due: i64, currency: String }
let totals: Totals = invoice.to()?;        // into a struct of your own
```

Amounts are in the currency's smallest unit: `2000` is CHF 20.00.

### Lists

```rust
let page = stripe.customers().list(json!({ "limit": 100 })).await?;
for customer in &page.data { /* ... */ }

// The next page, or every page:
let next = page.next(&stripe).await?;
let everyone = stripe.customers().list(json!({ "limit": 100 })).await?.all(&stripe).await?;

let open = stripe.invoices().search(json!({ "query": "status:'open' AND total>5000" })).await?;
```

### Idempotency

A request is retried with the key it was first sent with, so its retries are safe without your doing. For a second call of your own to be safe too, such as when a queued job runs again, give the key yourself:

```rust
stripe
    .idempotent(format!("order-{}-charge", order.id))
    .payment_intents()
    .create(json!({ "amount": order.total, "currency": "chf" }))
    .await?;
```

### Connect

```rust
let for_shop = stripe.for_account("acct_123");
for_shop.payouts().list(()).await?;
```

### Files

```rust
use stripe::Upload;

let receipt = std::fs::read("receipt.pdf")?;
stripe.files().create(&Upload::new("receipt.pdf", receipt), json!({ "purpose": "dispute_evidence" })).await?;

let pdf: Vec<u8> = stripe.quotes().pdf("qt_123", ()).await?;
```

### Anything else

`stripe.get(path, params)`, `stripe.post(..)`, and `stripe.delete(..)` send a request to any path, for a preview feature the methods don't cover yet.

## Errors

```rust
match stripe.payment_intents().confirm("pi_123", ()).await {
    Ok(intent) => { /* ... */ }
    Err(error) if error.is_card_error() => {
        // The customer's card: tell them. error.code() is `card_declined`, `expired_card`, ...
        let api = error.api().expect("an answer from Stripe");
        println!("{} ({:?})", api.message, api.decline_code);
    }
    Err(error) => return Err(error.into()),
}
```

`error.api()` holds the status, `type`, `code`, `decline_code`, `param`, message, and the request ID to give to Stripe's support. In a handler that returns `laravel::Result`, `?` converts the error.

## Webhooks

```rust
use laravel::prelude::*;

pub async fn store(request: Request) -> laravel::Result<&'static str> {
    let Ok(event) = stripe::webhook::event(&request) else {
        laravel::abort!(400);
    };

    match event.kind() {
        "checkout.session.completed" => fulfil(event.object()).await?,
        "customer.subscription.deleted" => cancel(event.object()).await?,
        _ => {}
    }

    Ok("")
}
```

Register the route in the `api` group, which has no CSRF protection, and give its address to Stripe. `stripe::webhook::event` refuses a request whose signature doesn't match `STRIPE_WEBHOOK_SECRET`, or that is older than five minutes, so nobody else can tell your application that an invoice was paid.

Stripe sends an event again when your answer isn't a `2xx`, and sometimes twice anyway. Keep the IDs of handled events, or make handling one twice harmless.

In tests, `stripe::webhook::sign(payload, secret)` makes the header Stripe would send.

## Testing

Requests go through the framework's HTTP client, so its fake catches them:

```rust
use laravel::http::client;

let http = client::fake().with("api.stripe.com/v1/payment_intents", json!({ "id": "pi_1", "status": "succeeded" }));

// ... run your code ...

http.assert_sent(|request| request.data()["amount"] == "2000");
```

## AI agents

With [MCP for Laravel Rust](https://crates.io/crates/mcp-for-laravel-rust) installed and `STRIPE_MCP=true`, agents get:

| Tool | |
| --- | --- |
| `stripe_operations` | Finds operations of the API. |
| `stripe_get` | Reads: any documented `GET`. |
| `stripe_write` | Changes: any documented `POST` or `DELETE`. Only offered with `MCP_ALLOW_WRITES=true`. |

A caller with a token of its own (`MCP_TOKENS`) needs an ability for these tools: `stripe.read` for `stripe_operations`, `stripe_get`; `stripe.write` for `stripe_write`. The owner of `MCP_TOKEN` and `mcp:serve` at the terminal may call them all.

They are off by default, because a Stripe account holds your customers and their payments. Three things have to be decided on purpose before an agent can move money: `STRIPE_MCP`, `MCP_ALLOW_WRITES`, and, with a live key, `STRIPE_MCP_LIVE_WRITES`. An agent can only ask for operations Stripe documents, never for another address. Give it a restricted key.

The package also ships a skill that teaches agents to write code with it. `laravel mcp:install` installs it.

## Configuration

| Variable | Default | |
| --- | --- | --- |
| `STRIPE_SECRET` | | The secret or restricted key. |
| `STRIPE_WEBHOOK_SECRET` | | The signing secret of your webhook endpoint. |
| `STRIPE_WEBHOOK_TOLERANCE_SECONDS` | `300` | How old a webhook may be. |
| `STRIPE_API_VERSION` | the package's | Another API version to ask for. |
| `STRIPE_ACCOUNT` | | A connected account every request acts for. |
| `STRIPE_MAX_RETRIES` | `2` | How often a request is sent again. |
| `STRIPE_TIMEOUT_SECONDS` | `80` | How long a request may take. |
| `STRIPE_MCP` | `false` | Whether agents get the tools. |
| `STRIPE_MCP_LIVE_WRITES` | `false` | Whether agents may change a live account. |

## Keeping up with Stripe

```sh
python3 tools/generate.py --fetch
```

downloads Stripe's current API description and writes the methods, their tests, and `docs/operations.md` again.

## Not included

- Typed structs for Stripe's objects and parameters, as said above.
- The `/v2` API, which Stripe is still building and which speaks JSON instead of forms.
- OAuth for Connect's Standard accounts, and Stripe.js, which runs in the browser.

## License

MIT. See [LICENSE.md](LICENSE.md).
