# Operations

Every operation of Stripe's API, version `2026-11-18.endive`: 559 operations in 132 parts.

Written by `tools/generate.py`. Don't edit it by hand.

## `stripe.account()`

| Method | | Request |
| --- | --- | --- |
| `retrieve` | Retrieves the details of an account. | `GET /v1/account` |

## `stripe.account_links()`

| Method | | Request |
| --- | --- | --- |
| `create` | Creates an AccountLink object that includes a single-use Stripe URL that the platform can redirect their user to in order to take them through the Connect Onboarding flow. | `POST /v1/account_links` |

## `stripe.account_sessions()`

| Method | | Request |
| --- | --- | --- |
| `create` | Creates an AccountSession object that includes a single-use token that the platform can use on their front-end to grant client-side API access. | `POST /v1/account_sessions` |

## `stripe.accounts()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of accounts connected to your platform via Connect. | `GET /v1/accounts` |
| `create` | With Connect, you can create Stripe accounts for your users. | `POST /v1/accounts` |
| `delete` | With Connect, you can delete accounts you manage. | `DELETE /v1/accounts/{account}` |
| `retrieve` | Retrieves the details of an account. | `GET /v1/accounts/{account}` |
| `update` | Updates a connected account by setting the values of the parameters passed. | `POST /v1/accounts/{account}` |
| `list_capabilities` | Returns a list of capabilities associated with the account. | `GET /v1/accounts/{account}/capabilities` |
| `retrieve_capability` | Retrieves information about the specified Account Capability. | `GET /v1/accounts/{account}/capabilities/{capability}` |
| `update_capability` | Updates an existing Account Capability. | `POST /v1/accounts/{account}/capabilities/{capability}` |
| `list_external_accounts` | List external accounts for an account. | `GET /v1/accounts/{account}/external_accounts` |
| `create_external_account` | Create an external account for a given account. | `POST /v1/accounts/{account}/external_accounts` |
| `delete_external_account` | Delete a specified external account for a given account. | `DELETE /v1/accounts/{account}/external_accounts/{id}` |
| `retrieve_external_account` | Retrieve a specified external account for a given account. | `GET /v1/accounts/{account}/external_accounts/{id}` |
| `update_external_account` | Updates the metadata, account holder name, account holder type of a bank account belonging to a connected account and optionally sets it as the default for its currency. | `POST /v1/accounts/{account}/external_accounts/{id}` |
| `create_login_link` | Creates a login link for a connected account to access the Express Dashboard. | `POST /v1/accounts/{account}/login_links` |
| `list_persons` | Returns a list of people associated with the account’s legal entity. | `GET /v1/accounts/{account}/persons` |
| `create_person` | Creates a new person. | `POST /v1/accounts/{account}/persons` |
| `delete_person` | Deletes an existing person’s relationship to the account’s legal entity. | `DELETE /v1/accounts/{account}/persons/{person}` |
| `retrieve_person` | Retrieves an existing person. | `GET /v1/accounts/{account}/persons/{person}` |
| `update_person` | Updates an existing person. | `POST /v1/accounts/{account}/persons/{person}` |
| `reject` | With Connect, you can reject accounts that you have flagged as suspicious. | `POST /v1/accounts/{account}/reject` |
| `unreject` | With Connect, you can unreject accounts that you have previously rejected. | `POST /v1/accounts/{account}/unreject` |

## `stripe.apple_pay_domains()`

| Method | | Request |
| --- | --- | --- |
| `list` | List apple pay domains. | `GET /v1/apple_pay/domains` |
| `create` | Create an apple pay domain. | `POST /v1/apple_pay/domains` |
| `delete` | Delete an apple pay domain. | `DELETE /v1/apple_pay/domains/{domain}` |
| `retrieve` | Retrieve an apple pay domain. | `GET /v1/apple_pay/domains/{domain}` |

## `stripe.application_fees()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of application fees you’ve previously collected. | `GET /v1/application_fees` |
| `retrieve_refund` | By default, you can see the 10 most recent refunds stored directly on the application fee object, but you can also retrieve details about a specific refund stored on the application fee. | `GET /v1/application_fees/{fee}/refunds/{id}` |
| `update_refund` | Updates the specified application fee refund by setting the values of the parameters passed. | `POST /v1/application_fees/{fee}/refunds/{id}` |
| `retrieve` | Retrieves the details of an application fee that your account has collected. | `GET /v1/application_fees/{id}` |
| `list_refunds` | You can see a list of the refunds belonging to a specific application fee. | `GET /v1/application_fees/{id}/refunds` |
| `create_refund` | Refunds an application fee that has previously been collected but not yet refunded. | `POST /v1/application_fees/{id}/refunds` |

## `stripe.apps_installs()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of app installs. | `GET /v1/apps/installs` |
| `create` | Creates an app install. | `POST /v1/apps/installs` |
| `retrieve` | Retrieves an app install. | `GET /v1/apps/installs/{id}` |
| `update` | Reauthorizes an app install. | `POST /v1/apps/installs/{id}` |
| `uninstall` | Uninstalls an app from the account that installed it. | `POST /v1/apps/installs/{id}/uninstall` |

## `stripe.apps_secrets()`

| Method | | Request |
| --- | --- | --- |
| `list` | List all secrets stored on the given scope. | `GET /v1/apps/secrets` |
| `create` | Create or replace a secret in the secret store. | `POST /v1/apps/secrets` |
| `delete_where` | Deletes a secret from the secret store by name and scope. | `POST /v1/apps/secrets/delete` |
| `find` | Finds a secret in the secret store by name and scope. | `GET /v1/apps/secrets/find` |

## `stripe.balance()`

| Method | | Request |
| --- | --- | --- |
| `retrieve` | Retrieves the current account balance, based on the authentication that was used to make the request. | `GET /v1/balance` |

## `stripe.balance_settings()`

| Method | | Request |
| --- | --- | --- |
| `retrieve` | Retrieves balance settings for a given connected account. | `GET /v1/balance_settings` |
| `update` | Updates balance settings for a given connected account. | `POST /v1/balance_settings` |

## `stripe.balance_transactions()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of transactions that have contributed to the Stripe account balance (for example, charges, transfers, and so on). | `GET /v1/balance_transactions` |
| `retrieve` | Retrieves the balance transaction with the given ID. | `GET /v1/balance_transactions/{id}` |

## `stripe.billing_alerts()`

| Method | | Request |
| --- | --- | --- |
| `list` | Lists billing active and inactive alerts | `GET /v1/billing/alerts` |
| `create` | Creates a billing alert | `POST /v1/billing/alerts` |
| `retrieve` | Retrieves a billing alert given an ID | `GET /v1/billing/alerts/{id}` |
| `activate` | Reactivates this alert, allowing it to trigger again. | `POST /v1/billing/alerts/{id}/activate` |
| `archive` | Archives this alert, removing it from the list view and APIs. | `POST /v1/billing/alerts/{id}/archive` |
| `deactivate` | Deactivates this alert, preventing it from triggering. | `POST /v1/billing/alerts/{id}/deactivate` |

## `stripe.billing_credit_balance_summary()`

| Method | | Request |
| --- | --- | --- |
| `retrieve` | Retrieves the credit balance summary for a customer. | `GET /v1/billing/credit_balance_summary` |

## `stripe.billing_credit_balance_transactions()`

| Method | | Request |
| --- | --- | --- |
| `list` | Retrieve a list of credit balance transactions. | `GET /v1/billing/credit_balance_transactions` |
| `retrieve` | Retrieves a credit balance transaction. | `GET /v1/billing/credit_balance_transactions/{id}` |

## `stripe.billing_credit_grants()`

| Method | | Request |
| --- | --- | --- |
| `list` | Retrieve a list of credit grants. | `GET /v1/billing/credit_grants` |
| `create` | Creates a credit grant. | `POST /v1/billing/credit_grants` |
| `retrieve` | Retrieves a credit grant. | `GET /v1/billing/credit_grants/{id}` |
| `update` | Updates a credit grant. | `POST /v1/billing/credit_grants/{id}` |
| `expire` | Expires a credit grant. | `POST /v1/billing/credit_grants/{id}/expire` |
| `void_grant` | Voids a credit grant. | `POST /v1/billing/credit_grants/{id}/void` |

## `stripe.billing_feedback_options()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of your feedback options. | `GET /v1/billing/feedback_options` |
| `create` | Creates a new feedback option. | `POST /v1/billing/feedback_options` |
| `retrieve` | Retrieves a feedback option object given an ID. | `GET /v1/billing/feedback_options/{id}` |
| `update` | Updates the description of an existing feedback option. | `POST /v1/billing/feedback_options/{id}` |
| `deactivate` | Deactivates a feedback option. | `POST /v1/billing/feedback_options/{id}/deactivate` |

## `stripe.billing_meter_event_adjustments()`

| Method | | Request |
| --- | --- | --- |
| `create` | Creates a billing meter event adjustment. | `POST /v1/billing/meter_event_adjustments` |

## `stripe.billing_meter_events()`

| Method | | Request |
| --- | --- | --- |
| `create` | Creates a billing meter event. | `POST /v1/billing/meter_events` |

## `stripe.billing_meters()`

