# Changelog

## 2.0.0

- Needs Laravel for Rust 0.2 and MCP for Laravel Rust 2. An application on Laravel for Rust 0.1 stays on version 1 of this package. Nothing else changes: no code or configuration of an application needs to be touched for this package.

All notable changes to this package are documented here. The package follows [semantic versioning](https://semver.org).

## 1.1.0

- The tools for agents need an ability from callers with a token of their own: `stripe.read` for `stripe_operations`, `stripe_get`; `stripe.write` for `stripe_write`. Nothing changes for `MCP_TOKEN` and for `mcp:serve`.
- Needs MCP for Laravel Rust 1.2.

## 1.0.1

Security fixes from an audit of the package, and the first version numbered as stable.

- An ID of `..`, `.`, or nothing made a nested call another request: `customers().list_balance_transactions("..", ())` asked for every customer's transactions. Such a call now fails with the new `Error::Invalid` and nothing is sent.
- A webhook's body is signed once, however many signatures its header holds, and only the first eight are compared. Before, a sender without the secret could have the body hashed thousands of times.
- `webhook::verify` refuses an empty signing secret.
- `is_live` treats every key that isn't a test key as live, so writes by agents stay refused for a key of an unknown kind.
- The generator refuses a description whose paths, names, or version hold anything but plain characters, since they are written into source.

## 0.1.0

- A method for every one of the 559 operations of Stripe's API, version `2026-11-18.endive`, written from Stripe's own description of it.
- Idempotency keys on every `POST`, and retries with the same key when Stripe can't be reached, is busy, or asks for one.
- Pagination of lists and searches, uploads, downloads, Connect accounts, and expanding.
- Webhooks: signature and age are checked, and the event is read.
- Errors that tell a declined card from a wrong request.
- `stripe:check` tests the connection.
- Tools for AI agents, off by default, and a skill.
