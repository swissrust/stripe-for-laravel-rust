// Written by `tools/generate.py` from Stripe's description of its API. Don't edit it by hand.

//! Every operation of Stripe's API, by the part of the API it belongs to.

use crate::client::Stripe;

mod account;
mod account_links;
mod account_sessions;
mod accounts;
mod apple_pay_domains;
mod application_fees;
mod apps_installs;
mod apps_secrets;
mod balance;
mod balance_settings;
mod balance_transactions;
mod billing_alerts;
mod billing_credit_balance_summary;
mod billing_credit_balance_transactions;
mod billing_credit_grants;
mod billing_feedback_options;
mod billing_meter_event_adjustments;
mod billing_meter_events;
mod billing_meters;
mod billing_portal_configurations;
mod billing_portal_sessions;
mod charges;
mod checkout_sessions;
mod climate_orders;
mod climate_products;
mod climate_suppliers;
mod confirmation_tokens;
mod country_specs;
mod coupons;
mod credit_notes;
mod customer_sessions;
mod customers;
mod disputes;
mod entitlements_active_entitlements;
mod entitlements_features;
mod ephemeral_keys;
mod events;
mod exchange_rates;
mod file_links;
mod files;
mod financial_connections_accounts;
mod financial_connections_sessions;
mod financial_connections_transactions;
mod forwarding_requests;
mod identity_verification_reports;
mod identity_verification_sessions;
mod invoice_items;
mod invoice_payments;
mod invoice_rendering_templates;
mod invoices;
mod issuing_authorizations;
mod issuing_cardholders;
mod issuing_cards;
mod issuing_disputes;
mod issuing_personalization_designs;
mod issuing_physical_bundles;
mod issuing_tokens;
mod issuing_transactions;
mod mandates;
mod payment_attempt_records;
mod payment_intents;
mod payment_links;
mod payment_method_configurations;
mod payment_method_domains;
mod payment_methods;
mod payment_records;
mod payouts;
mod plans;
mod prices;
mod product_catalog_trial_offers;
mod products;
mod promotion_codes;
mod quotes;
mod radar_early_fraud_warnings;
mod radar_payment_evaluations;
mod radar_value_list_items;
mod radar_value_lists;
mod refunds;
mod reporting_report_runs;
mod reporting_report_types;
mod reviews;
mod setup_attempts;
mod setup_intents;
mod shipping_rates;
mod sigma_scheduled_query_runs;
mod sources;
mod subscription_items;
mod subscription_schedules;
mod subscriptions;
mod tax_associations;
mod tax_calculations;
mod tax_codes;
mod tax_ids;
mod tax_locations;
mod tax_rates;
mod tax_registrations;
mod tax_settings;
mod tax_transactions;
mod terminal_configurations;
mod terminal_connection_tokens;
mod terminal_locations;
mod terminal_onboarding_links;
mod terminal_readers;
mod test_helpers_confirmation_tokens;
mod test_helpers_customers;
mod test_helpers_issuing_authorizations;
mod test_helpers_issuing_cards;
mod test_helpers_issuing_personalization_designs;
mod test_helpers_issuing_transactions;
mod test_helpers_refunds;
mod test_helpers_terminal_readers;
mod test_helpers_test_clocks;
mod test_helpers_treasury_inbound_transfers;
mod test_helpers_treasury_outbound_payments;
mod test_helpers_treasury_outbound_transfers;
mod test_helpers_treasury_received_credits;
mod test_helpers_treasury_received_debits;
mod three_d_secure_authentications;
mod tokens;
mod topups;
mod transfers;
mod treasury_credit_reversals;
mod treasury_debit_reversals;
mod treasury_financial_accounts;
mod treasury_inbound_transfers;
mod treasury_outbound_payments;
mod treasury_outbound_transfers;
mod treasury_received_credits;
mod treasury_received_debits;
mod treasury_transaction_entries;
mod treasury_transactions;
mod webhook_endpoints;

pub use account::Account;
pub use account_links::AccountLinks;
pub use account_sessions::AccountSessions;
pub use accounts::Accounts;
pub use apple_pay_domains::ApplePayDomains;
pub use application_fees::ApplicationFees;
pub use apps_installs::AppsInstalls;
pub use apps_secrets::AppsSecrets;
pub use balance::Balance;
pub use balance_settings::BalanceSettings;
pub use balance_transactions::BalanceTransactions;
pub use billing_alerts::BillingAlerts;
pub use billing_credit_balance_summary::BillingCreditBalanceSummary;
pub use billing_credit_balance_transactions::BillingCreditBalanceTransactions;
pub use billing_credit_grants::BillingCreditGrants;
pub use billing_feedback_options::BillingFeedbackOptions;
pub use billing_meter_event_adjustments::BillingMeterEventAdjustments;
pub use billing_meter_events::BillingMeterEvents;
pub use billing_meters::BillingMeters;
pub use billing_portal_configurations::BillingPortalConfigurations;
pub use billing_portal_sessions::BillingPortalSessions;
pub use charges::Charges;
pub use checkout_sessions::CheckoutSessions;
pub use climate_orders::ClimateOrders;
pub use climate_products::ClimateProducts;
pub use climate_suppliers::ClimateSuppliers;
pub use confirmation_tokens::ConfirmationTokens;
pub use country_specs::CountrySpecs;
pub use coupons::Coupons;
pub use credit_notes::CreditNotes;
pub use customer_sessions::CustomerSessions;
pub use customers::Customers;
pub use disputes::Disputes;
pub use entitlements_active_entitlements::EntitlementsActiveEntitlements;
pub use entitlements_features::EntitlementsFeatures;
pub use ephemeral_keys::EphemeralKeys;
pub use events::Events;
pub use exchange_rates::ExchangeRates;
pub use file_links::FileLinks;
pub use files::Files;
pub use financial_connections_accounts::FinancialConnectionsAccounts;
pub use financial_connections_sessions::FinancialConnectionsSessions;
pub use financial_connections_transactions::FinancialConnectionsTransactions;
pub use forwarding_requests::ForwardingRequests;
pub use identity_verification_reports::IdentityVerificationReports;
pub use identity_verification_sessions::IdentityVerificationSessions;
pub use invoice_items::InvoiceItems;
pub use invoice_payments::InvoicePayments;
pub use invoice_rendering_templates::InvoiceRenderingTemplates;
pub use invoices::Invoices;
pub use issuing_authorizations::IssuingAuthorizations;
pub use issuing_cardholders::IssuingCardholders;
pub use issuing_cards::IssuingCards;
pub use issuing_disputes::IssuingDisputes;
pub use issuing_personalization_designs::IssuingPersonalizationDesigns;
pub use issuing_physical_bundles::IssuingPhysicalBundles;
pub use issuing_tokens::IssuingTokens;
pub use issuing_transactions::IssuingTransactions;
pub use mandates::Mandates;
pub use payment_attempt_records::PaymentAttemptRecords;
pub use payment_intents::PaymentIntents;
pub use payment_links::PaymentLinks;
pub use payment_method_configurations::PaymentMethodConfigurations;
pub use payment_method_domains::PaymentMethodDomains;
pub use payment_methods::PaymentMethods;
pub use payment_records::PaymentRecords;
pub use payouts::Payouts;
pub use plans::Plans;
pub use prices::Prices;
pub use product_catalog_trial_offers::ProductCatalogTrialOffers;
pub use products::Products;
pub use promotion_codes::PromotionCodes;
pub use quotes::Quotes;
pub use radar_early_fraud_warnings::RadarEarlyFraudWarnings;
pub use radar_payment_evaluations::RadarPaymentEvaluations;
pub use radar_value_list_items::RadarValueListItems;
pub use radar_value_lists::RadarValueLists;
pub use refunds::Refunds;
pub use reporting_report_runs::ReportingReportRuns;
pub use reporting_report_types::ReportingReportTypes;
pub use reviews::Reviews;
pub use setup_attempts::SetupAttempts;
pub use setup_intents::SetupIntents;
pub use shipping_rates::ShippingRates;
pub use sigma_scheduled_query_runs::SigmaScheduledQueryRuns;
pub use sources::Sources;
pub use subscription_items::SubscriptionItems;
pub use subscription_schedules::SubscriptionSchedules;
pub use subscriptions::Subscriptions;
pub use tax_associations::TaxAssociations;
pub use tax_calculations::TaxCalculations;
pub use tax_codes::TaxCodes;
pub use tax_ids::TaxIds;
pub use tax_locations::TaxLocations;
pub use tax_rates::TaxRates;
pub use tax_registrations::TaxRegistrations;
pub use tax_settings::TaxSettings;
pub use tax_transactions::TaxTransactions;
pub use terminal_configurations::TerminalConfigurations;
pub use terminal_connection_tokens::TerminalConnectionTokens;
pub use terminal_locations::TerminalLocations;
pub use terminal_onboarding_links::TerminalOnboardingLinks;
pub use terminal_readers::TerminalReaders;
pub use test_helpers_confirmation_tokens::TestHelpersConfirmationTokens;
pub use test_helpers_customers::TestHelpersCustomers;
pub use test_helpers_issuing_authorizations::TestHelpersIssuingAuthorizations;
pub use test_helpers_issuing_cards::TestHelpersIssuingCards;
pub use test_helpers_issuing_personalization_designs::TestHelpersIssuingPersonalizationDesigns;
pub use test_helpers_issuing_transactions::TestHelpersIssuingTransactions;
pub use test_helpers_refunds::TestHelpersRefunds;
pub use test_helpers_terminal_readers::TestHelpersTerminalReaders;
pub use test_helpers_test_clocks::TestHelpersTestClocks;
pub use test_helpers_treasury_inbound_transfers::TestHelpersTreasuryInboundTransfers;
pub use test_helpers_treasury_outbound_payments::TestHelpersTreasuryOutboundPayments;
pub use test_helpers_treasury_outbound_transfers::TestHelpersTreasuryOutboundTransfers;
pub use test_helpers_treasury_received_credits::TestHelpersTreasuryReceivedCredits;
pub use test_helpers_treasury_received_debits::TestHelpersTreasuryReceivedDebits;
pub use three_d_secure_authentications::ThreeDSecureAuthentications;
pub use tokens::Tokens;
pub use topups::Topups;
pub use transfers::Transfers;
pub use treasury_credit_reversals::TreasuryCreditReversals;
pub use treasury_debit_reversals::TreasuryDebitReversals;
pub use treasury_financial_accounts::TreasuryFinancialAccounts;
pub use treasury_inbound_transfers::TreasuryInboundTransfers;
pub use treasury_outbound_payments::TreasuryOutboundPayments;
pub use treasury_outbound_transfers::TreasuryOutboundTransfers;
pub use treasury_received_credits::TreasuryReceivedCredits;
pub use treasury_received_debits::TreasuryReceivedDebits;
pub use treasury_transaction_entries::TreasuryTransactionEntries;
pub use treasury_transactions::TreasuryTransactions;
pub use webhook_endpoints::WebhookEndpoints;

/// The version of Stripe's API these operations were written from.
pub const API_VERSION: &str = "2026-11-18.endive";