| Method | | Request |
| --- | --- | --- |
| `list` | Retrieve a list of billing meters. | `GET /v1/billing/meters` |
| `create` | Creates a billing meter. | `POST /v1/billing/meters` |
| `retrieve` | Retrieves a billing meter given an ID. | `GET /v1/billing/meters/{id}` |
| `update` | Updates a billing meter. | `POST /v1/billing/meters/{id}` |
| `deactivate` | When a meter is deactivated, no more meter events will be accepted for this meter. | `POST /v1/billing/meters/{id}/deactivate` |
| `list_event_summaries` | Retrieve a list of billing meter event summaries. | `GET /v1/billing/meters/{id}/event_summaries` |
| `reactivate` | When a meter is reactivated, events for this meter can be accepted and you can attach the meter to a price. | `POST /v1/billing/meters/{id}/reactivate` |

## `stripe.billing_portal_configurations()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of configurations that describe the functionality of the customer portal. | `GET /v1/billing_portal/configurations` |
| `create` | Creates a configuration that describes the functionality and behavior of a PortalSession | `POST /v1/billing_portal/configurations` |
| `retrieve` | Retrieves a configuration that describes the functionality of the customer portal. | `GET /v1/billing_portal/configurations/{configuration}` |
| `update` | Updates a configuration that describes the functionality of the customer portal. | `POST /v1/billing_portal/configurations/{configuration}` |

## `stripe.billing_portal_sessions()`

| Method | | Request |
| --- | --- | --- |
| `create` | Creates a session of the customer portal. | `POST /v1/billing_portal/sessions` |

## `stripe.charges()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of charges you’ve previously created. | `GET /v1/charges` |
| `create` | This method is deprecated and will be removed soon. | `POST /v1/charges` |
| `search` | Search for charges you’ve previously created using Stripe’s Search Query Language. | `GET /v1/charges/search` |
| `retrieve` | Retrieves the details of a charge that has previously been created. | `GET /v1/charges/{charge}` |
| `update` | Updates the specified charge by setting the values of the parameters passed. | `POST /v1/charges/{charge}` |
| `capture` | This method is deprecated and will be removed soon. | `POST /v1/charges/{charge}/capture` |
| `list_refunds` | You can see a list of the refunds belonging to a specific charge. | `GET /v1/charges/{charge}/refunds` |
| `retrieve_refund` | Retrieves the details of an existing refund. | `GET /v1/charges/{charge}/refunds/{refund}` |

## `stripe.checkout_sessions()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of Checkout Sessions. | `GET /v1/checkout/sessions` |
| `create` | Creates a Checkout Session object. | `POST /v1/checkout/sessions` |
| `retrieve` | Retrieves a Checkout Session object. | `GET /v1/checkout/sessions/{session}` |
| `update` | Updates a Checkout Session object. | `POST /v1/checkout/sessions/{session}` |
| `expire` | A Checkout Session can be expired when it is in one of these statuses: open After it expires, a customer can’t complete a Checkout Session and customers loading the Checkout Session see a message saying the Checkout Session is expired. | `POST /v1/checkout/sessions/{session}/expire` |
| `list_line_items` | When retrieving a Checkout Session, there is an includable line_items property containing the first handful of those items. | `GET /v1/checkout/sessions/{session}/line_items` |

## `stripe.climate_orders()`

| Method | | Request |
| --- | --- | --- |
| `list` | Lists all Climate order objects. | `GET /v1/climate/orders` |
| `create` | Creates a Climate order object for a given Climate product. | `POST /v1/climate/orders` |
| `retrieve` | Retrieves the details of a Climate order object with the given ID. | `GET /v1/climate/orders/{order}` |
| `update` | Updates the specified order by setting the values of the parameters passed. | `POST /v1/climate/orders/{order}` |
| `cancel` | Cancels a Climate order. | `POST /v1/climate/orders/{order}/cancel` |

## `stripe.climate_products()`

| Method | | Request |
| --- | --- | --- |
| `list` | Lists all available Climate product objects. | `GET /v1/climate/products` |
| `retrieve` | Retrieves the details of a Climate product with the given ID. | `GET /v1/climate/products/{product}` |

## `stripe.climate_suppliers()`

| Method | | Request |
| --- | --- | --- |
| `list` | Lists all available Climate supplier objects. | `GET /v1/climate/suppliers` |
| `retrieve` | Retrieves a Climate supplier object. | `GET /v1/climate/suppliers/{supplier}` |

## `stripe.confirmation_tokens()`

| Method | | Request |
| --- | --- | --- |
| `retrieve` | Retrieves an existing ConfirmationToken object | `GET /v1/confirmation_tokens/{confirmation_token}` |

## `stripe.country_specs()`

| Method | | Request |
| --- | --- | --- |
| `list` | Lists all Country Spec objects available in the API. | `GET /v1/country_specs` |
| `retrieve` | Returns a Country Spec for a given Country code. | `GET /v1/country_specs/{country}` |

## `stripe.coupons()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of your coupons. | `GET /v1/coupons` |
| `create` | You can create coupons easily via the coupon management page of the Stripe dashboard. | `POST /v1/coupons` |
| `delete` | You can delete coupons via the coupon management page of the Stripe dashboard. | `DELETE /v1/coupons/{coupon}` |
| `retrieve` | Retrieves the coupon with the given ID. | `GET /v1/coupons/{coupon}` |
| `update` | Updates the metadata of a coupon. | `POST /v1/coupons/{coupon}` |

## `stripe.credit_notes()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of credit notes. | `GET /v1/credit_notes` |
| `create` | Issue a credit note to adjust the amount of a finalized invoice. | `POST /v1/credit_notes` |
| `preview` | Get a preview of a credit note without creating it. | `GET /v1/credit_notes/preview` |
| `preview_lines` | When retrieving a credit note preview, you’ll get a lines property containing the first handful of those items. | `GET /v1/credit_notes/preview/lines` |
| `list_lines` | When retrieving a credit note, you’ll get a lines property containing the first handful of those items. | `GET /v1/credit_notes/{credit_note}/lines` |
| `retrieve` | Retrieves the credit note object with the given identifier. | `GET /v1/credit_notes/{id}` |
| `update` | Updates an existing credit note. | `POST /v1/credit_notes/{id}` |
| `void_credit_note` | Marks a credit note as void. | `POST /v1/credit_notes/{id}/void` |

## `stripe.customer_sessions()`

| Method | | Request |
| --- | --- | --- |
| `create` | Creates a Customer Session object that includes a single-use client secret that you can use on your front-end to grant client-side API access for certain customer resources. | `POST /v1/customer_sessions` |

## `stripe.customers()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of your customers. | `GET /v1/customers` |
| `create` | Creates a new customer object. | `POST /v1/customers` |
| `search` | Search for customers you’ve previously created using Stripe’s Search Query Language. | `GET /v1/customers/search` |
| `delete` | Permanently deletes a customer. | `DELETE /v1/customers/{customer}` |
| `retrieve` | Retrieves a Customer object. | `GET /v1/customers/{customer}` |
| `update` | Updates the specified customer by setting the values of the parameters passed. | `POST /v1/customers/{customer}` |
| `list_balance_transactions` | Returns a list of transactions that updated the customer’s balances. | `GET /v1/customers/{customer}/balance_transactions` |
| `create_balance_transaction` | Creates an immutable transaction that updates the customer’s credit balance. | `POST /v1/customers/{customer}/balance_transactions` |
| `retrieve_balance_transaction` | Retrieves a specific customer balance transaction that updated the customer’s balances. | `GET /v1/customers/{customer}/balance_transactions/{transaction}` |
| `update_balance_transaction` | Most credit balance transaction fields are immutable, but you may update its description and metadata. | `POST /v1/customers/{customer}/balance_transactions/{transaction}` |
| `retrieve_cash_balance` | Retrieves a customer’s cash balance. | `GET /v1/customers/{customer}/cash_balance` |
| `update_cash_balance` | Changes the settings on a customer’s cash balance. | `POST /v1/customers/{customer}/cash_balance` |
| `list_cash_balance_transactions` | Returns a list of transactions that modified the customer’s cash balance. | `GET /v1/customers/{customer}/cash_balance_transactions` |
| `retrieve_cash_balance_transaction` | Retrieves a specific cash balance transaction, which updated the customer’s cash balance. | `GET /v1/customers/{customer}/cash_balance_transactions/{transaction}` |
| `delete_discount` | Removes the currently applied discount on a customer. | `DELETE /v1/customers/{customer}/discount` |
| `create_funding_instructions` | Retrieve funding instructions for a customer cash balance. | `POST /v1/customers/{customer}/funding_instructions` |
| `list_payment_methods` | Returns a list of PaymentMethods for a given Customer | `GET /v1/customers/{customer}/payment_methods` |
| `retrieve_payment_method` | Retrieves a PaymentMethod object for a given Customer. | `GET /v1/customers/{customer}/payment_methods/{payment_method}` |
| `list_sources` | List sources for a specified customer. | `GET /v1/customers/{customer}/sources` |
| `create_source` | When you create a new credit card, you must specify a customer or recipient on which to create it. | `POST /v1/customers/{customer}/sources` |
| `delete_source` | Delete a specified source for a given customer. | `DELETE /v1/customers/{customer}/sources/{id}` |
| `retrieve_source` | Retrieve a specified source for a given customer. | `GET /v1/customers/{customer}/sources/{id}` |
| `update_source` | Update a specified source for a given customer. | `POST /v1/customers/{customer}/sources/{id}` |
| `verify_source` | Verify a specified bank account for a given customer. | `POST /v1/customers/{customer}/sources/{id}/verify` |
| `list_tax_ids` | Returns a list of tax IDs for a customer. | `GET /v1/customers/{customer}/tax_ids` |
| `create_tax_id` | Creates a new tax_id object for a customer. | `POST /v1/customers/{customer}/tax_ids` |
| `delete_tax_id` | Deletes an existing tax_id object. | `DELETE /v1/customers/{customer}/tax_ids/{id}` |
| `retrieve_tax_id` | Retrieves the tax_id object with the given identifier. | `GET /v1/customers/{customer}/tax_ids/{id}` |

