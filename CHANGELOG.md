# Changelog

All notable changes to this package are documented here. The package follows [semantic versioning](https://semver.org).

## 0.1.0

- A method for every one of the 559 operations of Stripe's API, version `2026-11-18.endive`, written from Stripe's own description of it.
- Idempotency keys on every `POST`, and retries with the same key when Stripe can't be reached, is busy, or asks for one.
- Pagination of lists and searches, uploads, downloads, Connect accounts, and expanding.
- Webhooks: signature and age are checked, and the event is read.
- Errors that tell a declined card from a wrong request.
- `stripe:check` tests the connection.
- Tools for AI agents, off by default, and a skill.