impl Stripe {
    /// `/v1/account`: 1 operation.
    pub fn account(&self) -> Account<'_> {
        Account(self)
    }

    /// `/v1/account_links`: 1 operation.
    pub fn account_links(&self) -> AccountLinks<'_> {
        AccountLinks(self)
    }

    /// `/v1/account_sessions`: 1 operation.
    pub fn account_sessions(&self) -> AccountSessions<'_> {
        AccountSessions(self)
    }

    /// `/v1/accounts`: 21 operations.
    pub fn accounts(&self) -> Accounts<'_> {
        Accounts(self)
    }

    /// `/v1/apple_pay/domains`: 4 operations.
    pub fn apple_pay_domains(&self) -> ApplePayDomains<'_> {
        ApplePayDomains(self)
    }

    /// `/v1/application_fees`: 6 operations.
    pub fn application_fees(&self) -> ApplicationFees<'_> {
        ApplicationFees(self)
    }

    /// `/v1/apps/installs`: 5 operations.
    pub fn apps_installs(&self) -> AppsInstalls<'_> {
        AppsInstalls(self)
    }

    /// `/v1/apps/secrets`: 4 operations.
    pub fn apps_secrets(&self) -> AppsSecrets<'_> {
        AppsSecrets(self)
    }

    /// `/v1/balance`: 1 operation.
    pub fn balance(&self) -> Balance<'_> {
        Balance(self)
    }

    /// `/v1/balance_settings`: 2 operations.
    pub fn balance_settings(&self) -> BalanceSettings<'_> {
        BalanceSettings(self)
    }

    /// `/v1/balance_transactions`: 2 operations.
    pub fn balance_transactions(&self) -> BalanceTransactions<'_> {
        BalanceTransactions(self)
    }

    /// `/v1/billing/alerts`: 6 operations.
    pub fn billing_alerts(&self) -> BillingAlerts<'_> {
        BillingAlerts(self)
    }

    /// `/v1/billing/credit_balance_summary`: 1 operation.
    pub fn billing_credit_balance_summary(&self) -> BillingCreditBalanceSummary<'_> {
        BillingCreditBalanceSummary(self)
    }

    /// `/v1/billing/credit_balance_transactions`: 2 operations.
    pub fn billing_credit_balance_transactions(&self) -> BillingCreditBalanceTransactions<'_> {
        BillingCreditBalanceTransactions(self)
    }

    /// `/v1/billing/credit_grants`: 6 operations.
    pub fn billing_credit_grants(&self) -> BillingCreditGrants<'_> {
        BillingCreditGrants(self)
    }

    /// `/v1/billing/feedback_options`: 5 operations.
    pub fn billing_feedback_options(&self) -> BillingFeedbackOptions<'_> {
        BillingFeedbackOptions(self)
    }

    /// `/v1/billing/meter_event_adjustments`: 1 operation.
    pub fn billing_meter_event_adjustments(&self) -> BillingMeterEventAdjustments<'_> {
        BillingMeterEventAdjustments(self)
    }

    /// `/v1/billing/meter_events`: 1 operation.
    pub fn billing_meter_events(&self) -> BillingMeterEvents<'_> {
        BillingMeterEvents(self)
    }

    /// `/v1/billing/meters`: 7 operations.
    pub fn billing_meters(&self) -> BillingMeters<'_> {
        BillingMeters(self)
    }

    /// `/v1/billing_portal/configurations`: 4 operations.
    pub fn billing_portal_configurations(&self) -> BillingPortalConfigurations<'_> {
        BillingPortalConfigurations(self)
    }

    /// `/v1/billing_portal/sessions`: 1 operation.
    pub fn billing_portal_sessions(&self) -> BillingPortalSessions<'_> {
        BillingPortalSessions(self)
    }

    /// `/v1/charges`: 8 operations.
    pub fn charges(&self) -> Charges<'_> {
        Charges(self)
    }

    /// `/v1/checkout/sessions`: 6 operations.
    pub fn checkout_sessions(&self) -> CheckoutSessions<'_> {
        CheckoutSessions(self)
    }

    /// `/v1/climate/orders`: 5 operations.
    pub fn climate_orders(&self) -> ClimateOrders<'_> {
        ClimateOrders(self)
    }

    /// `/v1/climate/products`: 2 operations.
    pub fn climate_products(&self) -> ClimateProducts<'_> {
        ClimateProducts(self)
    }

    /// `/v1/climate/suppliers`: 2 operations.
    pub fn climate_suppliers(&self) -> ClimateSuppliers<'_> {
        ClimateSuppliers(self)
    }

    /// `/v1/confirmation_tokens`: 1 operation.
    pub fn confirmation_tokens(&self) -> ConfirmationTokens<'_> {
        ConfirmationTokens(self)
    }

    /// `/v1/country_specs`: 2 operations.
    pub fn country_specs(&self) -> CountrySpecs<'_> {
        CountrySpecs(self)
    }

    /// `/v1/coupons`: 5 operations.
    pub fn coupons(&self) -> Coupons<'_> {
        Coupons(self)
    }

    /// `/v1/credit_notes`: 8 operations.
    pub fn credit_notes(&self) -> CreditNotes<'_> {
        CreditNotes(self)
    }

    /// `/v1/customer_sessions`: 1 operation.
    pub fn customer_sessions(&self) -> CustomerSessions<'_> {
        CustomerSessions(self)
    }

    /// `/v1/customers`: 28 operations.
    pub fn customers(&self) -> Customers<'_> {
        Customers(self)
    }

    /// `/v1/disputes`: 4 operations.
    pub fn disputes(&self) -> Disputes<'_> {
        Disputes(self)
    }

    /// `/v1/entitlements/active_entitlements`: 2 operations.
    pub fn entitlements_active_entitlements(&self) -> EntitlementsActiveEntitlements<'_> {
        EntitlementsActiveEntitlements(self)
    }

    /// `/v1/entitlements/features`: 4 operations.
    pub fn entitlements_features(&self) -> EntitlementsFeatures<'_> {
        EntitlementsFeatures(self)
    }

    /// `/v1/ephemeral_keys`: 2 operations.
    pub fn ephemeral_keys(&self) -> EphemeralKeys<'_> {
        EphemeralKeys(self)
    }

    /// `/v1/events`: 2 operations.
    pub fn events(&self) -> Events<'_> {
        Events(self)
    }

    /// `/v1/exchange_rates`: 2 operations.
    pub fn exchange_rates(&self) -> ExchangeRates<'_> {
        ExchangeRates(self)
    }

    /// `/v1/file_links`: 4 operations.
    pub fn file_links(&self) -> FileLinks<'_> {
        FileLinks(self)
    }

    /// `/v1/files`: 3 operations.
    pub fn files(&self) -> Files<'_> {
        Files(self)
    }

    /// `/v1/financial_connections/accounts`: 7 operations.
    pub fn financial_connections_accounts(&self) -> FinancialConnectionsAccounts<'_> {
        FinancialConnectionsAccounts(self)
    }

    /// `/v1/financial_connections/sessions`: 2 operations.
    pub fn financial_connections_sessions(&self) -> FinancialConnectionsSessions<'_> {
        FinancialConnectionsSessions(self)
    }

    /// `/v1/financial_connections/transactions`: 2 operations.
    pub fn financial_connections_transactions(&self) -> FinancialConnectionsTransactions<'_> {
        FinancialConnectionsTransactions(self)
    }

    /// `/v1/forwarding/requests`: 3 operations.
    pub fn forwarding_requests(&self) -> ForwardingRequests<'_> {
        ForwardingRequests(self)
    }

    /// `/v1/identity/verification_reports`: 2 operations.
    pub fn identity_verification_reports(&self) -> IdentityVerificationReports<'_> {
        IdentityVerificationReports(self)
    }

    /// `/v1/identity/verification_sessions`: 6 operations.
    pub fn identity_verification_sessions(&self) -> IdentityVerificationSessions<'_> {
        IdentityVerificationSessions(self)
    }

    /// `/v1/invoiceitems`: 5 operations.
    pub fn invoice_items(&self) -> InvoiceItems<'_> {
        InvoiceItems(self)
    }

    /// `/v1/invoice_payments`: 2 operations.
    pub fn invoice_payments(&self) -> InvoicePayments<'_> {
        InvoicePayments(self)
    }

    /// `/v1/invoice_rendering_templates`: 4 operations.
    pub fn invoice_rendering_templates(&self) -> InvoiceRenderingTemplates<'_> {
        InvoiceRenderingTemplates(self)
    }

    /// `/v1/invoices`: 18 operations.
    pub fn invoices(&self) -> Invoices<'_> {
        Invoices(self)
    }

    /// `/v1/issuing/authorizations`: 5 operations.
    pub fn issuing_authorizations(&self) -> IssuingAuthorizations<'_> {
        IssuingAuthorizations(self)
    }

    /// `/v1/issuing/cardholders`: 4 operations.
    pub fn issuing_cardholders(&self) -> IssuingCardholders<'_> {
        IssuingCardholders(self)
    }

    /// `/v1/issuing/cards`: 4 operations.
    pub fn issuing_cards(&self) -> IssuingCards<'_> {
        IssuingCards(self)
    }

    /// `/v1/issuing/disputes`: 5 operations.
    pub fn issuing_disputes(&self) -> IssuingDisputes<'_> {
        IssuingDisputes(self)
    }

    /// `/v1/issuing/personalization_designs`: 4 operations.
    pub fn issuing_personalization_designs(&self) -> IssuingPersonalizationDesigns<'_> {
        IssuingPersonalizationDesigns(self)
    }

    /// `/v1/issuing/physical_bundles`: 2 operations.
    pub fn issuing_physical_bundles(&self) -> IssuingPhysicalBundles<'_> {
        IssuingPhysicalBundles(self)
    }

    /// `/v1/issuing/tokens`: 3 operations.
    pub fn issuing_tokens(&self) -> IssuingTokens<'_> {
        IssuingTokens(self)
    }

    /// `/v1/issuing/transactions`: 3 operations.
    pub fn issuing_transactions(&self) -> IssuingTransactions<'_> {
        IssuingTransactions(self)
    }

    /// `/v1/mandates`: 1 operation.
    pub fn mandates(&self) -> Mandates<'_> {
        Mandates(self)
    }

    /// `/v1/payment_attempt_records`: 2 operations.
    pub fn payment_attempt_records(&self) -> PaymentAttemptRecords<'_> {
        PaymentAttemptRecords(self)
    }

    /// `/v1/payment_intents`: 12 operations.
    pub fn payment_intents(&self) -> PaymentIntents<'_> {
        PaymentIntents(self)
    }

    /// `/v1/payment_links`: 5 operations.
    pub fn payment_links(&self) -> PaymentLinks<'_> {
        PaymentLinks(self)
    }

    /// `/v1/payment_method_configurations`: 4 operations.
    pub fn payment_method_configurations(&self) -> PaymentMethodConfigurations<'_> {
        PaymentMethodConfigurations(self)
    }

    /// `/v1/payment_method_domains`: 5 operations.
    pub fn payment_method_domains(&self) -> PaymentMethodDomains<'_> {
        PaymentMethodDomains(self)
    }

    /// `/v1/payment_methods`: 6 operations.
    pub fn payment_methods(&self) -> PaymentMethods<'_> {
        PaymentMethods(self)
    }

    /// `/v1/payment_records`: 9 operations.
    pub fn payment_records(&self) -> PaymentRecords<'_> {
        PaymentRecords(self)
    }

    /// `/v1/payouts`: 6 operations.
    pub fn payouts(&self) -> Payouts<'_> {
        Payouts(self)
    }

    /// `/v1/plans`: 5 operations.
    pub fn plans(&self) -> Plans<'_> {
        Plans(self)
    }

    /// `/v1/prices`: 5 operations.
    pub fn prices(&self) -> Prices<'_> {
        Prices(self)
    }

    /// `/v1/product_catalog/trial_offers`: 4 operations.
    pub fn product_catalog_trial_offers(&self) -> ProductCatalogTrialOffers<'_> {
        ProductCatalogTrialOffers(self)
    }

    /// `/v1/products`: 10 operations.
    pub fn products(&self) -> Products<'_> {
        Products(self)
    }

    /// `/v1/promotion_codes`: 4 operations.
    pub fn promotion_codes(&self) -> PromotionCodes<'_> {
        PromotionCodes(self)
    }

    /// `/v1/quotes`: 10 operations.
    pub fn quotes(&self) -> Quotes<'_> {
        Quotes(self)
    }

    /// `/v1/radar/early_fraud_warnings`: 2 operations.
    pub fn radar_early_fraud_warnings(&self) -> RadarEarlyFraudWarnings<'_> {
        RadarEarlyFraudWarnings(self)
    }

    /// `/v1/radar/payment_evaluations`: 1 operation.
    pub fn radar_payment_evaluations(&self) -> RadarPaymentEvaluations<'_> {
        RadarPaymentEvaluations(self)
    }

    /// `/v1/radar/value_list_items`: 4 operations.
    pub fn radar_value_list_items(&self) -> RadarValueListItems<'_> {
        RadarValueListItems(self)
    }

    /// `/v1/radar/value_lists`: 5 operations.
    pub fn radar_value_lists(&self) -> RadarValueLists<'_> {
        RadarValueLists(self)
    }

    /// `/v1/refunds`: 5 operations.
    pub fn refunds(&self) -> Refunds<'_> {
        Refunds(self)
    }

    /// `/v1/reporting/report_runs`: 3 operations.
    pub fn reporting_report_runs(&self) -> ReportingReportRuns<'_> {
        ReportingReportRuns(self)
    }

    /// `/v1/reporting/report_types`: 2 operations.
    pub fn reporting_report_types(&self) -> ReportingReportTypes<'_> {
        ReportingReportTypes(self)
    }

    /// `/v1/reviews`: 3 operations.
    pub fn reviews(&self) -> Reviews<'_> {
        Reviews(self)
    }

    /// `/v1/setup_attempts`: 1 operation.
    pub fn setup_attempts(&self) -> SetupAttempts<'_> {
        SetupAttempts(self)
    }

    /// `/v1/setup_intents`: 7 operations.
    pub fn setup_intents(&self) -> SetupIntents<'_> {
        SetupIntents(self)
    }

    /// `/v1/shipping_rates`: 4 operations.
    pub fn shipping_rates(&self) -> ShippingRates<'_> {
        ShippingRates(self)
    }

    /// `/v1/sigma/scheduled_query_runs`: 2 operations.
    pub fn sigma_scheduled_query_runs(&self) -> SigmaScheduledQueryRuns<'_> {
        SigmaScheduledQueryRuns(self)
    }

    /// `/v1/sources`: 5 operations.
    pub fn sources(&self) -> Sources<'_> {
        Sources(self)
    }

    /// `/v1/subscription_items`: 5 operations.
    pub fn subscription_items(&self) -> SubscriptionItems<'_> {
        SubscriptionItems(self)
    }

    /// `/v1/subscription_schedules`: 6 operations.
    pub fn subscription_schedules(&self) -> SubscriptionSchedules<'_> {
        SubscriptionSchedules(self)
    }

    /// `/v1/subscriptions`: 10 operations.
    pub fn subscriptions(&self) -> Subscriptions<'_> {
        Subscriptions(self)
    }

    /// `/v1/tax/associations`: 1 operation.
    pub fn tax_associations(&self) -> TaxAssociations<'_> {
        TaxAssociations(self)
    }

    /// `/v1/tax/calculations`: 3 operations.
    pub fn tax_calculations(&self) -> TaxCalculations<'_> {
        TaxCalculations(self)
    }

    /// `/v1/tax_codes`: 2 operations.
    pub fn tax_codes(&self) -> TaxCodes<'_> {
        TaxCodes(self)
    }

    /// `/v1/tax_ids`: 4 operations.
    pub fn tax_ids(&self) -> TaxIds<'_> {
        TaxIds(self)
    }

    /// `/v1/tax/locations`: 3 operations.
    pub fn tax_locations(&self) -> TaxLocations<'_> {
        TaxLocations(self)
    }

    /// `/v1/tax_rates`: 4 operations.
    pub fn tax_rates(&self) -> TaxRates<'_> {
        TaxRates(self)
    }

    /// `/v1/tax/registrations`: 4 operations.
    pub fn tax_registrations(&self) -> TaxRegistrations<'_> {
        TaxRegistrations(self)
    }

    /// `/v1/tax/settings`: 2 operations.
    pub fn tax_settings(&self) -> TaxSettings<'_> {
        TaxSettings(self)
    }

    /// `/v1/tax/transactions`: 4 operations.
    pub fn tax_transactions(&self) -> TaxTransactions<'_> {
        TaxTransactions(self)
    }

    /// `/v1/terminal/configurations`: 5 operations.
    pub fn terminal_configurations(&self) -> TerminalConfigurations<'_> {
        TerminalConfigurations(self)
    }

    /// `/v1/terminal/connection_tokens`: 1 operation.
    pub fn terminal_connection_tokens(&self) -> TerminalConnectionTokens<'_> {
        TerminalConnectionTokens(self)
    }

    /// `/v1/terminal/locations`: 5 operations.
    pub fn terminal_locations(&self) -> TerminalLocations<'_> {
        TerminalLocations(self)
    }

    /// `/v1/terminal/onboarding_links`: 1 operation.
    pub fn terminal_onboarding_links(&self) -> TerminalOnboardingLinks<'_> {
        TerminalOnboardingLinks(self)
    }

    /// `/v1/terminal/readers`: 13 operations.
    pub fn terminal_readers(&self) -> TerminalReaders<'_> {
        TerminalReaders(self)
    }

    /// `/v1/test_helpers/confirmation_tokens`: 1 operation.
    pub fn test_helpers_confirmation_tokens(&self) -> TestHelpersConfirmationTokens<'_> {
        TestHelpersConfirmationTokens(self)
    }

    /// `/v1/test_helpers/customers`: 1 operation.
    pub fn test_helpers_customers(&self) -> TestHelpersCustomers<'_> {
        TestHelpersCustomers(self)
    }

    /// `/v1/test_helpers/issuing/authorizations`: 7 operations.
    pub fn test_helpers_issuing_authorizations(&self) -> TestHelpersIssuingAuthorizations<'_> {
        TestHelpersIssuingAuthorizations(self)
    }

    /// `/v1/test_helpers/issuing/cards`: 5 operations.
    pub fn test_helpers_issuing_cards(&self) -> TestHelpersIssuingCards<'_> {
        TestHelpersIssuingCards(self)
    }

    /// `/v1/test_helpers/issuing/personalization_designs`: 3 operations.
    pub fn test_helpers_issuing_personalization_designs(
        &self,
    ) -> TestHelpersIssuingPersonalizationDesigns<'_> {
        TestHelpersIssuingPersonalizationDesigns(self)
    }

    /// `/v1/test_helpers/issuing/transactions`: 3 operations.
    pub fn test_helpers_issuing_transactions(&self) -> TestHelpersIssuingTransactions<'_> {
        TestHelpersIssuingTransactions(self)
    }

    /// `/v1/test_helpers/refunds`: 1 operation.
    pub fn test_helpers_refunds(&self) -> TestHelpersRefunds<'_> {
        TestHelpersRefunds(self)
    }

    /// `/v1/test_helpers/terminal/readers`: 3 operations.
    pub fn test_helpers_terminal_readers(&self) -> TestHelpersTerminalReaders<'_> {
        TestHelpersTerminalReaders(self)
    }

    /// `/v1/test_helpers/test_clocks`: 5 operations.
    pub fn test_helpers_test_clocks(&self) -> TestHelpersTestClocks<'_> {
        TestHelpersTestClocks(self)
    }

    /// `/v1/test_helpers/treasury/inbound_transfers`: 3 operations.
    pub fn test_helpers_treasury_inbound_transfers(
        &self,
    ) -> TestHelpersTreasuryInboundTransfers<'_> {
        TestHelpersTreasuryInboundTransfers(self)
    }

    /// `/v1/test_helpers/treasury/outbound_payments`: 4 operations.
    pub fn test_helpers_treasury_outbound_payments(
        &self,
    ) -> TestHelpersTreasuryOutboundPayments<'_> {
        TestHelpersTreasuryOutboundPayments(self)
    }

    /// `/v1/test_helpers/treasury/outbound_transfers`: 4 operations.
    pub fn test_helpers_treasury_outbound_transfers(
        &self,
    ) -> TestHelpersTreasuryOutboundTransfers<'_> {
        TestHelpersTreasuryOutboundTransfers(self)
    }

    /// `/v1/test_helpers/treasury/received_credits`: 1 operation.
    pub fn test_helpers_treasury_received_credits(&self) -> TestHelpersTreasuryReceivedCredits<'_> {
        TestHelpersTreasuryReceivedCredits(self)
    }

    /// `/v1/test_helpers/treasury/received_debits`: 1 operation.
    pub fn test_helpers_treasury_received_debits(&self) -> TestHelpersTreasuryReceivedDebits<'_> {
        TestHelpersTreasuryReceivedDebits(self)
    }

    /// `/v1/three_d_secure/authentications`: 5 operations.
    pub fn three_d_secure_authentications(&self) -> ThreeDSecureAuthentications<'_> {
        ThreeDSecureAuthentications(self)
    }

    /// `/v1/tokens`: 2 operations.
    pub fn tokens(&self) -> Tokens<'_> {
        Tokens(self)
    }

    /// `/v1/topups`: 5 operations.
    pub fn topups(&self) -> Topups<'_> {
        Topups(self)
    }

    /// `/v1/transfers`: 8 operations.
    pub fn transfers(&self) -> Transfers<'_> {
        Transfers(self)
    }

    /// `/v1/treasury/credit_reversals`: 3 operations.
    pub fn treasury_credit_reversals(&self) -> TreasuryCreditReversals<'_> {
        TreasuryCreditReversals(self)
    }

    /// `/v1/treasury/debit_reversals`: 3 operations.
    pub fn treasury_debit_reversals(&self) -> TreasuryDebitReversals<'_> {
        TreasuryDebitReversals(self)
    }

    /// `/v1/treasury/financial_accounts`: 7 operations.
    pub fn treasury_financial_accounts(&self) -> TreasuryFinancialAccounts<'_> {
        TreasuryFinancialAccounts(self)
    }

    /// `/v1/treasury/inbound_transfers`: 4 operations.
    pub fn treasury_inbound_transfers(&self) -> TreasuryInboundTransfers<'_> {
        TreasuryInboundTransfers(self)
    }

    /// `/v1/treasury/outbound_payments`: 4 operations.
    pub fn treasury_outbound_payments(&self) -> TreasuryOutboundPayments<'_> {
        TreasuryOutboundPayments(self)
    }

    /// `/v1/treasury/outbound_transfers`: 4 operations.
    pub fn treasury_outbound_transfers(&self) -> TreasuryOutboundTransfers<'_> {
        TreasuryOutboundTransfers(self)
    }

    /// `/v1/treasury/received_credits`: 2 operations.
    pub fn treasury_received_credits(&self) -> TreasuryReceivedCredits<'_> {
        TreasuryReceivedCredits(self)
    }

    /// `/v1/treasury/received_debits`: 2 operations.
    pub fn treasury_received_debits(&self) -> TreasuryReceivedDebits<'_> {
        TreasuryReceivedDebits(self)
    }

    /// `/v1/treasury/transaction_entries`: 2 operations.
    pub fn treasury_transaction_entries(&self) -> TreasuryTransactionEntries<'_> {
        TreasuryTransactionEntries(self)
    }

    /// `/v1/treasury/transactions`: 2 operations.
    pub fn treasury_transactions(&self) -> TreasuryTransactions<'_> {
        TreasuryTransactions(self)
    }

    /// `/v1/webhook_endpoints`: 5 operations.
    pub fn webhook_endpoints(&self) -> WebhookEndpoints<'_> {
        WebhookEndpoints(self)
    }
}

/// One operation of the API.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Operation {
    /// The HTTP method.
    pub method: &'static str,
    /// The path, with its IDs in braces.
    pub path: &'static str,
    /// How it is called on [`Stripe`], such as `customers().retrieve`.
    pub call: &'static str,
    /// What it does.
    pub summary: &'static str,
}