## `stripe.disputes()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of your disputes. | `GET /v1/disputes` |
| `retrieve` | Retrieves the dispute with the given ID. | `GET /v1/disputes/{dispute}` |
| `update` | When you get a dispute, contacting your customer is always the best first step. | `POST /v1/disputes/{dispute}` |
| `close` | Closing the dispute for a charge indicates that you do not have any evidence to submit and are essentially dismissing the dispute (accepting it), acknowledging it as lost. | `POST /v1/disputes/{dispute}/close` |

## `stripe.entitlements_active_entitlements()`

| Method | | Request |
| --- | --- | --- |
| `list` | Retrieve a list of active entitlements for a customer | `GET /v1/entitlements/active_entitlements` |
| `retrieve` | Retrieve an active entitlement | `GET /v1/entitlements/active_entitlements/{id}` |

## `stripe.entitlements_features()`

| Method | | Request |
| --- | --- | --- |
| `list` | Retrieve a list of features | `GET /v1/entitlements/features` |
| `create` | Creates a feature | `POST /v1/entitlements/features` |
| `retrieve` | Retrieves a feature | `GET /v1/entitlements/features/{id}` |
| `update` | Update a feature’s metadata or permanently deactivate it. | `POST /v1/entitlements/features/{id}` |

## `stripe.ephemeral_keys()`

| Method | | Request |
| --- | --- | --- |
| `create` | Creates a short-lived API key for a given resource. | `POST /v1/ephemeral_keys` |
| `delete` | Invalidates a short-lived API key for a given resource. | `DELETE /v1/ephemeral_keys/{key}` |

## `stripe.events()`

| Method | | Request |
| --- | --- | --- |
| `list` | List events, going back up to 30 days. | `GET /v1/events` |
| `retrieve` | Retrieves the details of an event if it was created in the last 30 days. | `GET /v1/events/{id}` |

## `stripe.exchange_rates()`

| Method | | Request |
| --- | --- | --- |
| `list` | [Deprecated] The ExchangeRate APIs are deprecated. | `GET /v1/exchange_rates` |
| `retrieve` | [Deprecated] The ExchangeRate APIs are deprecated. | `GET /v1/exchange_rates/{rate_id}` |

## `stripe.file_links()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of file links. | `GET /v1/file_links` |
| `create` | Creates a new file link object. | `POST /v1/file_links` |
| `retrieve` | Retrieves the file link with the given ID. | `GET /v1/file_links/{link}` |
| `update` | Updates an existing file link object. | `POST /v1/file_links/{link}` |

## `stripe.files()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of the files that your account has access to. | `GET /v1/files` |
| `create` | To upload a file to Stripe, you need to send a request of type multipart/form-data. | `POST /v1/files` |
| `retrieve` | Retrieves the details of an existing file object. | `GET /v1/files/{file}` |

## `stripe.financial_connections_accounts()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of Financial Connections Account objects. | `GET /v1/financial_connections/accounts` |
| `retrieve` | Retrieves the details of a Financial Connections Account. | `GET /v1/financial_connections/accounts/{account}` |
| `disconnect` | Disables your access to a Financial Connections Account. | `POST /v1/financial_connections/accounts/{account}/disconnect` |
| `list_owners` | Lists all owners for a given Account | `GET /v1/financial_connections/accounts/{account}/owners` |
| `refresh` | Refreshes the data associated with a Financial Connections Account. | `POST /v1/financial_connections/accounts/{account}/refresh` |
| `subscribe` | Subscribes to periodic refreshes of data associated with a Financial Connections Account. | `POST /v1/financial_connections/accounts/{account}/subscribe` |
| `unsubscribe` | Unsubscribes from periodic refreshes of data associated with a Financial Connections Account. | `POST /v1/financial_connections/accounts/{account}/unsubscribe` |

## `stripe.financial_connections_sessions()`

| Method | | Request |
| --- | --- | --- |
| `create` | To launch the Financial Connections authorization flow, create a Session. | `POST /v1/financial_connections/sessions` |
| `retrieve` | Retrieves the details of a Financial Connections Session | `GET /v1/financial_connections/sessions/{session}` |

## `stripe.financial_connections_transactions()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of Financial Connections Transaction objects. | `GET /v1/financial_connections/transactions` |
| `retrieve` | Retrieves the details of a Financial Connections Transaction | `GET /v1/financial_connections/transactions/{transaction}` |

## `stripe.forwarding_requests()`

| Method | | Request |
| --- | --- | --- |
| `list` | Lists all ForwardingRequest objects. | `GET /v1/forwarding/requests` |
| `create` | Creates a ForwardingRequest object. | `POST /v1/forwarding/requests` |
| `retrieve` | Retrieves a ForwardingRequest object. | `GET /v1/forwarding/requests/{id}` |

## `stripe.identity_verification_reports()`

| Method | | Request |
| --- | --- | --- |
| `list` | List all verification reports. | `GET /v1/identity/verification_reports` |
| `retrieve` | Retrieves an existing VerificationReport | `GET /v1/identity/verification_reports/{report}` |

## `stripe.identity_verification_sessions()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of VerificationSessions | `GET /v1/identity/verification_sessions` |
| `create` | Creates a VerificationSession object. | `POST /v1/identity/verification_sessions` |
| `retrieve` | Retrieves the details of a VerificationSession that was previously created. | `GET /v1/identity/verification_sessions/{session}` |
| `update` | Updates a VerificationSession object. | `POST /v1/identity/verification_sessions/{session}` |
| `cancel` | A VerificationSession object can be canceled when it is in requires_input status. | `POST /v1/identity/verification_sessions/{session}/cancel` |
| `redact` | Redact a VerificationSession to remove all collected information from Stripe. | `POST /v1/identity/verification_sessions/{session}/redact` |

## `stripe.invoice_items()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of your invoice items. | `GET /v1/invoiceitems` |
| `create` | Creates an item to be added to a draft invoice (up to 250 items per invoice). | `POST /v1/invoiceitems` |
| `delete` | Deletes an invoice item, removing it from an invoice. | `DELETE /v1/invoiceitems/{invoiceitem}` |
| `retrieve` | Retrieves the invoice item with the given ID. | `GET /v1/invoiceitems/{invoiceitem}` |
| `update` | Updates the amount or description of an invoice item on an upcoming invoice. | `POST /v1/invoiceitems/{invoiceitem}` |

## `stripe.invoice_payments()`

| Method | | Request |
| --- | --- | --- |
| `list` | When retrieving an invoice, there is an includable payments property containing the first handful of those items. | `GET /v1/invoice_payments` |
| `retrieve` | Retrieves the invoice payment with the given ID. | `GET /v1/invoice_payments/{invoice_payment}` |

## `stripe.invoice_rendering_templates()`

| Method | | Request |
| --- | --- | --- |
| `list` | List all templates, ordered by creation date, with the most recently created template appearing first. | `GET /v1/invoice_rendering_templates` |
| `retrieve` | Retrieves an invoice rendering template with the given ID. | `GET /v1/invoice_rendering_templates/{template}` |
| `archive` | Updates the status of an invoice rendering template to ‘archived’ so no new Stripe objects (customers, invoices, etc.) can reference it. | `POST /v1/invoice_rendering_templates/{template}/archive` |
| `unarchive` | Unarchive an invoice rendering template so it can be used on new Stripe objects again. | `POST /v1/invoice_rendering_templates/{template}/unarchive` |

## `stripe.invoices()`

| Method | | Request |
| --- | --- | --- |
| `list` | You can list all invoices, or list the invoices for a specific customer. | `GET /v1/invoices` |
| `create` | This endpoint creates a draft invoice for a given customer. | `POST /v1/invoices` |
| `create_preview` | At any time, you can preview the upcoming invoice for a subscription or subscription schedule. | `POST /v1/invoices/create_preview` |
| `search` | Search for invoices you’ve previously created using Stripe’s Search Query Language. | `GET /v1/invoices/search` |
| `delete` | Permanently deletes a one-off invoice draft. | `DELETE /v1/invoices/{invoice}` |
| `retrieve` | Retrieves the invoice with the given ID. | `GET /v1/invoices/{invoice}` |
| `update` | Draft invoices are fully editable. | `POST /v1/invoices/{invoice}` |
| `add_lines` | Adds multiple line items to an invoice. | `POST /v1/invoices/{invoice}/add_lines` |
| `attach_payment` | Attaches a PaymentIntent or an Out of Band Payment to the invoice, adding it to the list of payments. | `POST /v1/invoices/{invoice}/attach_payment` |
| `finalize_invoice` | Stripe automatically finalizes drafts before sending and attempting payment on invoices. | `POST /v1/invoices/{invoice}/finalize` |
| `list_lines` | When retrieving an invoice, you’ll get a lines property containing the total count of line items and the first handful of those items. | `GET /v1/invoices/{invoice}/lines` |
| `update_line` | Updates an invoice’s line item. | `POST /v1/invoices/{invoice}/lines/{line_item_id}` |
| `mark_uncollectible` | Marking an invoice as uncollectible is useful for keeping track of bad debts that can be written off for accounting purposes. | `POST /v1/invoices/{invoice}/mark_uncollectible` |
| `pay` | Stripe automatically creates and then attempts to collect payment on invoices for customers on subscriptions according to your subscriptions settings. | `POST /v1/invoices/{invoice}/pay` |
| `remove_lines` | Removes multiple line items from an invoice. | `POST /v1/invoices/{invoice}/remove_lines` |
| `send_invoice` | Stripe will automatically send invoices to customers according to your subscriptions settings. | `POST /v1/invoices/{invoice}/send` |
| `update_lines` | Updates multiple line items on an invoice. | `POST /v1/invoices/{invoice}/update_lines` |
| `void_invoice` | Mark a finalized invoice as void. | `POST /v1/invoices/{invoice}/void` |

## `stripe.issuing_authorizations()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of Issuing Authorization objects. | `GET /v1/issuing/authorizations` |
| `retrieve` | Retrieves an Issuing Authorization object. | `GET /v1/issuing/authorizations/{authorization}` |
| `update` | Updates the specified Issuing Authorization object by setting the values of the parameters passed. | `POST /v1/issuing/authorizations/{authorization}` |
| `approve` | [Deprecated] Approves a pending Issuing Authorization object. | `POST /v1/issuing/authorizations/{authorization}/approve` |
| `decline` | [Deprecated] Declines a pending Issuing Authorization object. | `POST /v1/issuing/authorizations/{authorization}/decline` |

## `stripe.issuing_cardholders()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of Issuing Cardholder objects. | `GET /v1/issuing/cardholders` |
| `create` | Creates a new Issuing Cardholder object that can be issued cards. | `POST /v1/issuing/cardholders` |
| `retrieve` | Retrieves an Issuing Cardholder object. | `GET /v1/issuing/cardholders/{cardholder}` |
| `update` | Updates the specified Issuing Cardholder object by setting the values of the parameters passed. | `POST /v1/issuing/cardholders/{cardholder}` |

## `stripe.issuing_cards()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of Issuing Card objects. | `GET /v1/issuing/cards` |
| `create` | Creates an Issuing Card object. | `POST /v1/issuing/cards` |
| `retrieve` | Retrieves an Issuing Card object. | `GET /v1/issuing/cards/{card}` |
| `update` | Updates the specified Issuing Card object by setting the values of the parameters passed. | `POST /v1/issuing/cards/{card}` |

## `stripe.issuing_disputes()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of Issuing Dispute objects. | `GET /v1/issuing/disputes` |
| `create` | Creates an Issuing Dispute object. | `POST /v1/issuing/disputes` |
| `retrieve` | Retrieves an Issuing Dispute object. | `GET /v1/issuing/disputes/{dispute}` |
| `update` | Updates the specified Issuing Dispute object by setting the values of the parameters passed. | `POST /v1/issuing/disputes/{dispute}` |
| `submit` | Submits an Issuing Dispute to the card network. | `POST /v1/issuing/disputes/{dispute}/submit` |

## `stripe.issuing_personalization_designs()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of personalization design objects. | `GET /v1/issuing/personalization_designs` |
| `create` | Creates a personalization design object. | `POST /v1/issuing/personalization_designs` |
| `retrieve` | Retrieves a personalization design object. | `GET /v1/issuing/personalization_designs/{personalization_design}` |
| `update` | Updates a card personalization object. | `POST /v1/issuing/personalization_designs/{personalization_design}` |

## `stripe.issuing_physical_bundles()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of physical bundle objects. | `GET /v1/issuing/physical_bundles` |
| `retrieve` | Retrieves a physical bundle object. | `GET /v1/issuing/physical_bundles/{physical_bundle}` |

## `stripe.issuing_tokens()`

| Method | | Request |
| --- | --- | --- |
| `list` | Lists all Issuing Token objects for a given card. | `GET /v1/issuing/tokens` |
| `retrieve` | Retrieves an Issuing Token object. | `GET /v1/issuing/tokens/{token}` |
| `update` | Attempts to update the specified Issuing Token object to the status specified. | `POST /v1/issuing/tokens/{token}` |

## `stripe.issuing_transactions()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of Issuing Transaction objects. | `GET /v1/issuing/transactions` |
| `retrieve` | Retrieves an Issuing Transaction object. | `GET /v1/issuing/transactions/{transaction}` |
| `update` | Updates the specified Issuing Transaction object by setting the values of the parameters passed. | `POST /v1/issuing/transactions/{transaction}` |

## `stripe.mandates()`

| Method | | Request |
| --- | --- | --- |
| `retrieve` | Retrieves a Mandate object. | `GET /v1/mandates/{mandate}` |

## `stripe.payment_attempt_records()`

| Method | | Request |
| --- | --- | --- |
| `list` | List all the Payment Attempt Records attached to the specified Payment Record. | `GET /v1/payment_attempt_records` |
| `retrieve` | Retrieves a Payment Attempt Record with the given ID | `GET /v1/payment_attempt_records/{id}` |

## `stripe.payment_intents()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of PaymentIntents. | `GET /v1/payment_intents` |
| `create` | Creates a PaymentIntent object. | `POST /v1/payment_intents` |
| `search` | Search for PaymentIntents you’ve previously created using Stripe’s Search Query Language. | `GET /v1/payment_intents/search` |
| `retrieve` | Retrieves the details of a PaymentIntent that has previously been created. | `GET /v1/payment_intents/{intent}` |
| `update` | Updates properties on a PaymentIntent object without confirming. | `POST /v1/payment_intents/{intent}` |
| `list_amount_details_line_items` | Lists all LineItems of a given PaymentIntent. | `GET /v1/payment_intents/{intent}/amount_details_line_items` |
| `apply_customer_balance` | Manually reconcile the remaining amount for a customer_balance PaymentIntent. | `POST /v1/payment_intents/{intent}/apply_customer_balance` |
| `cancel` | You can cancel a PaymentIntent object when it’s in one of these statuses: requires_payment_method, requires_capture, requires_confirmation, requires_action or, in rare cases, processing. | `POST /v1/payment_intents/{intent}/cancel` |
| `capture` | Capture the funds of an existing uncaptured PaymentIntent when its status is requires_capture. | `POST /v1/payment_intents/{intent}/capture` |
| `confirm` | Confirm that your customer intends to pay with current or provided payment method. | `POST /v1/payment_intents/{intent}/confirm` |
| `increment_authorization` | Perform an incremental authorization on an eligible PaymentIntent. | `POST /v1/payment_intents/{intent}/increment_authorization` |
| `verify_microdeposits` | Verifies microdeposits on a PaymentIntent object. | `POST /v1/payment_intents/{intent}/verify_microdeposits` |

## `stripe.payment_links()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of your payment links. | `GET /v1/payment_links` |
| `create` | Creates a payment link. | `POST /v1/payment_links` |
| `retrieve` | Retrieve a payment link. | `GET /v1/payment_links/{payment_link}` |
| `update` | Updates a payment link. | `POST /v1/payment_links/{payment_link}` |
| `list_line_items` | When retrieving a payment link, there is an includable line_items property containing the first handful of those items. | `GET /v1/payment_links/{payment_link}/line_items` |

## `stripe.payment_method_configurations()`

| Method | | Request |
| --- | --- | --- |
| `list` | List payment method configurations | `GET /v1/payment_method_configurations` |
| `create` | Creates a payment method configuration | `POST /v1/payment_method_configurations` |
| `retrieve` | Retrieve payment method configuration | `GET /v1/payment_method_configurations/{configuration}` |
| `update` | Update payment method configuration | `POST /v1/payment_method_configurations/{configuration}` |

## `stripe.payment_method_domains()`

| Method | | Request |
| --- | --- | --- |
| `list` | Lists the details of existing payment method domains. | `GET /v1/payment_method_domains` |
| `create` | Creates a payment method domain. | `POST /v1/payment_method_domains` |
| `retrieve` | Retrieves the details of an existing payment method domain. | `GET /v1/payment_method_domains/{payment_method_domain}` |
| `update` | Updates an existing payment method domain. | `POST /v1/payment_method_domains/{payment_method_domain}` |
| `validate` | Some payment methods might require additional steps to register a domain. | `POST /v1/payment_method_domains/{payment_method_domain}/validate` |