/// Every operation.
pub const OPERATIONS: &[Operation] = &[
    Operation {
        method: "GET",
        path: "/v1/account",
        call: "account().retrieve",
        summary: "Retrieves the details of an account.",
    },
    Operation {
        method: "POST",
        path: "/v1/account_links",
        call: "account_links().create",
        summary: "Creates an AccountLink object that includes a single-use Stripe URL that the platform can redirect their user to in order to take them through the Connect Onboarding flow.",
    },
    Operation {
        method: "POST",
        path: "/v1/account_sessions",
        call: "account_sessions().create",
        summary: "Creates an AccountSession object that includes a single-use token that the platform can use on their front-end to grant client-side API access.",
    },
    Operation {
        method: "GET",
        path: "/v1/accounts",
        call: "accounts().list",
        summary: "Returns a list of accounts connected to your platform via Connect.",
    },
    Operation {
        method: "POST",
        path: "/v1/accounts",
        call: "accounts().create",
        summary: "With Connect, you can create Stripe accounts for your users.",
    },
    Operation {
        method: "DELETE",
        path: "/v1/accounts/{account}",
        call: "accounts().delete",
        summary: "With Connect, you can delete accounts you manage.",
    },
    Operation {
        method: "GET",
        path: "/v1/accounts/{account}",
        call: "accounts().retrieve",
        summary: "Retrieves the details of an account.",
    },
    Operation {
        method: "POST",
        path: "/v1/accounts/{account}",
        call: "accounts().update",
        summary: "Updates a connected account by setting the values of the parameters passed.",
    },
    Operation {
        method: "GET",
        path: "/v1/accounts/{account}/capabilities",
        call: "accounts().list_capabilities",
        summary: "Returns a list of capabilities associated with the account.",
    },
    Operation {
        method: "GET",
        path: "/v1/accounts/{account}/capabilities/{capability}",
        call: "accounts().retrieve_capability",
        summary: "Retrieves information about the specified Account Capability.",
    },
    Operation {
        method: "POST",
        path: "/v1/accounts/{account}/capabilities/{capability}",
        call: "accounts().update_capability",
        summary: "Updates an existing Account Capability.",
    },
    Operation {
        method: "GET",
        path: "/v1/accounts/{account}/external_accounts",
        call: "accounts().list_external_accounts",
        summary: "List external accounts for an account.",
    },
    Operation {
        method: "POST",
        path: "/v1/accounts/{account}/external_accounts",
        call: "accounts().create_external_account",
        summary: "Create an external account for a given account.",
    },
    Operation {
        method: "DELETE",
        path: "/v1/accounts/{account}/external_accounts/{id}",
        call: "accounts().delete_external_account",
        summary: "Delete a specified external account for a given account.",
    },
    Operation {
        method: "GET",
        path: "/v1/accounts/{account}/external_accounts/{id}",
        call: "accounts().retrieve_external_account",
        summary: "Retrieve a specified external account for a given account.",
    },
    Operation {
        method: "POST",
        path: "/v1/accounts/{account}/external_accounts/{id}",
        call: "accounts().update_external_account",
        summary: "Updates the metadata, account holder name, account holder type of a bank account belonging to a connected account and optionally sets it as the default for its currency.",
    },
    Operation {
        method: "POST",
        path: "/v1/accounts/{account}/login_links",
        call: "accounts().create_login_link",
        summary: "Creates a login link for a connected account to access the Express Dashboard.",
    },
    Operation {
        method: "GET",
        path: "/v1/accounts/{account}/persons",
        call: "accounts().list_persons",
        summary: "Returns a list of people associated with the account’s legal entity.",
    },
    Operation {
        method: "POST",
        path: "/v1/accounts/{account}/persons",
        call: "accounts().create_person",
        summary: "Creates a new person.",
    },
    Operation {
        method: "DELETE",
        path: "/v1/accounts/{account}/persons/{person}",
        call: "accounts().delete_person",
        summary: "Deletes an existing person’s relationship to the account’s legal entity.",
    },
    Operation {
        method: "GET",
        path: "/v1/accounts/{account}/persons/{person}",
        call: "accounts().retrieve_person",
        summary: "Retrieves an existing person.",
    },
    Operation {
        method: "POST",
        path: "/v1/accounts/{account}/persons/{person}",
        call: "accounts().update_person",
        summary: "Updates an existing person.",
    },
    Operation {
        method: "POST",
        path: "/v1/accounts/{account}/reject",
        call: "accounts().reject",
        summary: "With Connect, you can reject accounts that you have flagged as suspicious.",
    },
    Operation {
        method: "POST",
        path: "/v1/accounts/{account}/unreject",
        call: "accounts().unreject",
        summary: "With Connect, you can unreject accounts that you have previously rejected.",
    },
    Operation {
        method: "GET",
        path: "/v1/apple_pay/domains",
        call: "apple_pay_domains().list",
        summary: "List apple pay domains.",
    },
    Operation {
        method: "POST",
        path: "/v1/apple_pay/domains",
        call: "apple_pay_domains().create",
        summary: "Create an apple pay domain.",
    },
    Operation {
        method: "DELETE",
        path: "/v1/apple_pay/domains/{domain}",
        call: "apple_pay_domains().delete",
        summary: "Delete an apple pay domain.",
    },
    Operation {
        method: "GET",
        path: "/v1/apple_pay/domains/{domain}",
        call: "apple_pay_domains().retrieve",
        summary: "Retrieve an apple pay domain.",
    },
    Operation {
        method: "GET",
        path: "/v1/application_fees",
        call: "application_fees().list",
        summary: "Returns a list of application fees you’ve previously collected.",
    },
    Operation {
        method: "GET",
        path: "/v1/application_fees/{fee}/refunds/{id}",
        call: "application_fees().retrieve_refund",
        summary: "By default, you can see the 10 most recent refunds stored directly on the application fee object, but you can also retrieve details about a specific refund stored on the application fee.",
    },
    Operation {
        method: "POST",
        path: "/v1/application_fees/{fee}/refunds/{id}",
        call: "application_fees().update_refund",
        summary: "Updates the specified application fee refund by setting the values of the parameters passed.",
    },
    Operation {
        method: "GET",
        path: "/v1/application_fees/{id}",
        call: "application_fees().retrieve",
        summary: "Retrieves the details of an application fee that your account has collected.",
    },
    Operation {
        method: "GET",
        path: "/v1/application_fees/{id}/refunds",
        call: "application_fees().list_refunds",
        summary: "You can see a list of the refunds belonging to a specific application fee.",
    },
    Operation {
        method: "POST",
        path: "/v1/application_fees/{id}/refunds",
        call: "application_fees().create_refund",
        summary: "Refunds an application fee that has previously been collected but not yet refunded.",
    },
    Operation {
        method: "GET",
        path: "/v1/apps/installs",
        call: "apps_installs().list",
        summary: "Returns a list of app installs.",
    },
    Operation {
        method: "POST",
        path: "/v1/apps/installs",
        call: "apps_installs().create",
        summary: "Creates an app install.",
    },
    Operation {
        method: "GET",
        path: "/v1/apps/installs/{id}",
        call: "apps_installs().retrieve",
        summary: "Retrieves an app install.",
    },
    Operation {
        method: "POST",
        path: "/v1/apps/installs/{id}",
        call: "apps_installs().update",
        summary: "Reauthorizes an app install.",
    },
    Operation {
        method: "POST",
        path: "/v1/apps/installs/{id}/uninstall",
        call: "apps_installs().uninstall",
        summary: "Uninstalls an app from the account that installed it.",
    },
    Operation {
        method: "GET",
        path: "/v1/apps/secrets",
        call: "apps_secrets().list",
        summary: "List all secrets stored on the given scope.",
    },
    Operation {
        method: "POST",
        path: "/v1/apps/secrets",
        call: "apps_secrets().create",
        summary: "Create or replace a secret in the secret store.",
    },
    Operation {
        method: "POST",
        path: "/v1/apps/secrets/delete",
        call: "apps_secrets().delete_where",
        summary: "Deletes a secret from the secret store by name and scope.",
    },
    Operation {
        method: "GET",
        path: "/v1/apps/secrets/find",
        call: "apps_secrets().find",
        summary: "Finds a secret in the secret store by name and scope.",
    },
    Operation {
        method: "GET",
        path: "/v1/balance",
        call: "balance().retrieve",
        summary: "Retrieves the current account balance, based on the authentication that was used to make the request.",
    },
    Operation {
        method: "GET",
        path: "/v1/balance_settings",
        call: "balance_settings().retrieve",
        summary: "Retrieves balance settings for a given connected account.",
    },
    Operation {
        method: "POST",
        path: "/v1/balance_settings",
        call: "balance_settings().update",
        summary: "Updates balance settings for a given connected account.",
    },
    Operation {
        method: "GET",
        path: "/v1/balance_transactions",
        call: "balance_transactions().list",
        summary: "Returns a list of transactions that have contributed to the Stripe account balance (for example, charges, transfers, and so on).",
    },
    Operation {
        method: "GET",
        path: "/v1/balance_transactions/{id}",
        call: "balance_transactions().retrieve",
        summary: "Retrieves the balance transaction with the given ID.",
    },
    Operation {
        method: "GET",
        path: "/v1/billing/alerts",
        call: "billing_alerts().list",
        summary: "Lists billing active and inactive alerts",
    },
    Operation {
        method: "POST",
        path: "/v1/billing/alerts",
        call: "billing_alerts().create",
        summary: "Creates a billing alert",
    },
    Operation {
        method: "GET",
        path: "/v1/billing/alerts/{id}",
        call: "billing_alerts().retrieve",
        summary: "Retrieves a billing alert given an ID",
    },
    Operation {
        method: "POST",
        path: "/v1/billing/alerts/{id}/activate",
        call: "billing_alerts().activate",
        summary: "Reactivates this alert, allowing it to trigger again.",
    },
    Operation {
        method: "POST",
        path: "/v1/billing/alerts/{id}/archive",
        call: "billing_alerts().archive",
        summary: "Archives this alert, removing it from the list view and APIs.",
    },
    Operation {
        method: "POST",
        path: "/v1/billing/alerts/{id}/deactivate",
        call: "billing_alerts().deactivate",
        summary: "Deactivates this alert, preventing it from triggering.",
    },
    Operation {
        method: "GET",
        path: "/v1/billing/credit_balance_summary",
        call: "billing_credit_balance_summary().retrieve",
        summary: "Retrieves the credit balance summary for a customer.",
    },
    Operation {
        method: "GET",
        path: "/v1/billing/credit_balance_transactions",
        call: "billing_credit_balance_transactions().list",
        summary: "Retrieve a list of credit balance transactions.",
    },
    Operation {
        method: "GET",
        path: "/v1/billing/credit_balance_transactions/{id}",
        call: "billing_credit_balance_transactions().retrieve",
        summary: "Retrieves a credit balance transaction.",
    },
    Operation {
        method: "GET",
        path: "/v1/billing/credit_grants",
        call: "billing_credit_grants().list",
        summary: "Retrieve a list of credit grants.",
    },
    Operation {
        method: "POST",
        path: "/v1/billing/credit_grants",
        call: "billing_credit_grants().create",
        summary: "Creates a credit grant.",
    },
    Operation {
        method: "GET",
        path: "/v1/billing/credit_grants/{id}",
        call: "billing_credit_grants().retrieve",
        summary: "Retrieves a credit grant.",
    },
    Operation {
        method: "POST",
        path: "/v1/billing/credit_grants/{id}",
        call: "billing_credit_grants().update",
        summary: "Updates a credit grant.",
    },
    Operation {
        method: "POST",
        path: "/v1/billing/credit_grants/{id}/expire",
        call: "billing_credit_grants().expire",
        summary: "Expires a credit grant.",
    },
    Operation {
        method: "POST",
        path: "/v1/billing/credit_grants/{id}/void",
        call: "billing_credit_grants().void_grant",
        summary: "Voids a credit grant.",
    },
    Operation {
        method: "GET",
        path: "/v1/billing/feedback_options",
        call: "billing_feedback_options().list",
        summary: "Returns a list of your feedback options.",
    },
    Operation {
        method: "POST",
        path: "/v1/billing/feedback_options",
        call: "billing_feedback_options().create",
        summary: "Creates a new feedback option.",
    },
    Operation {
        method: "GET",
        path: "/v1/billing/feedback_options/{id}",
        call: "billing_feedback_options().retrieve",
        summary: "Retrieves a feedback option object given an ID.",
    },
    Operation {
        method: "POST",
        path: "/v1/billing/feedback_options/{id}",
        call: "billing_feedback_options().update",
        summary: "Updates the description of an existing feedback option.",
    },
    Operation {
        method: "POST",
        path: "/v1/billing/feedback_options/{id}/deactivate",
        call: "billing_feedback_options().deactivate",
        summary: "Deactivates a feedback option.",
    },
    Operation {
        method: "POST",
        path: "/v1/billing/meter_event_adjustments",
        call: "billing_meter_event_adjustments().create",
        summary: "Creates a billing meter event adjustment.",
    },
    Operation {
        method: "POST",
        path: "/v1/billing/meter_events",
        call: "billing_meter_events().create",
        summary: "Creates a billing meter event.",
    },
    Operation {
        method: "GET",
        path: "/v1/billing/meters",
        call: "billing_meters().list",
        summary: "Retrieve a list of billing meters.",
    },
    Operation {
        method: "POST",
        path: "/v1/billing/meters",
        call: "billing_meters().create",
        summary: "Creates a billing meter.",
    },
    Operation {
        method: "GET",
        path: "/v1/billing/meters/{id}",
        call: "billing_meters().retrieve",
        summary: "Retrieves a billing meter given an ID.",
    },
    Operation {
        method: "POST",
        path: "/v1/billing/meters/{id}",
        call: "billing_meters().update",
        summary: "Updates a billing meter.",
    },
    Operation {
        method: "POST",
        path: "/v1/billing/meters/{id}/deactivate",
        call: "billing_meters().deactivate",
        summary: "When a meter is deactivated, no more meter events will be accepted for this meter.",
    },
    Operation {
        method: "GET",
        path: "/v1/billing/meters/{id}/event_summaries",
        call: "billing_meters().list_event_summaries",
        summary: "Retrieve a list of billing meter event summaries.",
    },
    Operation {
        method: "POST",
        path: "/v1/billing/meters/{id}/reactivate",
        call: "billing_meters().reactivate",
        summary: "When a meter is reactivated, events for this meter can be accepted and you can attach the meter to a price.",
    },
    Operation {
        method: "GET",
        path: "/v1/billing_portal/configurations",
        call: "billing_portal_configurations().list",
        summary: "Returns a list of configurations that describe the functionality of the customer portal.",
    },
    Operation {
        method: "POST",
        path: "/v1/billing_portal/configurations",
        call: "billing_portal_configurations().create",
        summary: "Creates a configuration that describes the functionality and behavior of a PortalSession",
    },
    Operation {
        method: "GET",
        path: "/v1/billing_portal/configurations/{configuration}",
        call: "billing_portal_configurations().retrieve",
        summary: "Retrieves a configuration that describes the functionality of the customer portal.",
    },
    Operation {
        method: "POST",
        path: "/v1/billing_portal/configurations/{configuration}",
        call: "billing_portal_configurations().update",
        summary: "Updates a configuration that describes the functionality of the customer portal.",
    },
    Operation {
        method: "POST",
        path: "/v1/billing_portal/sessions",
        call: "billing_portal_sessions().create",
        summary: "Creates a session of the customer portal.",
    },
    Operation {
        method: "GET",
        path: "/v1/charges",
        call: "charges().list",
        summary: "Returns a list of charges you’ve previously created.",
    },
    Operation {
        method: "POST",
        path: "/v1/charges",
        call: "charges().create",
        summary: "This method is deprecated and will be removed soon.",
    },
    Operation {
        method: "GET",
        path: "/v1/charges/search",
        call: "charges().search",
        summary: "Search for charges you’ve previously created using Stripe’s Search Query Language.",
    },
    Operation {
        method: "GET",
        path: "/v1/charges/{charge}",
        call: "charges().retrieve",
        summary: "Retrieves the details of a charge that has previously been created.",
    },
    Operation {
        method: "POST",
        path: "/v1/charges/{charge}",
        call: "charges().update",
        summary: "Updates the specified charge by setting the values of the parameters passed.",
    },
    Operation {
        method: "POST",
        path: "/v1/charges/{charge}/capture",
        call: "charges().capture",
        summary: "This method is deprecated and will be removed soon.",
    },
    Operation {
        method: "GET",
        path: "/v1/charges/{charge}/refunds",
        call: "charges().list_refunds",
        summary: "You can see a list of the refunds belonging to a specific charge.",
    },
    Operation {
        method: "GET",
        path: "/v1/charges/{charge}/refunds/{refund}",
        call: "charges().retrieve_refund",
        summary: "Retrieves the details of an existing refund.",
    },
    Operation {
        method: "GET",
        path: "/v1/checkout/sessions",
        call: "checkout_sessions().list",
        summary: "Returns a list of Checkout Sessions.",
    },
    Operation {
        method: "POST",
        path: "/v1/checkout/sessions",
        call: "checkout_sessions().create",
        summary: "Creates a Checkout Session object.",
    },
    Operation {
        method: "GET",
        path: "/v1/checkout/sessions/{session}",
        call: "checkout_sessions().retrieve",
        summary: "Retrieves a Checkout Session object.",
    },
    Operation {
        method: "POST",
        path: "/v1/checkout/sessions/{session}",
        call: "checkout_sessions().update",
        summary: "Updates a Checkout Session object.",
    },
    Operation {
        method: "POST",
        path: "/v1/checkout/sessions/{session}/expire",
        call: "checkout_sessions().expire",
        summary: "A Checkout Session can be expired when it is in one of these statuses: open After it expires, a customer can’t complete a Checkout Session and customers loading the Checkout Session see a message saying the Checkout Session is expired.",
    },
    Operation {
        method: "GET",
        path: "/v1/checkout/sessions/{session}/line_items",
        call: "checkout_sessions().list_line_items",
        summary: "When retrieving a Checkout Session, there is an includable line_items property containing the first handful of those items.",
    },
    Operation {
        method: "GET",
        path: "/v1/climate/orders",
        call: "climate_orders().list",
        summary: "Lists all Climate order objects.",
    },
    Operation {
        method: "POST",
        path: "/v1/climate/orders",
        call: "climate_orders().create",
        summary: "Creates a Climate order object for a given Climate product.",
    },
    Operation {
        method: "GET",
        path: "/v1/climate/orders/{order}",
        call: "climate_orders().retrieve",
        summary: "Retrieves the details of a Climate order object with the given ID.",
    },
    Operation {
        method: "POST",
        path: "/v1/climate/orders/{order}",
        call: "climate_orders().update",
        summary: "Updates the specified order by setting the values of the parameters passed.",
    },
    Operation {
        method: "POST",
        path: "/v1/climate/orders/{order}/cancel",
        call: "climate_orders().cancel",
        summary: "Cancels a Climate order.",
    },
    Operation {
        method: "GET",
        path: "/v1/climate/products",
        call: "climate_products().list",
        summary: "Lists all available Climate product objects.",
    },
    Operation {
        method: "GET",
        path: "/v1/climate/products/{product}",
        call: "climate_products().retrieve",
        summary: "Retrieves the details of a Climate product with the given ID.",
    },
    Operation {
        method: "GET",
        path: "/v1/climate/suppliers",
        call: "climate_suppliers().list",
        summary: "Lists all available Climate supplier objects.",
    },
    Operation {
        method: "GET",
        path: "/v1/climate/suppliers/{supplier}",
        call: "climate_suppliers().retrieve",
        summary: "Retrieves a Climate supplier object.",
    },
    Operation {
        method: "GET",
        path: "/v1/confirmation_tokens/{confirmation_token}",
        call: "confirmation_tokens().retrieve",
        summary: "Retrieves an existing ConfirmationToken object",
    },
    Operation {
        method: "GET",
        path: "/v1/country_specs",
        call: "country_specs().list",
        summary: "Lists all Country Spec objects available in the API.",
    },
    Operation {
        method: "GET",
        path: "/v1/country_specs/{country}",
        call: "country_specs().retrieve",
        summary: "Returns a Country Spec for a given Country code.",
    },
    Operation {
        method: "GET",
        path: "/v1/coupons",
        call: "coupons().list",
        summary: "Returns a list of your coupons.",
    },
    Operation {
        method: "POST",
        path: "/v1/coupons",
        call: "coupons().create",
        summary: "You can create coupons easily via the coupon management page of the Stripe dashboard.",
    },
    Operation {
        method: "DELETE",
        path: "/v1/coupons/{coupon}",
        call: "coupons().delete",
        summary: "You can delete coupons via the coupon management page of the Stripe dashboard.",
    },
    Operation {
        method: "GET",
        path: "/v1/coupons/{coupon}",
        call: "coupons().retrieve",
        summary: "Retrieves the coupon with the given ID.",
    },
    Operation {
        method: "POST",
        path: "/v1/coupons/{coupon}",
        call: "coupons().update",
        summary: "Updates the metadata of a coupon.",
    },
    Operation {
        method: "GET",
        path: "/v1/credit_notes",
        call: "credit_notes().list",
        summary: "Returns a list of credit notes.",
    },
    Operation {
        method: "POST",
        path: "/v1/credit_notes",
        call: "credit_notes().create",
        summary: "Issue a credit note to adjust the amount of a finalized invoice.",
    },
    Operation {
        method: "GET",
        path: "/v1/credit_notes/preview",
        call: "credit_notes().preview",
        summary: "Get a preview of a credit note without creating it.",
    },
    Operation {
        method: "GET",
        path: "/v1/credit_notes/preview/lines",
        call: "credit_notes().preview_lines",
        summary: "When retrieving a credit note preview, you’ll get a lines property containing the first handful of those items.",
    },
    Operation {
        method: "GET",
        path: "/v1/credit_notes/{credit_note}/lines",
        call: "credit_notes().list_lines",
        summary: "When retrieving a credit note, you’ll get a lines property containing the first handful of those items.",
    },
    Operation {
        method: "GET",
        path: "/v1/credit_notes/{id}",
        call: "credit_notes().retrieve",
        summary: "Retrieves the credit note object with the given identifier.",
    },
    Operation {
        method: "POST",
        path: "/v1/credit_notes/{id}",
        call: "credit_notes().update",
        summary: "Updates an existing credit note.",
    },
    Operation {
        method: "POST",
        path: "/v1/credit_notes/{id}/void",
        call: "credit_notes().void_credit_note",
        summary: "Marks a credit note as void.",
    },
    Operation {
        method: "POST",
        path: "/v1/customer_sessions",
        call: "customer_sessions().create",
        summary: "Creates a Customer Session object that includes a single-use client secret that you can use on your front-end to grant client-side API access for certain customer resources.",
    },
    Operation {
        method: "GET",
        path: "/v1/customers",
        call: "customers().list",
        summary: "Returns a list of your customers.",
    },
    Operation {
        method: "POST",
        path: "/v1/customers",
        call: "customers().create",
        summary: "Creates a new customer object.",
    },
    Operation {
        method: "GET",
        path: "/v1/customers/search",
        call: "customers().search",
        summary: "Search for customers you’ve previously created using Stripe’s Search Query Language.",
    },
    Operation {
        method: "DELETE",
        path: "/v1/customers/{customer}",
        call: "customers().delete",
        summary: "Permanently deletes a customer.",
    },
    Operation {
        method: "GET",
        path: "/v1/customers/{customer}",
        call: "customers().retrieve",
        summary: "Retrieves a Customer object.",
    },
    Operation {
        method: "POST",
        path: "/v1/customers/{customer}",
        call: "customers().update",
        summary: "Updates the specified customer by setting the values of the parameters passed.",
    },
    Operation {
        method: "GET",
        path: "/v1/customers/{customer}/balance_transactions",
        call: "customers().list_balance_transactions",
        summary: "Returns a list of transactions that updated the customer’s balances.",
    },
    Operation {
        method: "POST",
        path: "/v1/customers/{customer}/balance_transactions",
        call: "customers().create_balance_transaction",
        summary: "Creates an immutable transaction that updates the customer’s credit balance.",
    },
    Operation {
        method: "GET",
        path: "/v1/customers/{customer}/balance_transactions/{transaction}",
        call: "customers().retrieve_balance_transaction",
        summary: "Retrieves a specific customer balance transaction that updated the customer’s balances.",
    },
    Operation {
        method: "POST",
        path: "/v1/customers/{customer}/balance_transactions/{transaction}",
        call: "customers().update_balance_transaction",
        summary: "Most credit balance transaction fields are immutable, but you may update its description and metadata.",
    },
    Operation {
        method: "GET",
        path: "/v1/customers/{customer}/cash_balance",
        call: "customers().retrieve_cash_balance",
        summary: "Retrieves a customer’s cash balance.",
    },
    Operation {
        method: "POST",
        path: "/v1/customers/{customer}/cash_balance",
        call: "customers().update_cash_balance",
        summary: "Changes the settings on a customer’s cash balance.",
    },
    Operation {
        method: "GET",
        path: "/v1/customers/{customer}/cash_balance_transactions",
        call: "customers().list_cash_balance_transactions",
        summary: "Returns a list of transactions that modified the customer’s cash balance.",
    },
    Operation {
        method: "GET",
        path: "/v1/customers/{customer}/cash_balance_transactions/{transaction}",
        call: "customers().retrieve_cash_balance_transaction",
        summary: "Retrieves a specific cash balance transaction, which updated the customer’s cash balance.",
    },
    Operation {
        method: "DELETE",
        path: "/v1/customers/{customer}/discount",
        call: "customers().delete_discount",
        summary: "Removes the currently applied discount on a customer.",
    },
    Operation {
        method: "POST",
        path: "/v1/customers/{customer}/funding_instructions",
        call: "customers().create_funding_instructions",
        summary: "Retrieve funding instructions for a customer cash balance.",
    },
    Operation {
        method: "GET",
        path: "/v1/customers/{customer}/payment_methods",
        call: "customers().list_payment_methods",
        summary: "Returns a list of PaymentMethods for a given Customer",
    },
    Operation {
        method: "GET",
        path: "/v1/customers/{customer}/payment_methods/{payment_method}",
        call: "customers().retrieve_payment_method",
        summary: "Retrieves a PaymentMethod object for a given Customer.",
    },
    Operation {
        method: "GET",
        path: "/v1/customers/{customer}/sources",
        call: "customers().list_sources",
        summary: "List sources for a specified customer.",
    },
    Operation {
        method: "POST",
        path: "/v1/customers/{customer}/sources",
        call: "customers().create_source",
        summary: "When you create a new credit card, you must specify a customer or recipient on which to create it.",
    },
    Operation {
        method: "DELETE",
        path: "/v1/customers/{customer}/sources/{id}",
        call: "customers().delete_source",
        summary: "Delete a specified source for a given customer.",
    },
    Operation {
        method: "GET",
        path: "/v1/customers/{customer}/sources/{id}",
        call: "customers().retrieve_source",
        summary: "Retrieve a specified source for a given customer.",
    },
    Operation {
        method: "POST",
        path: "/v1/customers/{customer}/sources/{id}",
        call: "customers().update_source",
        summary: "Update a specified source for a given customer.",
    },
    Operation {
        method: "POST",
        path: "/v1/customers/{customer}/sources/{id}/verify",
        call: "customers().verify_source",
        summary: "Verify a specified bank account for a given customer.",
    },
    Operation {
        method: "GET",
        path: "/v1/customers/{customer}/tax_ids",
        call: "customers().list_tax_ids",
        summary: "Returns a list of tax IDs for a customer.",
    },
    Operation {
        method: "POST",
        path: "/v1/customers/{customer}/tax_ids",
        call: "customers().create_tax_id",
        summary: "Creates a new tax_id object for a customer.",
    },
    Operation {
        method: "DELETE",
        path: "/v1/customers/{customer}/tax_ids/{id}",
        call: "customers().delete_tax_id",
        summary: "Deletes an existing tax_id object.",
    },
    Operation {
        method: "GET",
        path: "/v1/customers/{customer}/tax_ids/{id}",
        call: "customers().retrieve_tax_id",
        summary: "Retrieves the tax_id object with the given identifier.",
    },
    Operation {
        method: "GET",
        path: "/v1/disputes",
        call: "disputes().list",
        summary: "Returns a list of your disputes.",
    },
    Operation {
        method: "GET",
        path: "/v1/disputes/{dispute}",
        call: "disputes().retrieve",
        summary: "Retrieves the dispute with the given ID.",
    },
    Operation {
        method: "POST",
        path: "/v1/disputes/{dispute}",
        call: "disputes().update",
        summary: "When you get a dispute, contacting your customer is always the best first step.",
    },
    Operation {
        method: "POST",
        path: "/v1/disputes/{dispute}/close",
        call: "disputes().close",
        summary: "Closing the dispute for a charge indicates that you do not have any evidence to submit and are essentially dismissing the dispute (accepting it), acknowledging it as lost.",
    },
    Operation {
        method: "GET",
        path: "/v1/entitlements/active_entitlements",
        call: "entitlements_active_entitlements().list",
        summary: "Retrieve a list of active entitlements for a customer",
    },
    Operation {
        method: "GET",
        path: "/v1/entitlements/active_entitlements/{id}",
        call: "entitlements_active_entitlements().retrieve",
        summary: "Retrieve an active entitlement",
    },
    Operation {
        method: "GET",
        path: "/v1/entitlements/features",
        call: "entitlements_features().list",
        summary: "Retrieve a list of features",
    },
    Operation {
        method: "POST",
        path: "/v1/entitlements/features",
        call: "entitlements_features().create",
        summary: "Creates a feature",
    },
    Operation {
        method: "GET",
        path: "/v1/entitlements/features/{id}",
        call: "entitlements_features().retrieve",
        summary: "Retrieves a feature",
    },
    Operation {
        method: "POST",
        path: "/v1/entitlements/features/{id}",
        call: "entitlements_features().update",
        summary: "Update a feature’s metadata or permanently deactivate it.",
    },
    Operation {
        method: "POST",
        path: "/v1/ephemeral_keys",
        call: "ephemeral_keys().create",
        summary: "Creates a short-lived API key for a given resource.",
    },
    Operation {
        method: "DELETE",
        path: "/v1/ephemeral_keys/{key}",
        call: "ephemeral_keys().delete",
        summary: "Invalidates a short-lived API key for a given resource.",
    },
    Operation {
        method: "GET",
        path: "/v1/events",
        call: "events().list",
        summary: "List events, going back up to 30 days.",
    },
    Operation {
        method: "GET",
        path: "/v1/events/{id}",
        call: "events().retrieve",
        summary: "Retrieves the details of an event if it was created in the last 30 days.",
    },
    Operation {
        method: "GET",
        path: "/v1/exchange_rates",
        call: "exchange_rates().list",
        summary: "[Deprecated] The ExchangeRate APIs are deprecated.",
    },
    Operation {
        method: "GET",
        path: "/v1/exchange_rates/{rate_id}",
        call: "exchange_rates().retrieve",
        summary: "[Deprecated] The ExchangeRate APIs are deprecated.",
    },
    Operation {
        method: "GET",
        path: "/v1/file_links",
        call: "file_links().list",
        summary: "Returns a list of file links.",
    },
    Operation {
        method: "POST",
        path: "/v1/file_links",
        call: "file_links().create",
        summary: "Creates a new file link object.",
    },
    Operation {
        method: "GET",
        path: "/v1/file_links/{link}",
        call: "file_links().retrieve",
        summary: "Retrieves the file link with the given ID.",
    },
    Operation {
        method: "POST",
        path: "/v1/file_links/{link}",
        call: "file_links().update",
        summary: "Updates an existing file link object.",
    },
    Operation {
        method: "GET",
        path: "/v1/files",
        call: "files().list",
        summary: "Returns a list of the files that your account has access to.",
    },
    Operation {
        method: "POST",
        path: "/v1/files",
        call: "files().create",
        summary: "To upload a file to Stripe, you need to send a request of type multipart/form-data.",
    },
    Operation {
        method: "GET",
        path: "/v1/files/{file}",
        call: "files().retrieve",
        summary: "Retrieves the details of an existing file object.",
    },
    Operation {
        method: "GET",
        path: "/v1/financial_connections/accounts",
        call: "financial_connections_accounts().list",
        summary: "Returns a list of Financial Connections Account objects.",
    },
    Operation {
        method: "GET",
        path: "/v1/financial_connections/accounts/{account}",
        call: "financial_connections_accounts().retrieve",
        summary: "Retrieves the details of a Financial Connections Account.",
    },
    Operation {
        method: "POST",
        path: "/v1/financial_connections/accounts/{account}/disconnect",
        call: "financial_connections_accounts().disconnect",
        summary: "Disables your access to a Financial Connections Account.",
    },
    Operation {
        method: "GET",
        path: "/v1/financial_connections/accounts/{account}/owners",
        call: "financial_connections_accounts().list_owners",
        summary: "Lists all owners for a given Account",
    },
    Operation {
        method: "POST",
        path: "/v1/financial_connections/accounts/{account}/refresh",
        call: "financial_connections_accounts().refresh",
        summary: "Refreshes the data associated with a Financial Connections Account.",
    },
    Operation {
        method: "POST",
        path: "/v1/financial_connections/accounts/{account}/subscribe",
        call: "financial_connections_accounts().subscribe",
        summary: "Subscribes to periodic refreshes of data associated with a Financial Connections Account.",
    },
    Operation {
        method: "POST",
        path: "/v1/financial_connections/accounts/{account}/unsubscribe",
        call: "financial_connections_accounts().unsubscribe",
        summary: "Unsubscribes from periodic refreshes of data associated with a Financial Connections Account.",
    },
    Operation {
        method: "POST",
        path: "/v1/financial_connections/sessions",
        call: "financial_connections_sessions().create",
        summary: "To launch the Financial Connections authorization flow, create a Session.",
    },
    Operation {
        method: "GET",
        path: "/v1/financial_connections/sessions/{session}",
        call: "financial_connections_sessions().retrieve",
        summary: "Retrieves the details of a Financial Connections Session",
    },
    Operation {
        method: "GET",
        path: "/v1/financial_connections/transactions",
        call: "financial_connections_transactions().list",
        summary: "Returns a list of Financial Connections Transaction objects.",
    },
    Operation {
        method: "GET",
        path: "/v1/financial_connections/transactions/{transaction}",
        call: "financial_connections_transactions().retrieve",
        summary: "Retrieves the details of a Financial Connections Transaction",
    },
    Operation {
        method: "GET",
        path: "/v1/forwarding/requests",
        call: "forwarding_requests().list",
        summary: "Lists all ForwardingRequest objects.",
    },
    Operation {
        method: "POST",
        path: "/v1/forwarding/requests",
        call: "forwarding_requests().create",
        summary: "Creates a ForwardingRequest object.",
    },
    Operation {
        method: "GET",
        path: "/v1/forwarding/requests/{id}",
        call: "forwarding_requests().retrieve",
        summary: "Retrieves a ForwardingRequest object.",
    },
    Operation {
        method: "GET",
        path: "/v1/identity/verification_reports",
        call: "identity_verification_reports().list",
        summary: "List all verification reports.",
    },
    Operation {
        method: "GET",
        path: "/v1/identity/verification_reports/{report}",
        call: "identity_verification_reports().retrieve",
        summary: "Retrieves an existing VerificationReport",
    },
    Operation {
        method: "GET",
        path: "/v1/identity/verification_sessions",
        call: "identity_verification_sessions().list",
        summary: "Returns a list of VerificationSessions",
    },
    Operation {
        method: "POST",
        path: "/v1/identity/verification_sessions",
        call: "identity_verification_sessions().create",
        summary: "Creates a VerificationSession object.",
    },
    Operation {
        method: "GET",
        path: "/v1/identity/verification_sessions/{session}",
        call: "identity_verification_sessions().retrieve",
        summary: "Retrieves the details of a VerificationSession that was previously created.",
    },
    Operation {
        method: "POST",
        path: "/v1/identity/verification_sessions/{session}",
        call: "identity_verification_sessions().update",
        summary: "Updates a VerificationSession object.",
    },
    Operation {
        method: "POST",
        path: "/v1/identity/verification_sessions/{session}/cancel",
        call: "identity_verification_sessions().cancel",
        summary: "A VerificationSession object can be canceled when it is in requires_input status.",
    },
    Operation {
        method: "POST",
        path: "/v1/identity/verification_sessions/{session}/redact",
        call: "identity_verification_sessions().redact",
        summary: "Redact a VerificationSession to remove all collected information from Stripe.",
    },
    Operation {
        method: "GET",
        path: "/v1/invoiceitems",
        call: "invoice_items().list",
        summary: "Returns a list of your invoice items.",
    },
    Operation {
        method: "POST",
        path: "/v1/invoiceitems",
        call: "invoice_items().create",
        summary: "Creates an item to be added to a draft invoice (up to 250 items per invoice).",
    },
    Operation {
        method: "DELETE",
        path: "/v1/invoiceitems/{invoiceitem}",
        call: "invoice_items().delete",
        summary: "Deletes an invoice item, removing it from an invoice.",
    },
    Operation {
        method: "GET",
        path: "/v1/invoiceitems/{invoiceitem}",
        call: "invoice_items().retrieve",
        summary: "Retrieves the invoice item with the given ID.",
    },
    Operation {
        method: "POST",
        path: "/v1/invoiceitems/{invoiceitem}",
        call: "invoice_items().update",
        summary: "Updates the amount or description of an invoice item on an upcoming invoice.",
    },
    Operation {
        method: "GET",
        path: "/v1/invoice_payments",
        call: "invoice_payments().list",
        summary: "When retrieving an invoice, there is an includable payments property containing the first handful of those items.",
    },
    Operation {
        method: "GET",
        path: "/v1/invoice_payments/{invoice_payment}",
        call: "invoice_payments().retrieve",
        summary: "Retrieves the invoice payment with the given ID.",
    },
    Operation {
        method: "GET",
        path: "/v1/invoice_rendering_templates",
        call: "invoice_rendering_templates().list",
        summary: "List all templates, ordered by creation date, with the most recently created template appearing first.",
    },
    Operation {
        method: "GET",
        path: "/v1/invoice_rendering_templates/{template}",
        call: "invoice_rendering_templates().retrieve",
        summary: "Retrieves an invoice rendering template with the given ID.",
    },
    Operation {
        method: "POST",
        path: "/v1/invoice_rendering_templates/{template}/archive",
        call: "invoice_rendering_templates().archive",
        summary: "Updates the status of an invoice rendering template to ‘archived’ so no new Stripe objects (customers, invoices, etc.) can reference it.",
    },
    Operation {
        method: "POST",
        path: "/v1/invoice_rendering_templates/{template}/unarchive",
        call: "invoice_rendering_templates().unarchive",
        summary: "Unarchive an invoice rendering template so it can be used on new Stripe objects again.",
    },
    Operation {
        method: "GET",
        path: "/v1/invoices",
        call: "invoices().list",
        summary: "You can list all invoices, or list the invoices for a specific customer.",
    },
    Operation {
        method: "POST",
        path: "/v1/invoices",
        call: "invoices().create",
        summary: "This endpoint creates a draft invoice for a given customer.",
    },
    Operation {
        method: "POST",
        path: "/v1/invoices/create_preview",
        call: "invoices().create_preview",
        summary: "At any time, you can preview the upcoming invoice for a subscription or subscription schedule.",
    },
    Operation {
        method: "GET",
        path: "/v1/invoices/search",
        call: "invoices().search",
        summary: "Search for invoices you’ve previously created using Stripe’s Search Query Language.",
    },
    Operation {
        method: "DELETE",
        path: "/v1/invoices/{invoice}",
        call: "invoices().delete",
        summary: "Permanently deletes a one-off invoice draft.",
    },
    Operation {
        method: "GET",
        path: "/v1/invoices/{invoice}",
        call: "invoices().retrieve",
        summary: "Retrieves the invoice with the given ID.",
    },
    Operation {
        method: "POST",
        path: "/v1/invoices/{invoice}",
        call: "invoices().update",
        summary: "Draft invoices are fully editable.",
    },
    Operation {
        method: "POST",
        path: "/v1/invoices/{invoice}/add_lines",
        call: "invoices().add_lines",
        summary: "Adds multiple line items to an invoice.",
    },
    Operation {
        method: "POST",
        path: "/v1/invoices/{invoice}/attach_payment",
        call: "invoices().attach_payment",
        summary: "Attaches a PaymentIntent or an Out of Band Payment to the invoice, adding it to the list of payments.",
    },
    Operation {
        method: "POST",
        path: "/v1/invoices/{invoice}/finalize",
        call: "invoices().finalize_invoice",
        summary: "Stripe automatically finalizes drafts before sending and attempting payment on invoices.",
    },
    Operation {
        method: "GET",
        path: "/v1/invoices/{invoice}/lines",
        call: "invoices().list_lines",
        summary: "When retrieving an invoice, you’ll get a lines property containing the total count of line items and the first handful of those items.",
    },
    Operation {
        method: "POST",
        path: "/v1/invoices/{invoice}/lines/{line_item_id}",
        call: "invoices().update_line",
        summary: "Updates an invoice’s line item.",
    },
    Operation {
        method: "POST",
        path: "/v1/invoices/{invoice}/mark_uncollectible",
        call: "invoices().mark_uncollectible",
        summary: "Marking an invoice as uncollectible is useful for keeping track of bad debts that can be written off for accounting purposes.",
    },
    Operation {
        method: "POST",
        path: "/v1/invoices/{invoice}/pay",
        call: "invoices().pay",
        summary: "Stripe automatically creates and then attempts to collect payment on invoices for customers on subscriptions according to your subscriptions settings.",
    },
    Operation {
        method: "POST",
        path: "/v1/invoices/{invoice}/remove_lines",
        call: "invoices().remove_lines",
        summary: "Removes multiple line items from an invoice.",
    },
    Operation {
        method: "POST",
        path: "/v1/invoices/{invoice}/send",
        call: "invoices().send_invoice",
        summary: "Stripe will automatically send invoices to customers according to your subscriptions settings.",
    },
    Operation {
        method: "POST",
        path: "/v1/invoices/{invoice}/update_lines",
        call: "invoices().update_lines",
        summary: "Updates multiple line items on an invoice.",
    },
    Operation {
        method: "POST",
        path: "/v1/invoices/{invoice}/void",
        call: "invoices().void_invoice",
        summary: "Mark a finalized invoice as void.",
    },
    Operation {
        method: "GET",
        path: "/v1/issuing/authorizations",
        call: "issuing_authorizations().list",
        summary: "Returns a list of Issuing Authorization objects.",
    },
    Operation {
        method: "GET",
        path: "/v1/issuing/authorizations/{authorization}",
        call: "issuing_authorizations().retrieve",
        summary: "Retrieves an Issuing Authorization object.",
    },
    Operation {
        method: "POST",
        path: "/v1/issuing/authorizations/{authorization}",
        call: "issuing_authorizations().update",
        summary: "Updates the specified Issuing Authorization object by setting the values of the parameters passed.",
    },
    Operation {
        method: "POST",
        path: "/v1/issuing/authorizations/{authorization}/approve",
        call: "issuing_authorizations().approve",
        summary: "[Deprecated] Approves a pending Issuing Authorization object.",
    },
    Operation {
        method: "POST",
        path: "/v1/issuing/authorizations/{authorization}/decline",
        call: "issuing_authorizations().decline",
        summary: "[Deprecated] Declines a pending Issuing Authorization object.",
    },
    Operation {
        method: "GET",
        path: "/v1/issuing/cardholders",
        call: "issuing_cardholders().list",
        summary: "Returns a list of Issuing Cardholder objects.",
    },
    Operation {
        method: "POST",
        path: "/v1/issuing/cardholders",
        call: "issuing_cardholders().create",
        summary: "Creates a new Issuing Cardholder object that can be issued cards.",
    },
    Operation {
        method: "GET",
        path: "/v1/issuing/cardholders/{cardholder}",
        call: "issuing_cardholders().retrieve",
        summary: "Retrieves an Issuing Cardholder object.",
    },
    Operation {
        method: "POST",
        path: "/v1/issuing/cardholders/{cardholder}",
        call: "issuing_cardholders().update",
        summary: "Updates the specified Issuing Cardholder object by setting the values of the parameters passed.",
    },
    Operation {
        method: "GET",
        path: "/v1/issuing/cards",
        call: "issuing_cards().list",
        summary: "Returns a list of Issuing Card objects.",
    },
    Operation {
        method: "POST",
        path: "/v1/issuing/cards",
        call: "issuing_cards().create",
        summary: "Creates an Issuing Card object.",
    },
    Operation {
        method: "GET",
        path: "/v1/issuing/cards/{card}",
        call: "issuing_cards().retrieve",
        summary: "Retrieves an Issuing Card object.",
    },
    Operation {
        method: "POST",
        path: "/v1/issuing/cards/{card}",
        call: "issuing_cards().update",
        summary: "Updates the specified Issuing Card object by setting the values of the parameters passed.",
    },
    Operation {
        method: "GET",
        path: "/v1/issuing/disputes",
        call: "issuing_disputes().list",
        summary: "Returns a list of Issuing Dispute objects.",
    },
    Operation {
        method: "POST",
        path: "/v1/issuing/disputes",
        call: "issuing_disputes().create",
        summary: "Creates an Issuing Dispute object.",
    },
    Operation {
        method: "GET",
        path: "/v1/issuing/disputes/{dispute}",
        call: "issuing_disputes().retrieve",
        summary: "Retrieves an Issuing Dispute object.",
    },
    Operation {
        method: "POST",
        path: "/v1/issuing/disputes/{dispute}",
        call: "issuing_disputes().update",
        summary: "Updates the specified Issuing Dispute object by setting the values of the parameters passed.",
    },
    Operation {
        method: "POST",
        path: "/v1/issuing/disputes/{dispute}/submit",
        call: "issuing_disputes().submit",
        summary: "Submits an Issuing Dispute to the card network.",
    },
    Operation {
        method: "GET",
        path: "/v1/issuing/personalization_designs",
        call: "issuing_personalization_designs().list",
        summary: "Returns a list of personalization design objects.",
    },
    Operation {
        method: "POST",
        path: "/v1/issuing/personalization_designs",
        call: "issuing_personalization_designs().create",
        summary: "Creates a personalization design object.",
    },
    Operation {
        method: "GET",
        path: "/v1/issuing/personalization_designs/{personalization_design}",
        call: "issuing_personalization_designs().retrieve",
        summary: "Retrieves a personalization design object.",
    },
    Operation {
        method: "POST",
        path: "/v1/issuing/personalization_designs/{personalization_design}",
        call: "issuing_personalization_designs().update",
        summary: "Updates a card personalization object.",
    },
    Operation {
        method: "GET",
        path: "/v1/issuing/physical_bundles",
        call: "issuing_physical_bundles().list",
        summary: "Returns a list of physical bundle objects.",
    },
    Operation {
        method: "GET",
        path: "/v1/issuing/physical_bundles/{physical_bundle}",
        call: "issuing_physical_bundles().retrieve",
        summary: "Retrieves a physical bundle object.",
    },
    Operation {
        method: "GET",
        path: "/v1/issuing/tokens",
        call: "issuing_tokens().list",
        summary: "Lists all Issuing Token objects for a given card.",
    },
    Operation {
        method: "GET",
        path: "/v1/issuing/tokens/{token}",
        call: "issuing_tokens().retrieve",
        summary: "Retrieves an Issuing Token object.",
    },
    Operation {
        method: "POST",
        path: "/v1/issuing/tokens/{token}",
        call: "issuing_tokens().update",
        summary: "Attempts to update the specified Issuing Token object to the status specified.",
    },
    Operation {
        method: "GET",
        path: "/v1/issuing/transactions",
        call: "issuing_transactions().list",
        summary: "Returns a list of Issuing Transaction objects.",
    },
    Operation {
        method: "GET",
        path: "/v1/issuing/transactions/{transaction}",
        call: "issuing_transactions().retrieve",
        summary: "Retrieves an Issuing Transaction object.",
    },
    Operation {
        method: "POST",
        path: "/v1/issuing/transactions/{transaction}",
        call: "issuing_transactions().update",
        summary: "Updates the specified Issuing Transaction object by setting the values of the parameters passed.",
    },
    Operation {
        method: "GET",
        path: "/v1/mandates/{mandate}",
        call: "mandates().retrieve",
        summary: "Retrieves a Mandate object.",
    },
    Operation {
        method: "GET",
        path: "/v1/payment_attempt_records",
        call: "payment_attempt_records().list",
        summary: "List all the Payment Attempt Records attached to the specified Payment Record.",
    },
    Operation {
        method: "GET",
        path: "/v1/payment_attempt_records/{id}",
        call: "payment_attempt_records().retrieve",
        summary: "Retrieves a Payment Attempt Record with the given ID",
    },
    Operation {
        method: "GET",
        path: "/v1/payment_intents",
        call: "payment_intents().list",
        summary: "Returns a list of PaymentIntents.",
    },
    Operation {
        method: "POST",
        path: "/v1/payment_intents",
        call: "payment_intents().create",
        summary: "Creates a PaymentIntent object.",
    },
    Operation {
        method: "GET",
        path: "/v1/payment_intents/search",
        call: "payment_intents().search",
        summary: "Search for PaymentIntents you’ve previously created using Stripe’s Search Query Language.",
    },
    Operation {
        method: "GET",
        path: "/v1/payment_intents/{intent}",
        call: "payment_intents().retrieve",
        summary: "Retrieves the details of a PaymentIntent that has previously been created.",
    },
    Operation {
        method: "POST",
        path: "/v1/payment_intents/{intent}",
        call: "payment_intents().update",
        summary: "Updates properties on a PaymentIntent object without confirming.",
    },
    Operation {
        method: "GET",
        path: "/v1/payment_intents/{intent}/amount_details_line_items",
        call: "payment_intents().list_amount_details_line_items",
        summary: "Lists all LineItems of a given PaymentIntent.",
    },
    Operation {
        method: "POST",
        path: "/v1/payment_intents/{intent}/apply_customer_balance",
        call: "payment_intents().apply_customer_balance",
        summary: "Manually reconcile the remaining amount for a customer_balance PaymentIntent.",
    },
    Operation {
        method: "POST",
        path: "/v1/payment_intents/{intent}/cancel",
        call: "payment_intents().cancel",
        summary: "You can cancel a PaymentIntent object when it’s in one of these statuses: requires_payment_method, requires_capture, requires_confirmation, requires_action or, in rare cases, processing.",
    },
    Operation {
        method: "POST",
        path: "/v1/payment_intents/{intent}/capture",
        call: "payment_intents().capture",
        summary: "Capture the funds of an existing uncaptured PaymentIntent when its status is requires_capture.",
    },
    Operation {
        method: "POST",
        path: "/v1/payment_intents/{intent}/confirm",
        call: "payment_intents().confirm",
        summary: "Confirm that your customer intends to pay with current or provided payment method.",
    },
    Operation {
        method: "POST",
        path: "/v1/payment_intents/{intent}/increment_authorization",
        call: "payment_intents().increment_authorization",
        summary: "Perform an incremental authorization on an eligible PaymentIntent.",
    },
    Operation {
        method: "POST",
        path: "/v1/payment_intents/{intent}/verify_microdeposits",
        call: "payment_intents().verify_microdeposits",
        summary: "Verifies microdeposits on a PaymentIntent object.",
    },
    Operation {
        method: "GET",
        path: "/v1/payment_links",
        call: "payment_links().list",
        summary: "Returns a list of your payment links.",
    },
    Operation {
        method: "POST",
        path: "/v1/payment_links",
        call: "payment_links().create",
        summary: "Creates a payment link.",
    },
    Operation {
        method: "GET",
        path: "/v1/payment_links/{payment_link}",
        call: "payment_links().retrieve",
        summary: "Retrieve a payment link.",
    },
    Operation {
        method: "POST",
        path: "/v1/payment_links/{payment_link}",
        call: "payment_links().update",
        summary: "Updates a payment link.",
    },
    Operation {
        method: "GET",
        path: "/v1/payment_links/{payment_link}/line_items",
        call: "payment_links().list_line_items",
        summary: "When retrieving a payment link, there is an includable line_items property containing the first handful of those items.",
    },
    Operation {
        method: "GET",
        path: "/v1/payment_method_configurations",
        call: "payment_method_configurations().list",
        summary: "List payment method configurations",
    },
    Operation {
        method: "POST",
        path: "/v1/payment_method_configurations",
        call: "payment_method_configurations().create",
        summary: "Creates a payment method configuration",
    },
    Operation {
        method: "GET",
        path: "/v1/payment_method_configurations/{configuration}",
        call: "payment_method_configurations().retrieve",
        summary: "Retrieve payment method configuration",
    },
    Operation {
        method: "POST",
        path: "/v1/payment_method_configurations/{configuration}",
        call: "payment_method_configurations().update",
        summary: "Update payment method configuration",
    },
    Operation {
        method: "GET",
        path: "/v1/payment_method_domains",
        call: "payment_method_domains().list",
        summary: "Lists the details of existing payment method domains.",
    },
    Operation {
        method: "POST",
        path: "/v1/payment_method_domains",
        call: "payment_method_domains().create",
        summary: "Creates a payment method domain.",
    },
    Operation {
        method: "GET",
        path: "/v1/payment_method_domains/{payment_method_domain}",
        call: "payment_method_domains().retrieve",
        summary: "Retrieves the details of an existing payment method domain.",
    },
    Operation {
        method: "POST",
        path: "/v1/payment_method_domains/{payment_method_domain}",
        call: "payment_method_domains().update",
        summary: "Updates an existing payment method domain.",
    },
    Operation {
        method: "POST",
        path: "/v1/payment_method_domains/{payment_method_domain}/validate",
        call: "payment_method_domains().validate",
        summary: "Some payment methods might require additional steps to register a domain.",
    },
    Operation {
        method: "GET",
        path: "/v1/payment_methods",
        call: "payment_methods().list",
        summary: "Returns a list of all PaymentMethods.",
    },
    Operation {
        method: "POST",
        path: "/v1/payment_methods",
        call: "payment_methods().create",
        summary: "Creates a PaymentMethod object.",
    },
    Operation {
        method: "GET",
        path: "/v1/payment_methods/{payment_method}",
        call: "payment_methods().retrieve",
        summary: "Retrieves a PaymentMethod object attached to the StripeAccount.",
    },
    Operation {
        method: "POST",
        path: "/v1/payment_methods/{payment_method}",
        call: "payment_methods().update",
        summary: "Updates a PaymentMethod object.",
    },
    Operation {
        method: "POST",
        path: "/v1/payment_methods/{payment_method}/attach",
        call: "payment_methods().attach",
        summary: "Attaches a PaymentMethod object to a Customer.",
    },
    Operation {
        method: "POST",
        path: "/v1/payment_methods/{payment_method}/detach",
        call: "payment_methods().detach",
        summary: "Detaches a PaymentMethod object from a Customer.",
    },
    Operation {
        method: "GET",
        path: "/v1/payment_records",
        call: "payment_records().list",
        summary: "List all the Payment Records for a given merchant.",
    },
    Operation {
        method: "POST",
        path: "/v1/payment_records/report_payment",
        call: "payment_records().report_payment",
        summary: "Report a new Payment Record.",
    },
    Operation {
        method: "GET",
        path: "/v1/payment_records/{id}",
        call: "payment_records().retrieve",
        summary: "Retrieves a Payment Record with the given ID",
    },
    Operation {
        method: "POST",
        path: "/v1/payment_records/{id}/report_payment_attempt",
        call: "payment_records().report_payment_attempt",
        summary: "Report a new payment attempt on the specified Payment Record.",
    },
    Operation {
        method: "POST",
        path: "/v1/payment_records/{id}/report_payment_attempt_canceled",
        call: "payment_records().report_payment_attempt_canceled",
        summary: "Report that the most recent payment attempt on the specified Payment Record was canceled.",
    },
    Operation {
        method: "POST",
        path: "/v1/payment_records/{id}/report_payment_attempt_failed",
        call: "payment_records().report_payment_attempt_failed",
        summary: "Report that the most recent payment attempt on the specified Payment Record failed or errored.",
    },
    Operation {
        method: "POST",
        path: "/v1/payment_records/{id}/report_payment_attempt_guaranteed",
        call: "payment_records().report_payment_attempt_guaranteed",
        summary: "Report that the most recent payment attempt on the specified Payment Record was guaranteed.",
    },
    Operation {
        method: "POST",
        path: "/v1/payment_records/{id}/report_payment_attempt_informational",
        call: "payment_records().report_payment_attempt_informational",
        summary: "Report informational updates on the specified Payment Record.",
    },
    Operation {
        method: "POST",
        path: "/v1/payment_records/{id}/report_refund",
        call: "payment_records().report_refund",
        summary: "Report that the most recent payment attempt on the specified Payment Record was refunded.",
    },
    Operation {
        method: "GET",
        path: "/v1/payouts",
        call: "payouts().list",
        summary: "Returns a list of existing payouts sent to third-party bank accounts or payouts that Stripe sent to you.",
    },
    Operation {
        method: "POST",
        path: "/v1/payouts",
        call: "payouts().create",
        summary: "To send funds to your own bank account, create a new payout object.",
    },
    Operation {
        method: "GET",
        path: "/v1/payouts/{payout}",
        call: "payouts().retrieve",
        summary: "Retrieves the details of an existing payout.",
    },
    Operation {
        method: "POST",
        path: "/v1/payouts/{payout}",
        call: "payouts().update",
        summary: "Updates the specified payout by setting the values of the parameters you pass.",
    },
    Operation {
        method: "POST",
        path: "/v1/payouts/{payout}/cancel",
        call: "payouts().cancel",
        summary: "You can cancel a previously created payout if its status is pending.",
    },
    Operation {
        method: "POST",
        path: "/v1/payouts/{payout}/reverse",
        call: "payouts().reverse",
        summary: "Reverses a payout by debiting the destination bank account.",
    },
    Operation {
        method: "GET",
        path: "/v1/plans",
        call: "plans().list",
        summary: "Returns a list of your plans.",
    },
    Operation {
        method: "POST",
        path: "/v1/plans",
        call: "plans().create",
        summary: "You can now model subscriptions more flexibly using the Prices API.",
    },
    Operation {
        method: "DELETE",
        path: "/v1/plans/{plan}",
        call: "plans().delete",
        summary: "Deleting plans means new subscribers can’t be added.",
    },
    Operation {
        method: "GET",
        path: "/v1/plans/{plan}",
        call: "plans().retrieve",
        summary: "Retrieves the plan with the given ID.",
    },
    Operation {
        method: "POST",
        path: "/v1/plans/{plan}",
        call: "plans().update",
        summary: "Updates the specified plan by setting the values of the parameters passed.",
    },
    Operation {
        method: "GET",
        path: "/v1/prices",
        call: "prices().list",
        summary: "Returns a list of your active prices, excluding inline prices.",
    },
    Operation {
        method: "POST",
        path: "/v1/prices",
        call: "prices().create",
        summary: "Creates a new Price for an existing Product.",
    },
    Operation {
        method: "GET",
        path: "/v1/prices/search",
        call: "prices().search",
        summary: "Search for prices you’ve previously created using Stripe’s Search Query Language.",
    },
    Operation {
        method: "GET",
        path: "/v1/prices/{price}",
        call: "prices().retrieve",
        summary: "Retrieves the price with the given ID.",
    },
    Operation {
        method: "POST",
        path: "/v1/prices/{price}",
        call: "prices().update",
        summary: "Updates the specified price by setting the values of the parameters passed.",
    },
    Operation {
        method: "GET",
        path: "/v1/product_catalog/trial_offers",
        call: "product_catalog_trial_offers().list",
        summary: "Returns a list of trial offers.",
    },
    Operation {
        method: "POST",
        path: "/v1/product_catalog/trial_offers",
        call: "product_catalog_trial_offers().create",
        summary: "Creates a trial offer.",
    },
    Operation {
        method: "GET",
        path: "/v1/product_catalog/trial_offers/{id}",
        call: "product_catalog_trial_offers().retrieve",
        summary: "Retrieves the trial offer with the given ID.",
    },
    Operation {
        method: "POST",
        path: "/v1/product_catalog/trial_offers/{id}",
        call: "product_catalog_trial_offers().update",
        summary: "Updates the specified trial offer by setting the values of the parameters passed.",
    },
    Operation {
        method: "GET",
        path: "/v1/products",
        call: "products().list",
        summary: "Returns a list of your products.",
    },
    Operation {
        method: "POST",
        path: "/v1/products",
        call: "products().create",
        summary: "Creates a new product object.",
    },
    Operation {
        method: "GET",
        path: "/v1/products/search",
        call: "products().search",
        summary: "Search for products you’ve previously created using Stripe’s Search Query Language.",
    },
    Operation {
        method: "DELETE",
        path: "/v1/products/{id}",
        call: "products().delete",
        summary: "Delete a product.",
    },
    Operation {
        method: "GET",
        path: "/v1/products/{id}",
        call: "products().retrieve",
        summary: "Retrieves the details of an existing product.",
    },
    Operation {
        method: "POST",
        path: "/v1/products/{id}",
        call: "products().update",
        summary: "Updates the specific product by setting the values of the parameters passed.",
    },
    Operation {
        method: "GET",
        path: "/v1/products/{product}/features",
        call: "products().list_features",
        summary: "Retrieve a list of features for a product",
    },
    Operation {
        method: "POST",
        path: "/v1/products/{product}/features",
        call: "products().create_feature",
        summary: "Creates a product_feature, which represents a feature attachment to a product",
    },
    Operation {
        method: "DELETE",
        path: "/v1/products/{product}/features/{id}",
        call: "products().delete_feature",
        summary: "Deletes the feature attachment to a product",
    },
    Operation {
        method: "GET",
        path: "/v1/products/{product}/features/{id}",
        call: "products().retrieve_feature",
        summary: "Retrieves a product_feature, which represents a feature attachment to a product",
    },
    Operation {
        method: "GET",
        path: "/v1/promotion_codes",
        call: "promotion_codes().list",
        summary: "Returns a list of your promotion codes.",
    },
    Operation {
        method: "POST",
        path: "/v1/promotion_codes",
        call: "promotion_codes().create",
        summary: "A promotion code points to an underlying promotion.",
    },
    Operation {
        method: "GET",
        path: "/v1/promotion_codes/{promotion_code}",
        call: "promotion_codes().retrieve",
        summary: "Retrieves the promotion code with the given ID.",
    },
    Operation {
        method: "POST",
        path: "/v1/promotion_codes/{promotion_code}",
        call: "promotion_codes().update",
        summary: "Updates the specified promotion code by setting the values of the parameters passed.",
    },
    Operation {
        method: "GET",
        path: "/v1/quotes",
        call: "quotes().list",
        summary: "Returns a list of your quotes.",
    },
    Operation {
        method: "POST",
        path: "/v1/quotes",
        call: "quotes().create",
        summary: "A quote models prices and services for a customer.",
    },
    Operation {
        method: "GET",
        path: "/v1/quotes/{quote}",
        call: "quotes().retrieve",
        summary: "Retrieves the quote with the given ID.",
    },
    Operation {
        method: "POST",
        path: "/v1/quotes/{quote}",
        call: "quotes().update",
        summary: "A quote models prices and services for a customer.",
    },
    Operation {
        method: "POST",
        path: "/v1/quotes/{quote}/accept",
        call: "quotes().accept",
        summary: "Accepts the specified quote.",
    },
    Operation {
        method: "POST",
        path: "/v1/quotes/{quote}/cancel",
        call: "quotes().cancel",
        summary: "Cancels the quote.",
    },
    Operation {
        method: "GET",
        path: "/v1/quotes/{quote}/computed_upfront_line_items",
        call: "quotes().list_computed_upfront_line_items",
        summary: "When retrieving a quote, there is an includable computed.upfront.line_items property containing the first handful of those items.",
    },
    Operation {
        method: "POST",
        path: "/v1/quotes/{quote}/finalize",
        call: "quotes().finalize_quote",
        summary: "Finalizes the quote.",
    },
    Operation {
        method: "GET",
        path: "/v1/quotes/{quote}/line_items",
        call: "quotes().list_line_items",
        summary: "When retrieving a quote, there is an includable line_items property containing the first handful of those items.",
    },
    Operation {
        method: "GET",
        path: "/v1/quotes/{quote}/pdf",
        call: "quotes().pdf",
        summary: "Download the PDF for a finalized quote.",
    },
    Operation {
        method: "GET",
        path: "/v1/radar/early_fraud_warnings",
        call: "radar_early_fraud_warnings().list",
        summary: "Returns a list of early fraud warnings.",
    },
    Operation {
        method: "GET",
        path: "/v1/radar/early_fraud_warnings/{early_fraud_warning}",
        call: "radar_early_fraud_warnings().retrieve",
        summary: "Retrieves the details of an early fraud warning that has previously been created.",
    },
    Operation {
        method: "POST",
        path: "/v1/radar/payment_evaluations",
        call: "radar_payment_evaluations().create",
        summary: "Request a Radar API fraud risk score from Stripe for a payment before sending it for external processor authorization.",
    },
    Operation {
        method: "GET",
        path: "/v1/radar/value_list_items",
        call: "radar_value_list_items().list",
        summary: "Returns a list of ValueListItem objects.",
    },
    Operation {
        method: "POST",
        path: "/v1/radar/value_list_items",
        call: "radar_value_list_items().create",
        summary: "Creates a new ValueListItem object, which is added to the specified parent value list.",
    },
    Operation {
        method: "DELETE",
        path: "/v1/radar/value_list_items/{item}",
        call: "radar_value_list_items().delete",
        summary: "Deletes a ValueListItem object, removing it from its parent value list.",
    },
    Operation {
        method: "GET",
        path: "/v1/radar/value_list_items/{item}",
        call: "radar_value_list_items().retrieve",
        summary: "Retrieves a ValueListItem object.",
    },
    Operation {
        method: "GET",
        path: "/v1/radar/value_lists",
        call: "radar_value_lists().list",
        summary: "Returns a list of ValueList objects.",
    },
    Operation {
        method: "POST",
        path: "/v1/radar/value_lists",
        call: "radar_value_lists().create",
        summary: "Creates a new ValueList object, which can then be referenced in rules.",
    },
    Operation {
        method: "DELETE",
        path: "/v1/radar/value_lists/{value_list}",
        call: "radar_value_lists().delete",
        summary: "Deletes a ValueList object, also deleting any items contained within the value list.",
    },
    Operation {
        method: "GET",
        path: "/v1/radar/value_lists/{value_list}",
        call: "radar_value_lists().retrieve",
        summary: "Retrieves a ValueList object.",
    },
    Operation {
        method: "POST",
        path: "/v1/radar/value_lists/{value_list}",
        call: "radar_value_lists().update",
        summary: "Updates a ValueList object by setting the values of the parameters passed.",
    },
    Operation {
        method: "GET",
        path: "/v1/refunds",
        call: "refunds().list",
        summary: "Returns a list of all refunds you created.",
    },
    Operation {
        method: "POST",
        path: "/v1/refunds",
        call: "refunds().create",
        summary: "When you create a new refund, you must specify a Charge or a PaymentIntent object on which to create it.",
    },
    Operation {
        method: "GET",
        path: "/v1/refunds/{refund}",
        call: "refunds().retrieve",
        summary: "Retrieves the details of an existing refund.",
    },
    Operation {
        method: "POST",
        path: "/v1/refunds/{refund}",
        call: "refunds().update",
        summary: "Updates the refund that you specify by setting the values of the passed parameters.",
    },
    Operation {
        method: "POST",
        path: "/v1/refunds/{refund}/cancel",
        call: "refunds().cancel",
        summary: "Cancels a refund with a status of requires_action.",
    },
    Operation {
        method: "GET",
        path: "/v1/reporting/report_runs",
        call: "reporting_report_runs().list",
        summary: "Returns a list of Report Runs, with the most recent appearing first.",
    },
    Operation {
        method: "POST",
        path: "/v1/reporting/report_runs",
        call: "reporting_report_runs().create",
        summary: "Creates a new object and begin running the report.",
    },
    Operation {
        method: "GET",
        path: "/v1/reporting/report_runs/{report_run}",
        call: "reporting_report_runs().retrieve",
        summary: "Retrieves the details of an existing Report Run.",
    },
    Operation {
        method: "GET",
        path: "/v1/reporting/report_types",
        call: "reporting_report_types().list",
        summary: "Returns a full list of Report Types.",
    },
    Operation {
        method: "GET",
        path: "/v1/reporting/report_types/{report_type}",
        call: "reporting_report_types().retrieve",
        summary: "Retrieves the details of a Report Type.",
    },
    Operation {
        method: "GET",
        path: "/v1/reviews",
        call: "reviews().list",
        summary: "Returns a list of Review objects that have open set to true.",
    },
    Operation {
        method: "GET",
        path: "/v1/reviews/{review}",
        call: "reviews().retrieve",
        summary: "Retrieves a Review object.",
    },
    Operation {
        method: "POST",
        path: "/v1/reviews/{review}/approve",
        call: "reviews().approve",
        summary: "Approves a Review object, closing it and removing it from the list of reviews.",
    },
    Operation {
        method: "GET",
        path: "/v1/setup_attempts",
        call: "setup_attempts().list",
        summary: "Returns a list of SetupAttempts that associate with a provided SetupIntent.",
    },
    Operation {
        method: "GET",
        path: "/v1/setup_intents",
        call: "setup_intents().list",
        summary: "Returns a list of SetupIntents.",
    },
    Operation {
        method: "POST",
        path: "/v1/setup_intents",
        call: "setup_intents().create",
        summary: "Creates a SetupIntent object.",
    },
    Operation {
        method: "GET",
        path: "/v1/setup_intents/{intent}",
        call: "setup_intents().retrieve",
        summary: "Retrieves the details of a SetupIntent that has previously been created.",
    },
    Operation {
        method: "POST",
        path: "/v1/setup_intents/{intent}",
        call: "setup_intents().update",
        summary: "Updates a SetupIntent object.",
    },
    Operation {
        method: "POST",
        path: "/v1/setup_intents/{intent}/cancel",
        call: "setup_intents().cancel",
        summary: "You can cancel a SetupIntent object when it’s in one of these statuses: requires_payment_method, requires_confirmation, or requires_action.",
    },
    Operation {
        method: "POST",
        path: "/v1/setup_intents/{intent}/confirm",
        call: "setup_intents().confirm",
        summary: "Confirm that your customer intends to set up the current or provided payment method.",
    },
    Operation {
        method: "POST",
        path: "/v1/setup_intents/{intent}/verify_microdeposits",
        call: "setup_intents().verify_microdeposits",
        summary: "Verifies microdeposits on a SetupIntent object.",
    },
    Operation {
        method: "GET",
        path: "/v1/shipping_rates",
        call: "shipping_rates().list",
        summary: "Returns a list of your shipping rates.",
    },
    Operation {
        method: "POST",
        path: "/v1/shipping_rates",
        call: "shipping_rates().create",
        summary: "Creates a new shipping rate object.",
    },
    Operation {
        method: "GET",
        path: "/v1/shipping_rates/{shipping_rate_token}",
        call: "shipping_rates().retrieve",
        summary: "Returns the shipping rate object with the given ID.",
    },
    Operation {
        method: "POST",
        path: "/v1/shipping_rates/{shipping_rate_token}",
        call: "shipping_rates().update",
        summary: "Updates an existing shipping rate object.",
    },
    Operation {
        method: "GET",
        path: "/v1/sigma/scheduled_query_runs",
        call: "sigma_scheduled_query_runs().list",
        summary: "Returns a list of scheduled query runs.",
    },
    Operation {
        method: "GET",
        path: "/v1/sigma/scheduled_query_runs/{scheduled_query_run}",
        call: "sigma_scheduled_query_runs().retrieve",
        summary: "Retrieves the details of a scheduled query run.",
    },
    Operation {
        method: "POST",
        path: "/v1/sources",
        call: "sources().create",
        summary: "Creates a new source object.",
    },
    Operation {
        method: "GET",
        path: "/v1/sources/{source}",
        call: "sources().retrieve",
        summary: "Retrieves an existing source object.",
    },
    Operation {
        method: "POST",
        path: "/v1/sources/{source}",
        call: "sources().update",
        summary: "Updates the specified source by setting the values of the parameters passed.",
    },
    Operation {
        method: "GET",
        path: "/v1/sources/{source}/source_transactions",
        call: "sources().source_transactions",
        summary: "List source transactions for a given source.",
    },
    Operation {
        method: "POST",
        path: "/v1/sources/{source}/verify",
        call: "sources().verify",
        summary: "Verify a given source.",
    },
    Operation {
        method: "GET",
        path: "/v1/subscription_items",
        call: "subscription_items().list",
        summary: "Returns a list of your subscription items for a given subscription.",
    },
    Operation {
        method: "POST",
        path: "/v1/subscription_items",
        call: "subscription_items().create",
        summary: "Adds a new item to an existing subscription.",
    },
    Operation {
        method: "DELETE",
        path: "/v1/subscription_items/{item}",
        call: "subscription_items().delete",
        summary: "Deletes an item from the subscription.",
    },
    Operation {
        method: "GET",
        path: "/v1/subscription_items/{item}",
        call: "subscription_items().retrieve",
        summary: "Retrieves the subscription item with the given ID.",
    },
    Operation {
        method: "POST",
        path: "/v1/subscription_items/{item}",
        call: "subscription_items().update",
        summary: "Updates the plan or quantity of an item on a current subscription.",
    },
    Operation {
        method: "GET",
        path: "/v1/subscription_schedules",
        call: "subscription_schedules().list",
        summary: "Retrieves the list of your subscription schedules.",
    },
    Operation {
        method: "POST",
        path: "/v1/subscription_schedules",
        call: "subscription_schedules().create",
        summary: "Creates a new subscription schedule object.",
    },
    Operation {
        method: "GET",
        path: "/v1/subscription_schedules/{schedule}",
        call: "subscription_schedules().retrieve",
        summary: "Retrieves the details of an existing subscription schedule.",
    },
    Operation {
        method: "POST",
        path: "/v1/subscription_schedules/{schedule}",
        call: "subscription_schedules().update",
        summary: "Updates an existing subscription schedule.",
    },
    Operation {
        method: "POST",
        path: "/v1/subscription_schedules/{schedule}/cancel",
        call: "subscription_schedules().cancel",
        summary: "Cancels a subscription schedule and its associated subscription immediately (if the subscription schedule has an active subscription).",
    },
    Operation {
        method: "POST",
        path: "/v1/subscription_schedules/{schedule}/release",
        call: "subscription_schedules().release",
        summary: "Releases the subscription schedule immediately, which will stop scheduling of its phases, but leave any existing subscription in place.",
    },
    Operation {
        method: "GET",
        path: "/v1/subscriptions",
        call: "subscriptions().list",
        summary: "By default, returns a list of subscriptions that have not been canceled.",
    },
    Operation {
        method: "POST",
        path: "/v1/subscriptions",
        call: "subscriptions().create",
        summary: "Creates a new subscription on an existing customer.",
    },
    Operation {
        method: "GET",
        path: "/v1/subscriptions/search",
        call: "subscriptions().search",
        summary: "Search for subscriptions you’ve previously created using Stripe’s Search Query Language.",
    },
    Operation {
        method: "DELETE",
        path: "/v1/subscriptions/{subscription_exposed_id}",
        call: "subscriptions().cancel",
        summary: "Cancels a customer’s subscription immediately.",
    },
    Operation {
        method: "GET",
        path: "/v1/subscriptions/{subscription_exposed_id}",
        call: "subscriptions().retrieve",
        summary: "Retrieves the subscription with the given ID.",
    },
    Operation {
        method: "POST",
        path: "/v1/subscriptions/{subscription_exposed_id}",
        call: "subscriptions().update",
        summary: "Updates an existing subscription to match the specified parameters.",
    },
    Operation {
        method: "DELETE",
        path: "/v1/subscriptions/{subscription_exposed_id}/discount",
        call: "subscriptions().delete_discount",
        summary: "Removes the currently applied discount on a subscription.",
    },
    Operation {
        method: "POST",
        path: "/v1/subscriptions/{subscription}/migrate",
        call: "subscriptions().migrate",
        summary: "Upgrade the billing_mode of an existing subscription.",
    },
    Operation {
        method: "POST",
        path: "/v1/subscriptions/{subscription}/pause",
        call: "subscriptions().pause",
        summary: "Pauses a subscription by transitioning it to the paused status.",
    },
    Operation {
        method: "POST",
        path: "/v1/subscriptions/{subscription}/resume",
        call: "subscriptions().resume",
        summary: "Initiates resumption of a paused subscription, optionally resetting the billing cycle anchor and creating prorations.",
    },
    Operation {
        method: "GET",
        path: "/v1/tax/associations/find",
        call: "tax_associations().find",
        summary: "Finds a tax association object by PaymentIntent id.",
    },
    Operation {
        method: "POST",
        path: "/v1/tax/calculations",
        call: "tax_calculations().create",
        summary: "Calculates tax based on the input and returns a Tax Calculation object.",
    },
    Operation {
        method: "GET",
        path: "/v1/tax/calculations/{calculation}",
        call: "tax_calculations().retrieve",
        summary: "Retrieves a Tax Calculation object, if the calculation hasn’t expired.",
    },
    Operation {
        method: "GET",
        path: "/v1/tax/calculations/{calculation}/line_items",
        call: "tax_calculations().list_line_items",
        summary: "Retrieves the line items of a tax calculation as a collection, if the calculation hasn’t expired.",
    },
    Operation {
        method: "GET",
        path: "/v1/tax_codes",
        call: "tax_codes().list",
        summary: "A list of all tax codes available to add to Products in order to allow specific tax calculations.",
    },
    Operation {
        method: "GET",
        path: "/v1/tax_codes/{id}",
        call: "tax_codes().retrieve",
        summary: "Retrieves the details of an existing tax code.",
    },
    Operation {
        method: "GET",
        path: "/v1/tax_ids",
        call: "tax_ids().list",
        summary: "Returns a list of tax IDs.",
    },
    Operation {
        method: "POST",
        path: "/v1/tax_ids",
        call: "tax_ids().create",
        summary: "Creates a new account or customer tax_id object.",
    },
    Operation {
        method: "DELETE",
        path: "/v1/tax_ids/{id}",
        call: "tax_ids().delete",
        summary: "Deletes an existing account or customer tax_id object.",
    },
    Operation {
        method: "GET",
        path: "/v1/tax_ids/{id}",
        call: "tax_ids().retrieve",
        summary: "Retrieves an account or customer tax_id object.",
    },
    Operation {
        method: "GET",
        path: "/v1/tax/locations",
        call: "tax_locations().list",
        summary: "Retrieve a list of all tax locations.",
    },
    Operation {
        method: "POST",
        path: "/v1/tax/locations",
        call: "tax_locations().create",
        summary: "Create a tax location to use in calculating taxes for a service, ticket, or other type of product.",
    },
    Operation {
        method: "GET",
        path: "/v1/tax/locations/{location}",
        call: "tax_locations().retrieve",
        summary: "Fetch the details of a specific tax location using its unique identifier.",
    },
    Operation {
        method: "GET",
        path: "/v1/tax_rates",
        call: "tax_rates().list",
        summary: "Returns a list of your tax rates.",
    },
    Operation {
        method: "POST",
        path: "/v1/tax_rates",
        call: "tax_rates().create",
        summary: "Creates a new tax rate.",
    },
    Operation {
        method: "GET",
        path: "/v1/tax_rates/{tax_rate}",
        call: "tax_rates().retrieve",
        summary: "Retrieves a tax rate with the given ID",
    },
    Operation {
        method: "POST",
        path: "/v1/tax_rates/{tax_rate}",
        call: "tax_rates().update",
        summary: "Updates an existing tax rate.",
    },
    Operation {
        method: "GET",
        path: "/v1/tax/registrations",
        call: "tax_registrations().list",
        summary: "Returns a list of Tax Registration objects.",
    },
    Operation {
        method: "POST",
        path: "/v1/tax/registrations",
        call: "tax_registrations().create",
        summary: "Creates a new Tax Registration object.",
    },
    Operation {
        method: "GET",
        path: "/v1/tax/registrations/{id}",
        call: "tax_registrations().retrieve",
        summary: "Returns a Tax Registration object.",
    },
    Operation {
        method: "POST",
        path: "/v1/tax/registrations/{id}",
        call: "tax_registrations().update",
        summary: "Updates an existing Tax Registration object.",
    },
    Operation {
        method: "GET",
        path: "/v1/tax/settings",
        call: "tax_settings().retrieve",
        summary: "Retrieves Tax Settings for a merchant.",
    },
    Operation {
        method: "POST",
        path: "/v1/tax/settings",
        call: "tax_settings().update",
        summary: "Updates Tax Settings parameters used in tax calculations.",
    },
    Operation {
        method: "POST",
        path: "/v1/tax/transactions/create_from_calculation",
        call: "tax_transactions().create_from_calculation",
        summary: "Creates a Tax Transaction from a calculation, if that calculation hasn’t expired.",
    },
    Operation {
        method: "POST",
        path: "/v1/tax/transactions/create_reversal",
        call: "tax_transactions().create_reversal",
        summary: "Partially or fully reverses a previously created Transaction.",
    },
    Operation {
        method: "GET",
        path: "/v1/tax/transactions/{transaction}",
        call: "tax_transactions().retrieve",
        summary: "Retrieves a Tax Transaction object.",
    },
    Operation {
        method: "GET",
        path: "/v1/tax/transactions/{transaction}/line_items",
        call: "tax_transactions().list_line_items",
        summary: "Retrieves the line items of a committed standalone transaction as a collection.",
    },
    Operation {
        method: "GET",
        path: "/v1/terminal/configurations",
        call: "terminal_configurations().list",
        summary: "Returns a list of Configuration objects.",
    },
    Operation {
        method: "POST",
        path: "/v1/terminal/configurations",
        call: "terminal_configurations().create",
        summary: "Creates a new Configuration object.",
    },
    Operation {
        method: "DELETE",
        path: "/v1/terminal/configurations/{configuration}",
        call: "terminal_configurations().delete",
        summary: "Deletes a Configuration object.",
    },
    Operation {
        method: "GET",
        path: "/v1/terminal/configurations/{configuration}",
        call: "terminal_configurations().retrieve",
        summary: "Retrieves a Configuration object.",
    },
    Operation {
        method: "POST",
        path: "/v1/terminal/configurations/{configuration}",
        call: "terminal_configurations().update",
        summary: "Updates a new Configuration object.",
    },
    Operation {
        method: "POST",
        path: "/v1/terminal/connection_tokens",
        call: "terminal_connection_tokens().create",
        summary: "To connect to a reader the Stripe Terminal SDK needs to retrieve a short-lived connection token from Stripe, proxied through your server.",
    },
    Operation {
        method: "GET",
        path: "/v1/terminal/locations",
        call: "terminal_locations().list",
        summary: "Returns a list of Location objects.",
    },
    Operation {
        method: "POST",
        path: "/v1/terminal/locations",
        call: "terminal_locations().create",
        summary: "Creates a new Location object.",
    },
    Operation {
        method: "DELETE",
        path: "/v1/terminal/locations/{location}",
        call: "terminal_locations().delete",
        summary: "Deletes a Location object.",
    },
    Operation {
        method: "GET",
        path: "/v1/terminal/locations/{location}",
        call: "terminal_locations().retrieve",
        summary: "Retrieves a Location object.",
    },
    Operation {
        method: "POST",
        path: "/v1/terminal/locations/{location}",
        call: "terminal_locations().update",
        summary: "Updates a Location object by setting the values of the parameters passed.",
    },
    Operation {
        method: "POST",
        path: "/v1/terminal/onboarding_links",
        call: "terminal_onboarding_links().create",
        summary: "Creates a new OnboardingLink object that contains a redirect_url used for onboarding onto Tap to Pay on iPhone.",
    },
    Operation {
        method: "GET",
        path: "/v1/terminal/readers",
        call: "terminal_readers().list",
        summary: "Returns a list of Reader objects.",
    },
    Operation {
        method: "POST",
        path: "/v1/terminal/readers",
        call: "terminal_readers().create",
        summary: "Creates a new Reader object.",
    },
    Operation {
        method: "DELETE",
        path: "/v1/terminal/readers/{reader}",
        call: "terminal_readers().delete",
        summary: "Deletes a Reader object.",
    },
    Operation {
        method: "GET",
        path: "/v1/terminal/readers/{reader}",
        call: "terminal_readers().retrieve",
        summary: "Retrieves a Reader object.",
    },
    Operation {
        method: "POST",
        path: "/v1/terminal/readers/{reader}",
        call: "terminal_readers().update",
        summary: "Updates a Reader object by setting the values of the parameters passed.",
    },
    Operation {
        method: "POST",
        path: "/v1/terminal/readers/{reader}/cancel_action",
        call: "terminal_readers().cancel_action",
        summary: "Cancels the current reader action.",
    },
    Operation {
        method: "POST",
        path: "/v1/terminal/readers/{reader}/collect_inputs",
        call: "terminal_readers().collect_inputs",
        summary: "Initiates an input collection flow on a Reader to display input forms and collect information from your customers.",
    },
    Operation {
        method: "POST",
        path: "/v1/terminal/readers/{reader}/collect_payment_method",
        call: "terminal_readers().collect_payment_method",
        summary: "Initiates a payment flow on a Reader and updates the PaymentIntent with card details before manual confirmation.",
    },
    Operation {
        method: "POST",
        path: "/v1/terminal/readers/{reader}/confirm_payment_intent",
        call: "terminal_readers().confirm_payment_intent",
        summary: "Finalizes a payment on a Reader.",
    },
    Operation {
        method: "POST",
        path: "/v1/terminal/readers/{reader}/process_payment_intent",
        call: "terminal_readers().process_payment_intent",
        summary: "Initiates a payment flow on a Reader.",
    },
    Operation {
        method: "POST",
        path: "/v1/terminal/readers/{reader}/process_setup_intent",
        call: "terminal_readers().process_setup_intent",
        summary: "Initiates a SetupIntent flow on a Reader.",
    },
    Operation {
        method: "POST",
        path: "/v1/terminal/readers/{reader}/refund_payment",
        call: "terminal_readers().refund_payment",
        summary: "Initiates an in-person refund on a Reader.",
    },
    Operation {
        method: "POST",
        path: "/v1/terminal/readers/{reader}/set_reader_display",
        call: "terminal_readers().set_reader_display",
        summary: "Sets the reader display to show cart details.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/confirmation_tokens",
        call: "test_helpers_confirmation_tokens().create",
        summary: "Creates a test mode Confirmation Token server side for your integration tests.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/customers/{customer}/fund_cash_balance",
        call: "test_helpers_customers().fund_cash_balance",
        summary: "Create a test incoming bank transfer",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/issuing/authorizations",
        call: "test_helpers_issuing_authorizations().create",
        summary: "Create a test-mode authorization.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/issuing/authorizations/{authorization}/capture",
        call: "test_helpers_issuing_authorizations().capture",
        summary: "Capture a test-mode authorization.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/issuing/authorizations/{authorization}/expire",
        call: "test_helpers_issuing_authorizations().expire",
        summary: "Expire a test-mode Authorization.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/issuing/authorizations/{authorization}/finalize_amount",
        call: "test_helpers_issuing_authorizations().finalize_amount",
        summary: "Finalize the amount on an Authorization prior to capture, when the initial authorization was for an estimated amount.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/issuing/authorizations/{authorization}/fraud_challenges/respond",
        call: "test_helpers_issuing_authorizations().respond",
        summary: "Respond to a fraud challenge on a testmode Issuing authorization, simulating either a confirmation of fraud or a correction of legitimacy.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/issuing/authorizations/{authorization}/increment",
        call: "test_helpers_issuing_authorizations().increment",
        summary: "Increment a test-mode Authorization.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/issuing/authorizations/{authorization}/reverse",
        call: "test_helpers_issuing_authorizations().reverse",
        summary: "Reverse a test-mode Authorization.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/issuing/cards/{card}/shipping/deliver",
        call: "test_helpers_issuing_cards().deliver_card",
        summary: "Updates the shipping status of the specified Issuing Card object to delivered.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/issuing/cards/{card}/shipping/fail",
        call: "test_helpers_issuing_cards().fail_card",
        summary: "Updates the shipping status of the specified Issuing Card object to failure.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/issuing/cards/{card}/shipping/return",
        call: "test_helpers_issuing_cards().return_card",
        summary: "Updates the shipping status of the specified Issuing Card object to returned.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/issuing/cards/{card}/shipping/ship",
        call: "test_helpers_issuing_cards().ship_card",
        summary: "Updates the shipping status of the specified Issuing Card object to shipped.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/issuing/cards/{card}/shipping/submit",
        call: "test_helpers_issuing_cards().submit_card",
        summary: "Updates the shipping status of the specified Issuing Card object to submitted.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/issuing/personalization_designs/{personalization_design}/activate",
        call: "test_helpers_issuing_personalization_designs().activate",
        summary: "Updates the status of the specified testmode personalization design object to active.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/issuing/personalization_designs/{personalization_design}/deactivate",
        call: "test_helpers_issuing_personalization_designs().deactivate",
        summary: "Updates the status of the specified testmode personalization design object to inactive.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/issuing/personalization_designs/{personalization_design}/reject",
        call: "test_helpers_issuing_personalization_designs().reject",
        summary: "Updates the status of the specified testmode personalization design object to rejected.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/issuing/transactions/create_force_capture",
        call: "test_helpers_issuing_transactions().create_force_capture",
        summary: "Allows the user to capture an arbitrary amount, also known as a forced capture.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/issuing/transactions/create_unlinked_refund",
        call: "test_helpers_issuing_transactions().create_unlinked_refund",
        summary: "Allows the user to refund an arbitrary amount, also known as a unlinked refund.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/issuing/transactions/{transaction}/refund",
        call: "test_helpers_issuing_transactions().refund",
        summary: "Refund a test-mode Transaction.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/refunds/{refund}/expire",
        call: "test_helpers_refunds().expire",
        summary: "Expire a refund with a status of requires_action.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/terminal/readers/{reader}/present_payment_method",
        call: "test_helpers_terminal_readers().present_payment_method",
        summary: "Presents a payment method on a simulated reader.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/terminal/readers/{reader}/succeed_input_collection",
        call: "test_helpers_terminal_readers().succeed_input_collection",
        summary: "Use this endpoint to trigger a successful input collection on a simulated reader.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/terminal/readers/{reader}/timeout_input_collection",
        call: "test_helpers_terminal_readers().timeout_input_collection",
        summary: "Use this endpoint to complete an input collection with a timeout error on a simulated reader.",
    },
    Operation {
        method: "GET",
        path: "/v1/test_helpers/test_clocks",
        call: "test_helpers_test_clocks().list",
        summary: "Returns a list of your test clocks.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/test_clocks",
        call: "test_helpers_test_clocks().create",
        summary: "Creates a new test clock that can be attached to new customers and quotes.",
    },
    Operation {
        method: "DELETE",
        path: "/v1/test_helpers/test_clocks/{test_clock}",
        call: "test_helpers_test_clocks().delete",
        summary: "Deletes a test clock.",
    },
    Operation {
        method: "GET",
        path: "/v1/test_helpers/test_clocks/{test_clock}",
        call: "test_helpers_test_clocks().retrieve",
        summary: "Retrieves a test clock.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/test_clocks/{test_clock}/advance",
        call: "test_helpers_test_clocks().advance",
        summary: "Starts advancing a test clock to a specified time in the future.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/treasury/inbound_transfers/{id}/fail",
        call: "test_helpers_treasury_inbound_transfers().fail",
        summary: "Transitions a test InboundTransfer to the failed status.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/treasury/inbound_transfers/{id}/return",
        call: "test_helpers_treasury_inbound_transfers().return_inbound_transfer",
        summary: "Marks the test InboundTransfer object as returned and links the InboundTransfer to a ReceivedDebit.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/treasury/inbound_transfers/{id}/succeed",
        call: "test_helpers_treasury_inbound_transfers().succeed",
        summary: "Transitions a test InboundTransfer to the succeeded status.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/treasury/outbound_payments/{id}",
        call: "test_helpers_treasury_outbound_payments().update",
        summary: "Updates a test OutboundPayment with tracking details.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/treasury/outbound_payments/{id}/fail",
        call: "test_helpers_treasury_outbound_payments().fail",
        summary: "Transitions a test OutboundPayment to the failed status.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/treasury/outbound_payments/{id}/post",
        call: "test_helpers_treasury_outbound_payments().post",
        summary: "Transitions a test OutboundPayment to the posted status.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/treasury/outbound_payments/{id}/return",
        call: "test_helpers_treasury_outbound_payments().return_outbound_payment",
        summary: "Transitions a test OutboundPayment to the returned status.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/treasury/outbound_transfers/{outbound_transfer}",
        call: "test_helpers_treasury_outbound_transfers().update",
        summary: "Updates a test OutboundTransfer with tracking details.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/treasury/outbound_transfers/{outbound_transfer}/fail",
        call: "test_helpers_treasury_outbound_transfers().fail",
        summary: "Transitions a test OutboundTransfer to the failed status.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/treasury/outbound_transfers/{outbound_transfer}/post",
        call: "test_helpers_treasury_outbound_transfers().post",
        summary: "Transitions a test OutboundTransfer to the posted status.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/treasury/outbound_transfers/{outbound_transfer}/return",
        call: "test_helpers_treasury_outbound_transfers().return_outbound_transfer",
        summary: "Transitions a test OutboundTransfer to the returned status.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/treasury/received_credits",
        call: "test_helpers_treasury_received_credits().create",
        summary: "Simulates a test ReceivedCredit initiated by a third party.",
    },
    Operation {
        method: "POST",
        path: "/v1/test_helpers/treasury/received_debits",
        call: "test_helpers_treasury_received_debits().create",
        summary: "Simulates a test ReceivedDebit initiated by a third party.",
    },
    Operation {
        method: "GET",
        path: "/v1/three_d_secure/authentications",
        call: "three_d_secure_authentications().list",
        summary: "Returns a list of 3D Secure Authentications.",
    },
    Operation {
        method: "POST",
        path: "/v1/three_d_secure/authentications",
        call: "three_d_secure_authentications().create",
        summary: "This endpoint creates a 3DS Authentication.",
    },
    Operation {
        method: "GET",
        path: "/v1/three_d_secure/authentications/{authentication}",
        call: "three_d_secure_authentications().retrieve",
        summary: "This endpoint retrieves a 3DS Authentication.",
    },
    Operation {
        method: "POST",
        path: "/v1/three_d_secure/authentications/{authentication}/cancel",
        call: "three_d_secure_authentications().cancel",
        summary: "This endpoint cancels a 3DS Authentication.",
    },
    Operation {
        method: "POST",
        path: "/v1/three_d_secure/authentications/{authentication}/submit",
        call: "three_d_secure_authentications().submit",
        summary: "This endpoint submits a 3DS Authentication.",
    },
    Operation {
        method: "POST",
        path: "/v1/tokens",
        call: "tokens().create",
        summary: "Creates a single-use token that represents a bank account’s details.",
    },
    Operation {
        method: "GET",
        path: "/v1/tokens/{token}",
        call: "tokens().retrieve",
        summary: "Retrieves the token with the given ID.",
    },
    Operation {
        method: "GET",
        path: "/v1/topups",
        call: "topups().list",
        summary: "Returns a list of top-ups.",
    },
    Operation {
        method: "POST",
        path: "/v1/topups",
        call: "topups().create",
        summary: "Top up the balance of an account",
    },
    Operation {
        method: "GET",
        path: "/v1/topups/{topup}",
        call: "topups().retrieve",
        summary: "Retrieves the details of a top-up that has previously been created.",
    },
    Operation {
        method: "POST",
        path: "/v1/topups/{topup}",
        call: "topups().update",
        summary: "Updates the metadata of a top-up.",
    },
    Operation {
        method: "POST",
        path: "/v1/topups/{topup}/cancel",
        call: "topups().cancel",
        summary: "Cancels a top-up.",
    },
    Operation {
        method: "GET",
        path: "/v1/transfers",
        call: "transfers().list",
        summary: "Returns a list of existing transfers sent to connected accounts.",
    },
    Operation {
        method: "POST",
        path: "/v1/transfers",
        call: "transfers().create",
        summary: "To send funds from your Stripe account to a connected account, you create a new transfer object.",
    },
    Operation {
        method: "GET",
        path: "/v1/transfers/{id}/reversals",
        call: "transfers().list_reversals",
        summary: "You can see a list of the reversals belonging to a specific transfer.",
    },
    Operation {
        method: "POST",
        path: "/v1/transfers/{id}/reversals",
        call: "transfers().create_reversal",
        summary: "When you create a new reversal, you must specify a transfer to create it on.",
    },
    Operation {
        method: "GET",
        path: "/v1/transfers/{transfer}",
        call: "transfers().retrieve",
        summary: "Retrieves the details of an existing transfer.",
    },
    Operation {
        method: "POST",
        path: "/v1/transfers/{transfer}",
        call: "transfers().update",
        summary: "Updates the specified transfer by setting the values of the parameters passed.",
    },
    Operation {
        method: "GET",
        path: "/v1/transfers/{transfer}/reversals/{id}",
        call: "transfers().retrieve_reversal",
        summary: "By default, you can see the 10 most recent reversals stored directly on the transfer object, but you can also retrieve details about a specific reversal stored on the transfer.",
    },
    Operation {
        method: "POST",
        path: "/v1/transfers/{transfer}/reversals/{id}",
        call: "transfers().update_reversal",
        summary: "Updates the specified reversal by setting the values of the parameters passed.",
    },
    Operation {
        method: "GET",
        path: "/v1/treasury/credit_reversals",
        call: "treasury_credit_reversals().list",
        summary: "Returns a list of CreditReversals.",
    },
    Operation {
        method: "POST",
        path: "/v1/treasury/credit_reversals",
        call: "treasury_credit_reversals().create",
        summary: "Reverses a ReceivedCredit and creates a CreditReversal object.",
    },
    Operation {
        method: "GET",
        path: "/v1/treasury/credit_reversals/{credit_reversal}",
        call: "treasury_credit_reversals().retrieve",
        summary: "Retrieves the details of an existing CreditReversal by passing the unique CreditReversal ID from either the CreditReversal creation request or CreditReversal list",
    },
    Operation {
        method: "GET",
        path: "/v1/treasury/debit_reversals",
        call: "treasury_debit_reversals().list",
        summary: "Returns a list of DebitReversals.",
    },
    Operation {
        method: "POST",
        path: "/v1/treasury/debit_reversals",
        call: "treasury_debit_reversals().create",
        summary: "Reverses a ReceivedDebit and creates a DebitReversal object.",
    },
    Operation {
        method: "GET",
        path: "/v1/treasury/debit_reversals/{debit_reversal}",
        call: "treasury_debit_reversals().retrieve",
        summary: "Retrieves a DebitReversal object.",
    },
    Operation {
        method: "GET",
        path: "/v1/treasury/financial_accounts",
        call: "treasury_financial_accounts().list",
        summary: "Returns a list of FinancialAccounts.",
    },
    Operation {
        method: "POST",
        path: "/v1/treasury/financial_accounts",
        call: "treasury_financial_accounts().create",
        summary: "Creates a new FinancialAccount.",
    },
    Operation {
        method: "GET",
        path: "/v1/treasury/financial_accounts/{financial_account}",
        call: "treasury_financial_accounts().retrieve",
        summary: "Retrieves the details of a FinancialAccount.",
    },
    Operation {
        method: "POST",
        path: "/v1/treasury/financial_accounts/{financial_account}",
        call: "treasury_financial_accounts().update",
        summary: "Updates the details of a FinancialAccount.",
    },
    Operation {
        method: "POST",
        path: "/v1/treasury/financial_accounts/{financial_account}/close",
        call: "treasury_financial_accounts().close",
        summary: "Closes a FinancialAccount.",
    },
    Operation {
        method: "GET",
        path: "/v1/treasury/financial_accounts/{financial_account}/features",
        call: "treasury_financial_accounts().retrieve_features",
        summary: "Retrieves Features information associated with the FinancialAccount.",
    },
    Operation {
        method: "POST",
        path: "/v1/treasury/financial_accounts/{financial_account}/features",
        call: "treasury_financial_accounts().update_features",
        summary: "Updates the Features associated with a FinancialAccount.",
    },
    Operation {
        method: "GET",
        path: "/v1/treasury/inbound_transfers",
        call: "treasury_inbound_transfers().list",
        summary: "Returns a list of InboundTransfers sent from the specified FinancialAccount.",
    },
    Operation {
        method: "POST",
        path: "/v1/treasury/inbound_transfers",
        call: "treasury_inbound_transfers().create",
        summary: "Creates an InboundTransfer.",
    },
    Operation {
        method: "GET",
        path: "/v1/treasury/inbound_transfers/{id}",
        call: "treasury_inbound_transfers().retrieve",
        summary: "Retrieves the details of an existing InboundTransfer.",
    },
    Operation {
        method: "POST",
        path: "/v1/treasury/inbound_transfers/{inbound_transfer}/cancel",
        call: "treasury_inbound_transfers().cancel",
        summary: "Cancels an InboundTransfer.",
    },
    Operation {
        method: "GET",
        path: "/v1/treasury/outbound_payments",
        call: "treasury_outbound_payments().list",
        summary: "Returns a list of OutboundPayments sent from the specified FinancialAccount.",
    },
    Operation {
        method: "POST",
        path: "/v1/treasury/outbound_payments",
        call: "treasury_outbound_payments().create",
        summary: "Creates an OutboundPayment.",
    },
    Operation {
        method: "GET",
        path: "/v1/treasury/outbound_payments/{id}",
        call: "treasury_outbound_payments().retrieve",
        summary: "Retrieves the details of an existing OutboundPayment by passing the unique OutboundPayment ID from either the OutboundPayment creation request or OutboundPayment list.",
    },
    Operation {
        method: "POST",
        path: "/v1/treasury/outbound_payments/{id}/cancel",
        call: "treasury_outbound_payments().cancel",
        summary: "Cancel an OutboundPayment.",
    },
    Operation {
        method: "GET",
        path: "/v1/treasury/outbound_transfers",
        call: "treasury_outbound_transfers().list",
        summary: "Returns a list of OutboundTransfers sent from the specified FinancialAccount.",
    },
    Operation {
        method: "POST",
        path: "/v1/treasury/outbound_transfers",
        call: "treasury_outbound_transfers().create",
        summary: "Creates an OutboundTransfer.",
    },
    Operation {
        method: "GET",
        path: "/v1/treasury/outbound_transfers/{outbound_transfer}",
        call: "treasury_outbound_transfers().retrieve",
        summary: "Retrieves the details of an existing OutboundTransfer by passing the unique OutboundTransfer ID from either the OutboundTransfer creation request or OutboundTransfer list.",
    },
    Operation {
        method: "POST",
        path: "/v1/treasury/outbound_transfers/{outbound_transfer}/cancel",
        call: "treasury_outbound_transfers().cancel",
        summary: "An OutboundTransfer can be canceled if the funds have not yet been paid out.",
    },
    Operation {
        method: "GET",
        path: "/v1/treasury/received_credits",
        call: "treasury_received_credits().list",
        summary: "Returns a list of ReceivedCredits.",
    },
    Operation {
        method: "GET",
        path: "/v1/treasury/received_credits/{id}",
        call: "treasury_received_credits().retrieve",
        summary: "Retrieves the details of an existing ReceivedCredit by passing the unique ReceivedCredit ID from the ReceivedCredit list.",
    },
    Operation {
        method: "GET",
        path: "/v1/treasury/received_debits",
        call: "treasury_received_debits().list",
        summary: "Returns a list of ReceivedDebits.",
    },
    Operation {
        method: "GET",
        path: "/v1/treasury/received_debits/{id}",
        call: "treasury_received_debits().retrieve",
        summary: "Retrieves the details of an existing ReceivedDebit by passing the unique ReceivedDebit ID from the ReceivedDebit list",
    },
    Operation {
        method: "GET",
        path: "/v1/treasury/transaction_entries",
        call: "treasury_transaction_entries().list",
        summary: "Retrieves a list of TransactionEntry objects.",
    },
    Operation {
        method: "GET",
        path: "/v1/treasury/transaction_entries/{id}",
        call: "treasury_transaction_entries().retrieve",
        summary: "Retrieves a TransactionEntry object.",
    },
    Operation {
        method: "GET",
        path: "/v1/treasury/transactions",
        call: "treasury_transactions().list",
        summary: "Retrieves a list of Transaction objects.",
    },
    Operation {
        method: "GET",
        path: "/v1/treasury/transactions/{id}",
        call: "treasury_transactions().retrieve",
        summary: "Retrieves the details of an existing Transaction.",
    },
    Operation {
        method: "GET",
        path: "/v1/webhook_endpoints",
        call: "webhook_endpoints().list",
        summary: "Returns a list of your webhook endpoints.",
    },
    Operation {
        method: "POST",
        path: "/v1/webhook_endpoints",
        call: "webhook_endpoints().create",
        summary: "A webhook endpoint must have a url and a list of enabled_events.",
    },
    Operation {
        method: "DELETE",
        path: "/v1/webhook_endpoints/{webhook_endpoint}",
        call: "webhook_endpoints().delete",
        summary: "You can also delete webhook endpoints via the webhook endpoint management page of the Stripe dashboard.",
    },
    Operation {
        method: "GET",
        path: "/v1/webhook_endpoints/{webhook_endpoint}",
        call: "webhook_endpoints().retrieve",
        summary: "Retrieves the webhook endpoint with the given ID.",
    },
    Operation {
        method: "POST",
        path: "/v1/webhook_endpoints/{webhook_endpoint}",
        call: "webhook_endpoints().update",
        summary: "Updates the webhook endpoint.",
    },
];