## `stripe.payment_methods()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of all PaymentMethods. | `GET /v1/payment_methods` |
| `create` | Creates a PaymentMethod object. | `POST /v1/payment_methods` |
| `retrieve` | Retrieves a PaymentMethod object attached to the StripeAccount. | `GET /v1/payment_methods/{payment_method}` |
| `update` | Updates a PaymentMethod object. | `POST /v1/payment_methods/{payment_method}` |
| `attach` | Attaches a PaymentMethod object to a Customer. | `POST /v1/payment_methods/{payment_method}/attach` |
| `detach` | Detaches a PaymentMethod object from a Customer. | `POST /v1/payment_methods/{payment_method}/detach` |

## `stripe.payment_records()`

| Method | | Request |
| --- | --- | --- |
| `list` | List all the Payment Records for a given merchant. | `GET /v1/payment_records` |
| `report_payment` | Report a new Payment Record. | `POST /v1/payment_records/report_payment` |
| `retrieve` | Retrieves a Payment Record with the given ID | `GET /v1/payment_records/{id}` |
| `report_payment_attempt` | Report a new payment attempt on the specified Payment Record. | `POST /v1/payment_records/{id}/report_payment_attempt` |
| `report_payment_attempt_canceled` | Report that the most recent payment attempt on the specified Payment Record was canceled. | `POST /v1/payment_records/{id}/report_payment_attempt_canceled` |
| `report_payment_attempt_failed` | Report that the most recent payment attempt on the specified Payment Record failed or errored. | `POST /v1/payment_records/{id}/report_payment_attempt_failed` |
| `report_payment_attempt_guaranteed` | Report that the most recent payment attempt on the specified Payment Record was guaranteed. | `POST /v1/payment_records/{id}/report_payment_attempt_guaranteed` |
| `report_payment_attempt_informational` | Report informational updates on the specified Payment Record. | `POST /v1/payment_records/{id}/report_payment_attempt_informational` |
| `report_refund` | Report that the most recent payment attempt on the specified Payment Record was refunded. | `POST /v1/payment_records/{id}/report_refund` |

## `stripe.payouts()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of existing payouts sent to third-party bank accounts or payouts that Stripe sent to you. | `GET /v1/payouts` |
| `create` | To send funds to your own bank account, create a new payout object. | `POST /v1/payouts` |
| `retrieve` | Retrieves the details of an existing payout. | `GET /v1/payouts/{payout}` |
| `update` | Updates the specified payout by setting the values of the parameters you pass. | `POST /v1/payouts/{payout}` |
| `cancel` | You can cancel a previously created payout if its status is pending. | `POST /v1/payouts/{payout}/cancel` |
| `reverse` | Reverses a payout by debiting the destination bank account. | `POST /v1/payouts/{payout}/reverse` |

## `stripe.plans()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of your plans. | `GET /v1/plans` |
| `create` | You can now model subscriptions more flexibly using the Prices API. | `POST /v1/plans` |
| `delete` | Deleting plans means new subscribers can’t be added. | `DELETE /v1/plans/{plan}` |
| `retrieve` | Retrieves the plan with the given ID. | `GET /v1/plans/{plan}` |
| `update` | Updates the specified plan by setting the values of the parameters passed. | `POST /v1/plans/{plan}` |

## `stripe.prices()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of your active prices, excluding inline prices. | `GET /v1/prices` |
| `create` | Creates a new Price for an existing Product. | `POST /v1/prices` |
| `search` | Search for prices you’ve previously created using Stripe’s Search Query Language. | `GET /v1/prices/search` |
| `retrieve` | Retrieves the price with the given ID. | `GET /v1/prices/{price}` |
| `update` | Updates the specified price by setting the values of the parameters passed. | `POST /v1/prices/{price}` |

## `stripe.product_catalog_trial_offers()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of trial offers. | `GET /v1/product_catalog/trial_offers` |
| `create` | Creates a trial offer. | `POST /v1/product_catalog/trial_offers` |
| `retrieve` | Retrieves the trial offer with the given ID. | `GET /v1/product_catalog/trial_offers/{id}` |
| `update` | Updates the specified trial offer by setting the values of the parameters passed. | `POST /v1/product_catalog/trial_offers/{id}` |

## `stripe.products()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of your products. | `GET /v1/products` |
| `create` | Creates a new product object. | `POST /v1/products` |
| `search` | Search for products you’ve previously created using Stripe’s Search Query Language. | `GET /v1/products/search` |
| `delete` | Delete a product. | `DELETE /v1/products/{id}` |
| `retrieve` | Retrieves the details of an existing product. | `GET /v1/products/{id}` |
| `update` | Updates the specific product by setting the values of the parameters passed. | `POST /v1/products/{id}` |
| `list_features` | Retrieve a list of features for a product | `GET /v1/products/{product}/features` |
| `create_feature` | Creates a product_feature, which represents a feature attachment to a product | `POST /v1/products/{product}/features` |
| `delete_feature` | Deletes the feature attachment to a product | `DELETE /v1/products/{product}/features/{id}` |
| `retrieve_feature` | Retrieves a product_feature, which represents a feature attachment to a product | `GET /v1/products/{product}/features/{id}` |

## `stripe.promotion_codes()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of your promotion codes. | `GET /v1/promotion_codes` |
| `create` | A promotion code points to an underlying promotion. | `POST /v1/promotion_codes` |
| `retrieve` | Retrieves the promotion code with the given ID. | `GET /v1/promotion_codes/{promotion_code}` |
| `update` | Updates the specified promotion code by setting the values of the parameters passed. | `POST /v1/promotion_codes/{promotion_code}` |

## `stripe.quotes()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of your quotes. | `GET /v1/quotes` |
| `create` | A quote models prices and services for a customer. | `POST /v1/quotes` |
| `retrieve` | Retrieves the quote with the given ID. | `GET /v1/quotes/{quote}` |
| `update` | A quote models prices and services for a customer. | `POST /v1/quotes/{quote}` |
| `accept` | Accepts the specified quote. | `POST /v1/quotes/{quote}/accept` |
| `cancel` | Cancels the quote. | `POST /v1/quotes/{quote}/cancel` |
| `list_computed_upfront_line_items` | When retrieving a quote, there is an includable computed.upfront.line_items property containing the first handful of those items. | `GET /v1/quotes/{quote}/computed_upfront_line_items` |
| `finalize_quote` | Finalizes the quote. | `POST /v1/quotes/{quote}/finalize` |
| `list_line_items` | When retrieving a quote, there is an includable line_items property containing the first handful of those items. | `GET /v1/quotes/{quote}/line_items` |
| `pdf` | Download the PDF for a finalized quote. | `GET /v1/quotes/{quote}/pdf` |

## `stripe.radar_early_fraud_warnings()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of early fraud warnings. | `GET /v1/radar/early_fraud_warnings` |
| `retrieve` | Retrieves the details of an early fraud warning that has previously been created. | `GET /v1/radar/early_fraud_warnings/{early_fraud_warning}` |

## `stripe.radar_payment_evaluations()`

| Method | | Request |
| --- | --- | --- |
| `create` | Request a Radar API fraud risk score from Stripe for a payment before sending it for external processor authorization. | `POST /v1/radar/payment_evaluations` |

## `stripe.radar_value_list_items()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of ValueListItem objects. | `GET /v1/radar/value_list_items` |
| `create` | Creates a new ValueListItem object, which is added to the specified parent value list. | `POST /v1/radar/value_list_items` |
| `delete` | Deletes a ValueListItem object, removing it from its parent value list. | `DELETE /v1/radar/value_list_items/{item}` |
| `retrieve` | Retrieves a ValueListItem object. | `GET /v1/radar/value_list_items/{item}` |

## `stripe.radar_value_lists()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of ValueList objects. | `GET /v1/radar/value_lists` |
| `create` | Creates a new ValueList object, which can then be referenced in rules. | `POST /v1/radar/value_lists` |
| `delete` | Deletes a ValueList object, also deleting any items contained within the value list. | `DELETE /v1/radar/value_lists/{value_list}` |
| `retrieve` | Retrieves a ValueList object. | `GET /v1/radar/value_lists/{value_list}` |
| `update` | Updates a ValueList object by setting the values of the parameters passed. | `POST /v1/radar/value_lists/{value_list}` |

## `stripe.refunds()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of all refunds you created. | `GET /v1/refunds` |
| `create` | When you create a new refund, you must specify a Charge or a PaymentIntent object on which to create it. | `POST /v1/refunds` |
| `retrieve` | Retrieves the details of an existing refund. | `GET /v1/refunds/{refund}` |
| `update` | Updates the refund that you specify by setting the values of the passed parameters. | `POST /v1/refunds/{refund}` |
| `cancel` | Cancels a refund with a status of requires_action. | `POST /v1/refunds/{refund}/cancel` |

## `stripe.reporting_report_runs()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of Report Runs, with the most recent appearing first. | `GET /v1/reporting/report_runs` |
| `create` | Creates a new object and begin running the report. | `POST /v1/reporting/report_runs` |
| `retrieve` | Retrieves the details of an existing Report Run. | `GET /v1/reporting/report_runs/{report_run}` |

## `stripe.reporting_report_types()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a full list of Report Types. | `GET /v1/reporting/report_types` |
| `retrieve` | Retrieves the details of a Report Type. | `GET /v1/reporting/report_types/{report_type}` |

## `stripe.reviews()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of Review objects that have open set to true. | `GET /v1/reviews` |
| `retrieve` | Retrieves a Review object. | `GET /v1/reviews/{review}` |
| `approve` | Approves a Review object, closing it and removing it from the list of reviews. | `POST /v1/reviews/{review}/approve` |

## `stripe.setup_attempts()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of SetupAttempts that associate with a provided SetupIntent. | `GET /v1/setup_attempts` |

## `stripe.setup_intents()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of SetupIntents. | `GET /v1/setup_intents` |
| `create` | Creates a SetupIntent object. | `POST /v1/setup_intents` |
| `retrieve` | Retrieves the details of a SetupIntent that has previously been created. | `GET /v1/setup_intents/{intent}` |
| `update` | Updates a SetupIntent object. | `POST /v1/setup_intents/{intent}` |
| `cancel` | You can cancel a SetupIntent object when it’s in one of these statuses: requires_payment_method, requires_confirmation, or requires_action. | `POST /v1/setup_intents/{intent}/cancel` |
| `confirm` | Confirm that your customer intends to set up the current or provided payment method. | `POST /v1/setup_intents/{intent}/confirm` |
| `verify_microdeposits` | Verifies microdeposits on a SetupIntent object. | `POST /v1/setup_intents/{intent}/verify_microdeposits` |

## `stripe.shipping_rates()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of your shipping rates. | `GET /v1/shipping_rates` |
| `create` | Creates a new shipping rate object. | `POST /v1/shipping_rates` |
| `retrieve` | Returns the shipping rate object with the given ID. | `GET /v1/shipping_rates/{shipping_rate_token}` |
| `update` | Updates an existing shipping rate object. | `POST /v1/shipping_rates/{shipping_rate_token}` |

## `stripe.sigma_scheduled_query_runs()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of scheduled query runs. | `GET /v1/sigma/scheduled_query_runs` |
| `retrieve` | Retrieves the details of a scheduled query run. | `GET /v1/sigma/scheduled_query_runs/{scheduled_query_run}` |

## `stripe.sources()`

| Method | | Request |
| --- | --- | --- |
| `create` | Creates a new source object. | `POST /v1/sources` |
| `retrieve` | Retrieves an existing source object. | `GET /v1/sources/{source}` |
| `update` | Updates the specified source by setting the values of the parameters passed. | `POST /v1/sources/{source}` |
| `source_transactions` | List source transactions for a given source. | `GET /v1/sources/{source}/source_transactions` |
| `verify` | Verify a given source. | `POST /v1/sources/{source}/verify` |

## `stripe.subscription_items()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of your subscription items for a given subscription. | `GET /v1/subscription_items` |
| `create` | Adds a new item to an existing subscription. | `POST /v1/subscription_items` |
| `delete` | Deletes an item from the subscription. | `DELETE /v1/subscription_items/{item}` |
| `retrieve` | Retrieves the subscription item with the given ID. | `GET /v1/subscription_items/{item}` |
| `update` | Updates the plan or quantity of an item on a current subscription. | `POST /v1/subscription_items/{item}` |

## `stripe.subscription_schedules()`

| Method | | Request |
| --- | --- | --- |
| `list` | Retrieves the list of your subscription schedules. | `GET /v1/subscription_schedules` |
| `create` | Creates a new subscription schedule object. | `POST /v1/subscription_schedules` |
| `retrieve` | Retrieves the details of an existing subscription schedule. | `GET /v1/subscription_schedules/{schedule}` |
| `update` | Updates an existing subscription schedule. | `POST /v1/subscription_schedules/{schedule}` |
| `cancel` | Cancels a subscription schedule and its associated subscription immediately (if the subscription schedule has an active subscription). | `POST /v1/subscription_schedules/{schedule}/cancel` |
| `release` | Releases the subscription schedule immediately, which will stop scheduling of its phases, but leave any existing subscription in place. | `POST /v1/subscription_schedules/{schedule}/release` |

## `stripe.subscriptions()`

| Method | | Request |
| --- | --- | --- |
| `list` | By default, returns a list of subscriptions that have not been canceled. | `GET /v1/subscriptions` |
| `create` | Creates a new subscription on an existing customer. | `POST /v1/subscriptions` |
| `search` | Search for subscriptions you’ve previously created using Stripe’s Search Query Language. | `GET /v1/subscriptions/search` |
| `cancel` | Cancels a customer’s subscription immediately. | `DELETE /v1/subscriptions/{subscription_exposed_id}` |
| `retrieve` | Retrieves the subscription with the given ID. | `GET /v1/subscriptions/{subscription_exposed_id}` |
| `update` | Updates an existing subscription to match the specified parameters. | `POST /v1/subscriptions/{subscription_exposed_id}` |
| `delete_discount` | Removes the currently applied discount on a subscription. | `DELETE /v1/subscriptions/{subscription_exposed_id}/discount` |
| `migrate` | Upgrade the billing_mode of an existing subscription. | `POST /v1/subscriptions/{subscription}/migrate` |
| `pause` | Pauses a subscription by transitioning it to the paused status. | `POST /v1/subscriptions/{subscription}/pause` |
| `resume` | Initiates resumption of a paused subscription, optionally resetting the billing cycle anchor and creating prorations. | `POST /v1/subscriptions/{subscription}/resume` |

## `stripe.tax_associations()`

| Method | | Request |
| --- | --- | --- |
| `find` | Finds a tax association object by PaymentIntent id. | `GET /v1/tax/associations/find` |

## `stripe.tax_calculations()`

| Method | | Request |
| --- | --- | --- |
| `create` | Calculates tax based on the input and returns a Tax Calculation object. | `POST /v1/tax/calculations` |
| `retrieve` | Retrieves a Tax Calculation object, if the calculation hasn’t expired. | `GET /v1/tax/calculations/{calculation}` |
| `list_line_items` | Retrieves the line items of a tax calculation as a collection, if the calculation hasn’t expired. | `GET /v1/tax/calculations/{calculation}/line_items` |

## `stripe.tax_codes()`

| Method | | Request |
| --- | --- | --- |
| `list` | A list of all tax codes available to add to Products in order to allow specific tax calculations. | `GET /v1/tax_codes` |
| `retrieve` | Retrieves the details of an existing tax code. | `GET /v1/tax_codes/{id}` |

## `stripe.tax_ids()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of tax IDs. | `GET /v1/tax_ids` |
| `create` | Creates a new account or customer tax_id object. | `POST /v1/tax_ids` |
| `delete` | Deletes an existing account or customer tax_id object. | `DELETE /v1/tax_ids/{id}` |
| `retrieve` | Retrieves an account or customer tax_id object. | `GET /v1/tax_ids/{id}` |

## `stripe.tax_locations()`

| Method | | Request |
| --- | --- | --- |
| `list` | Retrieve a list of all tax locations. | `GET /v1/tax/locations` |
| `create` | Create a tax location to use in calculating taxes for a service, ticket, or other type of product. | `POST /v1/tax/locations` |
| `retrieve` | Fetch the details of a specific tax location using its unique identifier. | `GET /v1/tax/locations/{location}` |

## `stripe.tax_rates()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of your tax rates. | `GET /v1/tax_rates` |
| `create` | Creates a new tax rate. | `POST /v1/tax_rates` |
| `retrieve` | Retrieves a tax rate with the given ID | `GET /v1/tax_rates/{tax_rate}` |
| `update` | Updates an existing tax rate. | `POST /v1/tax_rates/{tax_rate}` |

## `stripe.tax_registrations()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of Tax Registration objects. | `GET /v1/tax/registrations` |
| `create` | Creates a new Tax Registration object. | `POST /v1/tax/registrations` |
| `retrieve` | Returns a Tax Registration object. | `GET /v1/tax/registrations/{id}` |
| `update` | Updates an existing Tax Registration object. | `POST /v1/tax/registrations/{id}` |

## `stripe.tax_settings()`

| Method | | Request |
| --- | --- | --- |
| `retrieve` | Retrieves Tax Settings for a merchant. | `GET /v1/tax/settings` |
| `update` | Updates Tax Settings parameters used in tax calculations. | `POST /v1/tax/settings` |

## `stripe.tax_transactions()`

| Method | | Request |
| --- | --- | --- |
| `create_from_calculation` | Creates a Tax Transaction from a calculation, if that calculation hasn’t expired. | `POST /v1/tax/transactions/create_from_calculation` |
| `create_reversal` | Partially or fully reverses a previously created Transaction. | `POST /v1/tax/transactions/create_reversal` |
| `retrieve` | Retrieves a Tax Transaction object. | `GET /v1/tax/transactions/{transaction}` |
| `list_line_items` | Retrieves the line items of a committed standalone transaction as a collection. | `GET /v1/tax/transactions/{transaction}/line_items` |

## `stripe.terminal_configurations()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of Configuration objects. | `GET /v1/terminal/configurations` |
| `create` | Creates a new Configuration object. | `POST /v1/terminal/configurations` |
| `delete` | Deletes a Configuration object. | `DELETE /v1/terminal/configurations/{configuration}` |
| `retrieve` | Retrieves a Configuration object. | `GET /v1/terminal/configurations/{configuration}` |
| `update` | Updates a new Configuration object. | `POST /v1/terminal/configurations/{configuration}` |

## `stripe.terminal_connection_tokens()`

| Method | | Request |
| --- | --- | --- |
| `create` | To connect to a reader the Stripe Terminal SDK needs to retrieve a short-lived connection token from Stripe, proxied through your server. | `POST /v1/terminal/connection_tokens` |

## `stripe.terminal_locations()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of Location objects. | `GET /v1/terminal/locations` |
| `create` | Creates a new Location object. | `POST /v1/terminal/locations` |
| `delete` | Deletes a Location object. | `DELETE /v1/terminal/locations/{location}` |
| `retrieve` | Retrieves a Location object. | `GET /v1/terminal/locations/{location}` |
| `update` | Updates a Location object by setting the values of the parameters passed. | `POST /v1/terminal/locations/{location}` |

## `stripe.terminal_onboarding_links()`

| Method | | Request |
| --- | --- | --- |
| `create` | Creates a new OnboardingLink object that contains a redirect_url used for onboarding onto Tap to Pay on iPhone. | `POST /v1/terminal/onboarding_links` |

## `stripe.terminal_readers()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of Reader objects. | `GET /v1/terminal/readers` |
| `create` | Creates a new Reader object. | `POST /v1/terminal/readers` |
| `delete` | Deletes a Reader object. | `DELETE /v1/terminal/readers/{reader}` |
| `retrieve` | Retrieves a Reader object. | `GET /v1/terminal/readers/{reader}` |
| `update` | Updates a Reader object by setting the values of the parameters passed. | `POST /v1/terminal/readers/{reader}` |
| `cancel_action` | Cancels the current reader action. | `POST /v1/terminal/readers/{reader}/cancel_action` |
| `collect_inputs` | Initiates an input collection flow on a Reader to display input forms and collect information from your customers. | `POST /v1/terminal/readers/{reader}/collect_inputs` |
| `collect_payment_method` | Initiates a payment flow on a Reader and updates the PaymentIntent with card details before manual confirmation. | `POST /v1/terminal/readers/{reader}/collect_payment_method` |
| `confirm_payment_intent` | Finalizes a payment on a Reader. | `POST /v1/terminal/readers/{reader}/confirm_payment_intent` |
| `process_payment_intent` | Initiates a payment flow on a Reader. | `POST /v1/terminal/readers/{reader}/process_payment_intent` |
| `process_setup_intent` | Initiates a SetupIntent flow on a Reader. | `POST /v1/terminal/readers/{reader}/process_setup_intent` |
| `refund_payment` | Initiates an in-person refund on a Reader. | `POST /v1/terminal/readers/{reader}/refund_payment` |
| `set_reader_display` | Sets the reader display to show cart details. | `POST /v1/terminal/readers/{reader}/set_reader_display` |

## `stripe.test_helpers_confirmation_tokens()`

| Method | | Request |
| --- | --- | --- |
| `create` | Creates a test mode Confirmation Token server side for your integration tests. | `POST /v1/test_helpers/confirmation_tokens` |

## `stripe.test_helpers_customers()`

| Method | | Request |
| --- | --- | --- |
| `fund_cash_balance` | Create a test incoming bank transfer | `POST /v1/test_helpers/customers/{customer}/fund_cash_balance` |

## `stripe.test_helpers_issuing_authorizations()`

| Method | | Request |
| --- | --- | --- |
| `create` | Create a test-mode authorization. | `POST /v1/test_helpers/issuing/authorizations` |
| `capture` | Capture a test-mode authorization. | `POST /v1/test_helpers/issuing/authorizations/{authorization}/capture` |
| `expire` | Expire a test-mode Authorization. | `POST /v1/test_helpers/issuing/authorizations/{authorization}/expire` |
| `finalize_amount` | Finalize the amount on an Authorization prior to capture, when the initial authorization was for an estimated amount. | `POST /v1/test_helpers/issuing/authorizations/{authorization}/finalize_amount` |
| `respond` | Respond to a fraud challenge on a testmode Issuing authorization, simulating either a confirmation of fraud or a correction of legitimacy. | `POST /v1/test_helpers/issuing/authorizations/{authorization}/fraud_challenges/respond` |
| `increment` | Increment a test-mode Authorization. | `POST /v1/test_helpers/issuing/authorizations/{authorization}/increment` |
| `reverse` | Reverse a test-mode Authorization. | `POST /v1/test_helpers/issuing/authorizations/{authorization}/reverse` |

## `stripe.test_helpers_issuing_cards()`

| Method | | Request |
| --- | --- | --- |
| `deliver_card` | Updates the shipping status of the specified Issuing Card object to delivered. | `POST /v1/test_helpers/issuing/cards/{card}/shipping/deliver` |
| `fail_card` | Updates the shipping status of the specified Issuing Card object to failure. | `POST /v1/test_helpers/issuing/cards/{card}/shipping/fail` |
| `return_card` | Updates the shipping status of the specified Issuing Card object to returned. | `POST /v1/test_helpers/issuing/cards/{card}/shipping/return` |
| `ship_card` | Updates the shipping status of the specified Issuing Card object to shipped. | `POST /v1/test_helpers/issuing/cards/{card}/shipping/ship` |
| `submit_card` | Updates the shipping status of the specified Issuing Card object to submitted. | `POST /v1/test_helpers/issuing/cards/{card}/shipping/submit` |

## `stripe.test_helpers_issuing_personalization_designs()`

| Method | | Request |
| --- | --- | --- |
| `activate` | Updates the status of the specified testmode personalization design object to active. | `POST /v1/test_helpers/issuing/personalization_designs/{personalization_design}/activate` |
| `deactivate` | Updates the status of the specified testmode personalization design object to inactive. | `POST /v1/test_helpers/issuing/personalization_designs/{personalization_design}/deactivate` |
| `reject` | Updates the status of the specified testmode personalization design object to rejected. | `POST /v1/test_helpers/issuing/personalization_designs/{personalization_design}/reject` |

## `stripe.test_helpers_issuing_transactions()`

| Method | | Request |
| --- | --- | --- |
| `create_force_capture` | Allows the user to capture an arbitrary amount, also known as a forced capture. | `POST /v1/test_helpers/issuing/transactions/create_force_capture` |
| `create_unlinked_refund` | Allows the user to refund an arbitrary amount, also known as a unlinked refund. | `POST /v1/test_helpers/issuing/transactions/create_unlinked_refund` |
| `refund` | Refund a test-mode Transaction. | `POST /v1/test_helpers/issuing/transactions/{transaction}/refund` |

## `stripe.test_helpers_refunds()`

| Method | | Request |
| --- | --- | --- |
| `expire` | Expire a refund with a status of requires_action. | `POST /v1/test_helpers/refunds/{refund}/expire` |

## `stripe.test_helpers_terminal_readers()`

| Method | | Request |
| --- | --- | --- |
| `present_payment_method` | Presents a payment method on a simulated reader. | `POST /v1/test_helpers/terminal/readers/{reader}/present_payment_method` |
| `succeed_input_collection` | Use this endpoint to trigger a successful input collection on a simulated reader. | `POST /v1/test_helpers/terminal/readers/{reader}/succeed_input_collection` |
| `timeout_input_collection` | Use this endpoint to complete an input collection with a timeout error on a simulated reader. | `POST /v1/test_helpers/terminal/readers/{reader}/timeout_input_collection` |

## `stripe.test_helpers_test_clocks()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of your test clocks. | `GET /v1/test_helpers/test_clocks` |
| `create` | Creates a new test clock that can be attached to new customers and quotes. | `POST /v1/test_helpers/test_clocks` |
| `delete` | Deletes a test clock. | `DELETE /v1/test_helpers/test_clocks/{test_clock}` |
| `retrieve` | Retrieves a test clock. | `GET /v1/test_helpers/test_clocks/{test_clock}` |
| `advance` | Starts advancing a test clock to a specified time in the future. | `POST /v1/test_helpers/test_clocks/{test_clock}/advance` |

## `stripe.test_helpers_treasury_inbound_transfers()`

| Method | | Request |
| --- | --- | --- |
| `fail` | Transitions a test InboundTransfer to the failed status. | `POST /v1/test_helpers/treasury/inbound_transfers/{id}/fail` |
| `return_inbound_transfer` | Marks the test InboundTransfer object as returned and links the InboundTransfer to a ReceivedDebit. | `POST /v1/test_helpers/treasury/inbound_transfers/{id}/return` |
| `succeed` | Transitions a test InboundTransfer to the succeeded status. | `POST /v1/test_helpers/treasury/inbound_transfers/{id}/succeed` |

## `stripe.test_helpers_treasury_outbound_payments()`

| Method | | Request |
| --- | --- | --- |
| `update` | Updates a test OutboundPayment with tracking details. | `POST /v1/test_helpers/treasury/outbound_payments/{id}` |
| `fail` | Transitions a test OutboundPayment to the failed status. | `POST /v1/test_helpers/treasury/outbound_payments/{id}/fail` |
| `post` | Transitions a test OutboundPayment to the posted status. | `POST /v1/test_helpers/treasury/outbound_payments/{id}/post` |
| `return_outbound_payment` | Transitions a test OutboundPayment to the returned status. | `POST /v1/test_helpers/treasury/outbound_payments/{id}/return` |

## `stripe.test_helpers_treasury_outbound_transfers()`

| Method | | Request |
| --- | --- | --- |
| `update` | Updates a test OutboundTransfer with tracking details. | `POST /v1/test_helpers/treasury/outbound_transfers/{outbound_transfer}` |
| `fail` | Transitions a test OutboundTransfer to the failed status. | `POST /v1/test_helpers/treasury/outbound_transfers/{outbound_transfer}/fail` |
| `post` | Transitions a test OutboundTransfer to the posted status. | `POST /v1/test_helpers/treasury/outbound_transfers/{outbound_transfer}/post` |
| `return_outbound_transfer` | Transitions a test OutboundTransfer to the returned status. | `POST /v1/test_helpers/treasury/outbound_transfers/{outbound_transfer}/return` |

## `stripe.test_helpers_treasury_received_credits()`

| Method | | Request |
| --- | --- | --- |
| `create` | Simulates a test ReceivedCredit initiated by a third party. | `POST /v1/test_helpers/treasury/received_credits` |

## `stripe.test_helpers_treasury_received_debits()`

| Method | | Request |
| --- | --- | --- |
| `create` | Simulates a test ReceivedDebit initiated by a third party. | `POST /v1/test_helpers/treasury/received_debits` |

## `stripe.three_d_secure_authentications()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of 3D Secure Authentications. | `GET /v1/three_d_secure/authentications` |
| `create` | This endpoint creates a 3DS Authentication. | `POST /v1/three_d_secure/authentications` |
| `retrieve` | This endpoint retrieves a 3DS Authentication. | `GET /v1/three_d_secure/authentications/{authentication}` |
| `cancel` | This endpoint cancels a 3DS Authentication. | `POST /v1/three_d_secure/authentications/{authentication}/cancel` |
| `submit` | This endpoint submits a 3DS Authentication. | `POST /v1/three_d_secure/authentications/{authentication}/submit` |

## `stripe.tokens()`

| Method | | Request |
| --- | --- | --- |
| `create` | Creates a single-use token that represents a bank account’s details. | `POST /v1/tokens` |
| `retrieve` | Retrieves the token with the given ID. | `GET /v1/tokens/{token}` |

## `stripe.topups()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of top-ups. | `GET /v1/topups` |
| `create` | Top up the balance of an account | `POST /v1/topups` |
| `retrieve` | Retrieves the details of a top-up that has previously been created. | `GET /v1/topups/{topup}` |
| `update` | Updates the metadata of a top-up. | `POST /v1/topups/{topup}` |
| `cancel` | Cancels a top-up. | `POST /v1/topups/{topup}/cancel` |

## `stripe.transfers()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of existing transfers sent to connected accounts. | `GET /v1/transfers` |
| `create` | To send funds from your Stripe account to a connected account, you create a new transfer object. | `POST /v1/transfers` |
| `list_reversals` | You can see a list of the reversals belonging to a specific transfer. | `GET /v1/transfers/{id}/reversals` |
| `create_reversal` | When you create a new reversal, you must specify a transfer to create it on. | `POST /v1/transfers/{id}/reversals` |
| `retrieve` | Retrieves the details of an existing transfer. | `GET /v1/transfers/{transfer}` |
| `update` | Updates the specified transfer by setting the values of the parameters passed. | `POST /v1/transfers/{transfer}` |
| `retrieve_reversal` | By default, you can see the 10 most recent reversals stored directly on the transfer object, but you can also retrieve details about a specific reversal stored on the transfer. | `GET /v1/transfers/{transfer}/reversals/{id}` |
| `update_reversal` | Updates the specified reversal by setting the values of the parameters passed. | `POST /v1/transfers/{transfer}/reversals/{id}` |

## `stripe.treasury_credit_reversals()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of CreditReversals. | `GET /v1/treasury/credit_reversals` |
| `create` | Reverses a ReceivedCredit and creates a CreditReversal object. | `POST /v1/treasury/credit_reversals` |
| `retrieve` | Retrieves the details of an existing CreditReversal by passing the unique CreditReversal ID from either the CreditReversal creation request or CreditReversal list | `GET /v1/treasury/credit_reversals/{credit_reversal}` |

## `stripe.treasury_debit_reversals()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of DebitReversals. | `GET /v1/treasury/debit_reversals` |
| `create` | Reverses a ReceivedDebit and creates a DebitReversal object. | `POST /v1/treasury/debit_reversals` |
| `retrieve` | Retrieves a DebitReversal object. | `GET /v1/treasury/debit_reversals/{debit_reversal}` |

## `stripe.treasury_financial_accounts()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of FinancialAccounts. | `GET /v1/treasury/financial_accounts` |
| `create` | Creates a new FinancialAccount. | `POST /v1/treasury/financial_accounts` |
| `retrieve` | Retrieves the details of a FinancialAccount. | `GET /v1/treasury/financial_accounts/{financial_account}` |
| `update` | Updates the details of a FinancialAccount. | `POST /v1/treasury/financial_accounts/{financial_account}` |
| `close` | Closes a FinancialAccount. | `POST /v1/treasury/financial_accounts/{financial_account}/close` |
| `retrieve_features` | Retrieves Features information associated with the FinancialAccount. | `GET /v1/treasury/financial_accounts/{financial_account}/features` |
| `update_features` | Updates the Features associated with a FinancialAccount. | `POST /v1/treasury/financial_accounts/{financial_account}/features` |

## `stripe.treasury_inbound_transfers()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of InboundTransfers sent from the specified FinancialAccount. | `GET /v1/treasury/inbound_transfers` |
| `create` | Creates an InboundTransfer. | `POST /v1/treasury/inbound_transfers` |
| `retrieve` | Retrieves the details of an existing InboundTransfer. | `GET /v1/treasury/inbound_transfers/{id}` |
| `cancel` | Cancels an InboundTransfer. | `POST /v1/treasury/inbound_transfers/{inbound_transfer}/cancel` |

## `stripe.treasury_outbound_payments()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of OutboundPayments sent from the specified FinancialAccount. | `GET /v1/treasury/outbound_payments` |
| `create` | Creates an OutboundPayment. | `POST /v1/treasury/outbound_payments` |
| `retrieve` | Retrieves the details of an existing OutboundPayment by passing the unique OutboundPayment ID from either the OutboundPayment creation request or OutboundPayment list. | `GET /v1/treasury/outbound_payments/{id}` |
| `cancel` | Cancel an OutboundPayment. | `POST /v1/treasury/outbound_payments/{id}/cancel` |

## `stripe.treasury_outbound_transfers()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of OutboundTransfers sent from the specified FinancialAccount. | `GET /v1/treasury/outbound_transfers` |
| `create` | Creates an OutboundTransfer. | `POST /v1/treasury/outbound_transfers` |
| `retrieve` | Retrieves the details of an existing OutboundTransfer by passing the unique OutboundTransfer ID from either the OutboundTransfer creation request or OutboundTransfer list. | `GET /v1/treasury/outbound_transfers/{outbound_transfer}` |
| `cancel` | An OutboundTransfer can be canceled if the funds have not yet been paid out. | `POST /v1/treasury/outbound_transfers/{outbound_transfer}/cancel` |

## `stripe.treasury_received_credits()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of ReceivedCredits. | `GET /v1/treasury/received_credits` |
| `retrieve` | Retrieves the details of an existing ReceivedCredit by passing the unique ReceivedCredit ID from the ReceivedCredit list. | `GET /v1/treasury/received_credits/{id}` |

## `stripe.treasury_received_debits()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of ReceivedDebits. | `GET /v1/treasury/received_debits` |
| `retrieve` | Retrieves the details of an existing ReceivedDebit by passing the unique ReceivedDebit ID from the ReceivedDebit list | `GET /v1/treasury/received_debits/{id}` |

## `stripe.treasury_transaction_entries()`

| Method | | Request |
| --- | --- | --- |
| `list` | Retrieves a list of TransactionEntry objects. | `GET /v1/treasury/transaction_entries` |
| `retrieve` | Retrieves a TransactionEntry object. | `GET /v1/treasury/transaction_entries/{id}` |

## `stripe.treasury_transactions()`

| Method | | Request |
| --- | --- | --- |
| `list` | Retrieves a list of Transaction objects. | `GET /v1/treasury/transactions` |
| `retrieve` | Retrieves the details of an existing Transaction. | `GET /v1/treasury/transactions/{id}` |

## `stripe.webhook_endpoints()`

| Method | | Request |
| --- | --- | --- |
| `list` | Returns a list of your webhook endpoints. | `GET /v1/webhook_endpoints` |
| `create` | A webhook endpoint must have a url and a list of enabled_events. | `POST /v1/webhook_endpoints` |
| `delete` | You can also delete webhook endpoints via the webhook endpoint management page of the Stripe dashboard. | `DELETE /v1/webhook_endpoints/{webhook_endpoint}` |
| `retrieve` | Retrieves the webhook endpoint with the given ID. | `GET /v1/webhook_endpoints/{webhook_endpoint}` |
| `update` | Updates the webhook endpoint. | `POST /v1/webhook_endpoints/{webhook_endpoint}` |
