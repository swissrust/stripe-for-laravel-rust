//! One call for every operation, checked for the request it sends.
//!
//! Written by `tools/generate.py`. Don't edit it by hand.

use laravel::http::client;
use laravel::testing::prelude::*;
use stripe::{Stripe, StripeServiceProvider, Upload};

fn create() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            (
                "APP_KEY",
                "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
            ),
            ("STRIPE_SECRET", "sk_test_generated"),
        ])
        .with_providers(|providers| {
            providers.add(StripeServiceProvider);
        })
        .create()
}

fn answering() -> client::HttpFake {
    client::fake().with(
        "*",
        client::response()
            .header("content-type", "application/json")
            .body(
                r#"{"id":"obj_1","object":"thing","data":[{"id":"obj_1"}],"has_more":false}"#
                    .to_owned(),
            ),
    )
}

fn sent(http: &client::HttpFake, method: &str, url: &str) {
    http.assert_sent(|request| {
        request.method().as_str() == method
            && request.url().split('?').next().unwrap_or_default() == url
    });
}

async fn stripe() -> Stripe {
    stripe::client().await.expect("a client")
}

#[laravel::test(app = create)]
async fn account(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .account()
        .retrieve(())
        .await
        .expect("account.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/account");
}

#[laravel::test(app = create)]
async fn account_links(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .account_links()
        .create(())
        .await
        .expect("account_links.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/account_links");
}

#[laravel::test(app = create)]
async fn account_sessions(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .account_sessions()
        .create(())
        .await
        .expect("account_sessions.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/account_sessions");
}

#[laravel::test(app = create)]
async fn accounts(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe.accounts().list(()).await.expect("accounts.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/accounts");

    let http = answering();
    let answer = stripe.accounts().create(()).await.expect("accounts.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/accounts");

    let http = answering();
    let answer = stripe
        .accounts()
        .delete("id1", ())
        .await
        .expect("accounts.delete");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "DELETE", "https://api.stripe.com/v1/accounts/id1");

    let http = answering();
    let answer = stripe
        .accounts()
        .retrieve("id1", ())
        .await
        .expect("accounts.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/accounts/id1");

    let http = answering();
    let answer = stripe
        .accounts()
        .update("id1", ())
        .await
        .expect("accounts.update");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/accounts/id1");

    let http = answering();
    let answer = stripe
        .accounts()
        .list_capabilities("id1", ())
        .await
        .expect("accounts.list_capabilities");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/accounts/id1/capabilities",
    );

    let http = answering();
    let answer = stripe
        .accounts()
        .retrieve_capability("id1", "id2", ())
        .await
        .expect("accounts.retrieve_capability");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/accounts/id1/capabilities/id2",
    );

    let http = answering();
    let answer = stripe
        .accounts()
        .update_capability("id1", "id2", ())
        .await
        .expect("accounts.update_capability");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/accounts/id1/capabilities/id2",
    );

    let http = answering();
    let answer = stripe
        .accounts()
        .list_external_accounts("id1", ())
        .await
        .expect("accounts.list_external_accounts");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/accounts/id1/external_accounts",
    );

    let http = answering();
    let answer = stripe
        .accounts()
        .create_external_account("id1", ())
        .await
        .expect("accounts.create_external_account");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/accounts/id1/external_accounts",
    );

    let http = answering();
    let answer = stripe
        .accounts()
        .delete_external_account("id1", "id2", ())
        .await
        .expect("accounts.delete_external_account");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "DELETE",
        "https://api.stripe.com/v1/accounts/id1/external_accounts/id2",
    );

    let http = answering();
    let answer = stripe
        .accounts()
        .retrieve_external_account("id1", "id2", ())
        .await
        .expect("accounts.retrieve_external_account");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/accounts/id1/external_accounts/id2",
    );

    let http = answering();
    let answer = stripe
        .accounts()
        .update_external_account("id1", "id2", ())
        .await
        .expect("accounts.update_external_account");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/accounts/id1/external_accounts/id2",
    );

    let http = answering();
    let answer = stripe
        .accounts()
        .create_login_link("id1", ())
        .await
        .expect("accounts.create_login_link");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/accounts/id1/login_links",
    );

    let http = answering();
    let answer = stripe
        .accounts()
        .list_persons("id1", ())
        .await
        .expect("accounts.list_persons");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/accounts/id1/persons",
    );

    let http = answering();
    let answer = stripe
        .accounts()
        .create_person("id1", ())
        .await
        .expect("accounts.create_person");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/accounts/id1/persons",
    );

    let http = answering();
    let answer = stripe
        .accounts()
        .delete_person("id1", "id2", ())
        .await
        .expect("accounts.delete_person");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "DELETE",
        "https://api.stripe.com/v1/accounts/id1/persons/id2",
    );

    let http = answering();
    let answer = stripe
        .accounts()
        .retrieve_person("id1", "id2", ())
        .await
        .expect("accounts.retrieve_person");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/accounts/id1/persons/id2",
    );

    let http = answering();
    let answer = stripe
        .accounts()
        .update_person("id1", "id2", ())
        .await
        .expect("accounts.update_person");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/accounts/id1/persons/id2",
    );

    let http = answering();
    let answer = stripe
        .accounts()
        .reject("id1", ())
        .await
        .expect("accounts.reject");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/accounts/id1/reject",
    );

    let http = answering();
    let answer = stripe
        .accounts()
        .unreject("id1", ())
        .await
        .expect("accounts.unreject");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/accounts/id1/unreject",
    );
}

#[laravel::test(app = create)]
async fn apple_pay_domains(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .apple_pay_domains()
        .list(())
        .await
        .expect("apple_pay_domains.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/apple_pay/domains");

    let http = answering();
    let answer = stripe
        .apple_pay_domains()
        .create(())
        .await
        .expect("apple_pay_domains.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/apple_pay/domains");

    let http = answering();
    let answer = stripe
        .apple_pay_domains()
        .delete("id1", ())
        .await
        .expect("apple_pay_domains.delete");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "DELETE",
        "https://api.stripe.com/v1/apple_pay/domains/id1",
    );

    let http = answering();
    let answer = stripe
        .apple_pay_domains()
        .retrieve("id1", ())
        .await
        .expect("apple_pay_domains.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/apple_pay/domains/id1",
    );
}

#[laravel::test(app = create)]
async fn application_fees(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .application_fees()
        .list(())
        .await
        .expect("application_fees.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/application_fees");

    let http = answering();
    let answer = stripe
        .application_fees()
        .retrieve_refund("id1", "id2", ())
        .await
        .expect("application_fees.retrieve_refund");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/application_fees/id1/refunds/id2",
    );

    let http = answering();
    let answer = stripe
        .application_fees()
        .update_refund("id1", "id2", ())
        .await
        .expect("application_fees.update_refund");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/application_fees/id1/refunds/id2",
    );

    let http = answering();
    let answer = stripe
        .application_fees()
        .retrieve("id1", ())
        .await
        .expect("application_fees.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/application_fees/id1",
    );

    let http = answering();
    let answer = stripe
        .application_fees()
        .list_refunds("id1", ())
        .await
        .expect("application_fees.list_refunds");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/application_fees/id1/refunds",
    );

    let http = answering();
    let answer = stripe
        .application_fees()
        .create_refund("id1", ())
        .await
        .expect("application_fees.create_refund");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/application_fees/id1/refunds",
    );
}

#[laravel::test(app = create)]
async fn apps_installs(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .apps_installs()
        .list(())
        .await
        .expect("apps_installs.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/apps/installs");

    let http = answering();
    let answer = stripe
        .apps_installs()
        .create(())
        .await
        .expect("apps_installs.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/apps/installs");

    let http = answering();
    let answer = stripe
        .apps_installs()
        .retrieve("id1", ())
        .await
        .expect("apps_installs.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/apps/installs/id1");

    let http = answering();
    let answer = stripe
        .apps_installs()
        .update("id1", ())
        .await
        .expect("apps_installs.update");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/apps/installs/id1");

    let http = answering();
    let answer = stripe
        .apps_installs()
        .uninstall("id1", ())
        .await
        .expect("apps_installs.uninstall");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/apps/installs/id1/uninstall",
    );
}

#[laravel::test(app = create)]
async fn apps_secrets(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .apps_secrets()
        .list(())
        .await
        .expect("apps_secrets.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/apps/secrets");

    let http = answering();
    let answer = stripe
        .apps_secrets()
        .create(())
        .await
        .expect("apps_secrets.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/apps/secrets");

    let http = answering();
    let answer = stripe
        .apps_secrets()
        .delete_where(())
        .await
        .expect("apps_secrets.delete_where");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/apps/secrets/delete",
    );

    let http = answering();
    let answer = stripe
        .apps_secrets()
        .find(())
        .await
        .expect("apps_secrets.find");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/apps/secrets/find");
}

#[laravel::test(app = create)]
async fn balance(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .balance()
        .retrieve(())
        .await
        .expect("balance.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/balance");
}

#[laravel::test(app = create)]
async fn balance_settings(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .balance_settings()
        .retrieve(())
        .await
        .expect("balance_settings.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/balance_settings");

    let http = answering();
    let answer = stripe
        .balance_settings()
        .update(())
        .await
        .expect("balance_settings.update");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/balance_settings");
}

#[laravel::test(app = create)]
async fn balance_transactions(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .balance_transactions()
        .list(())
        .await
        .expect("balance_transactions.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/balance_transactions",
    );

    let http = answering();
    let answer = stripe
        .balance_transactions()
        .retrieve("id1", ())
        .await
        .expect("balance_transactions.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/balance_transactions/id1",
    );
}

#[laravel::test(app = create)]
async fn billing_alerts(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .billing_alerts()
        .list(())
        .await
        .expect("billing_alerts.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/billing/alerts");

    let http = answering();
    let answer = stripe
        .billing_alerts()
        .create(())
        .await
        .expect("billing_alerts.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/billing/alerts");

    let http = answering();
    let answer = stripe
        .billing_alerts()
        .retrieve("id1", ())
        .await
        .expect("billing_alerts.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/billing/alerts/id1");

    let http = answering();
    let answer = stripe
        .billing_alerts()
        .activate("id1", ())
        .await
        .expect("billing_alerts.activate");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/billing/alerts/id1/activate",
    );

    let http = answering();
    let answer = stripe
        .billing_alerts()
        .archive("id1", ())
        .await
        .expect("billing_alerts.archive");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/billing/alerts/id1/archive",
    );

    let http = answering();
    let answer = stripe
        .billing_alerts()
        .deactivate("id1", ())
        .await
        .expect("billing_alerts.deactivate");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/billing/alerts/id1/deactivate",
    );
}

#[laravel::test(app = create)]
async fn billing_credit_balance_summary(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .billing_credit_balance_summary()
        .retrieve(())
        .await
        .expect("billing_credit_balance_summary.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/billing/credit_balance_summary",
    );
}

#[laravel::test(app = create)]
async fn billing_credit_balance_transactions(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .billing_credit_balance_transactions()
        .list(())
        .await
        .expect("billing_credit_balance_transactions.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/billing/credit_balance_transactions",
    );

    let http = answering();
    let answer = stripe
        .billing_credit_balance_transactions()
        .retrieve("id1", ())
        .await
        .expect("billing_credit_balance_transactions.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/billing/credit_balance_transactions/id1",
    );
}

#[laravel::test(app = create)]
async fn billing_credit_grants(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .billing_credit_grants()
        .list(())
        .await
        .expect("billing_credit_grants.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/billing/credit_grants",
    );

    let http = answering();
    let answer = stripe
        .billing_credit_grants()
        .create(())
        .await
        .expect("billing_credit_grants.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/billing/credit_grants",
    );

    let http = answering();
    let answer = stripe
        .billing_credit_grants()
        .retrieve("id1", ())
        .await
        .expect("billing_credit_grants.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/billing/credit_grants/id1",
    );

    let http = answering();
    let answer = stripe
        .billing_credit_grants()
        .update("id1", ())
        .await
        .expect("billing_credit_grants.update");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/billing/credit_grants/id1",
    );

    let http = answering();
    let answer = stripe
        .billing_credit_grants()
        .expire("id1", ())
        .await
        .expect("billing_credit_grants.expire");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/billing/credit_grants/id1/expire",
    );

    let http = answering();
    let answer = stripe
        .billing_credit_grants()
        .void_grant("id1", ())
        .await
        .expect("billing_credit_grants.void_grant");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/billing/credit_grants/id1/void",
    );
}

#[laravel::test(app = create)]
async fn billing_feedback_options(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .billing_feedback_options()
        .list(())
        .await
        .expect("billing_feedback_options.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/billing/feedback_options",
    );

    let http = answering();
    let answer = stripe
        .billing_feedback_options()
        .create(())
        .await
        .expect("billing_feedback_options.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/billing/feedback_options",
    );

    let http = answering();
    let answer = stripe
        .billing_feedback_options()
        .retrieve("id1", ())
        .await
        .expect("billing_feedback_options.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/billing/feedback_options/id1",
    );

    let http = answering();
    let answer = stripe
        .billing_feedback_options()
        .update("id1", ())
        .await
        .expect("billing_feedback_options.update");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/billing/feedback_options/id1",
    );

    let http = answering();
    let answer = stripe
        .billing_feedback_options()
        .deactivate("id1", ())
        .await
        .expect("billing_feedback_options.deactivate");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/billing/feedback_options/id1/deactivate",
    );
}

#[laravel::test(app = create)]
async fn billing_meter_event_adjustments(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .billing_meter_event_adjustments()
        .create(())
        .await
        .expect("billing_meter_event_adjustments.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/billing/meter_event_adjustments",
    );
}

#[laravel::test(app = create)]
async fn billing_meter_events(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .billing_meter_events()
        .create(())
        .await
        .expect("billing_meter_events.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/billing/meter_events",
    );
}

#[laravel::test(app = create)]
async fn billing_meters(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .billing_meters()
        .list(())
        .await
        .expect("billing_meters.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/billing/meters");

    let http = answering();
    let answer = stripe
        .billing_meters()
        .create(())
        .await
        .expect("billing_meters.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/billing/meters");

    let http = answering();
    let answer = stripe
        .billing_meters()
        .retrieve("id1", ())
        .await
        .expect("billing_meters.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/billing/meters/id1");

    let http = answering();
    let answer = stripe
        .billing_meters()
        .update("id1", ())
        .await
        .expect("billing_meters.update");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/billing/meters/id1",
    );

    let http = answering();
    let answer = stripe
        .billing_meters()
        .deactivate("id1", ())
        .await
        .expect("billing_meters.deactivate");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/billing/meters/id1/deactivate",
    );

    let http = answering();
    let answer = stripe
        .billing_meters()
        .list_event_summaries("id1", ())
        .await
        .expect("billing_meters.list_event_summaries");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/billing/meters/id1/event_summaries",
    );

    let http = answering();
    let answer = stripe
        .billing_meters()
        .reactivate("id1", ())
        .await
        .expect("billing_meters.reactivate");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/billing/meters/id1/reactivate",
    );
}

#[laravel::test(app = create)]
async fn billing_portal_configurations(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .billing_portal_configurations()
        .list(())
        .await
        .expect("billing_portal_configurations.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/billing_portal/configurations",
    );

    let http = answering();
    let answer = stripe
        .billing_portal_configurations()
        .create(())
        .await
        .expect("billing_portal_configurations.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/billing_portal/configurations",
    );

    let http = answering();
    let answer = stripe
        .billing_portal_configurations()
        .retrieve("id1", ())
        .await
        .expect("billing_portal_configurations.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/billing_portal/configurations/id1",
    );

    let http = answering();
    let answer = stripe
        .billing_portal_configurations()
        .update("id1", ())
        .await
        .expect("billing_portal_configurations.update");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/billing_portal/configurations/id1",
    );
}

#[laravel::test(app = create)]
async fn billing_portal_sessions(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .billing_portal_sessions()
        .create(())
        .await
        .expect("billing_portal_sessions.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/billing_portal/sessions",
    );
}

#[laravel::test(app = create)]
async fn charges(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe.charges().list(()).await.expect("charges.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/charges");

    let http = answering();
    let answer = stripe.charges().create(()).await.expect("charges.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/charges");

    let http = answering();
    let answer = stripe.charges().search(()).await.expect("charges.search");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/charges/search");

    let http = answering();
    let answer = stripe
        .charges()
        .retrieve("id1", ())
        .await
        .expect("charges.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/charges/id1");

    let http = answering();
    let answer = stripe
        .charges()
        .update("id1", ())
        .await
        .expect("charges.update");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/charges/id1");

    let http = answering();
    let answer = stripe
        .charges()
        .capture("id1", ())
        .await
        .expect("charges.capture");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/charges/id1/capture",
    );

    let http = answering();
    let answer = stripe
        .charges()
        .list_refunds("id1", ())
        .await
        .expect("charges.list_refunds");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/charges/id1/refunds",
    );

    let http = answering();
    let answer = stripe
        .charges()
        .retrieve_refund("id1", "id2", ())
        .await
        .expect("charges.retrieve_refund");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/charges/id1/refunds/id2",
    );
}

#[laravel::test(app = create)]
async fn checkout_sessions(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .checkout_sessions()
        .list(())
        .await
        .expect("checkout_sessions.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/checkout/sessions");

    let http = answering();
    let answer = stripe
        .checkout_sessions()
        .create(())
        .await
        .expect("checkout_sessions.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/checkout/sessions");

    let http = answering();
    let answer = stripe
        .checkout_sessions()
        .retrieve("id1", ())
        .await
        .expect("checkout_sessions.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/checkout/sessions/id1",
    );

    let http = answering();
    let answer = stripe
        .checkout_sessions()
        .update("id1", ())
        .await
        .expect("checkout_sessions.update");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/checkout/sessions/id1",
    );

    let http = answering();
    let answer = stripe
        .checkout_sessions()
        .expire("id1", ())
        .await
        .expect("checkout_sessions.expire");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/checkout/sessions/id1/expire",
    );

    let http = answering();
    let answer = stripe
        .checkout_sessions()
        .list_line_items("id1", ())
        .await
        .expect("checkout_sessions.list_line_items");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/checkout/sessions/id1/line_items",
    );
}

#[laravel::test(app = create)]
async fn climate_orders(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .climate_orders()
        .list(())
        .await
        .expect("climate_orders.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/climate/orders");

    let http = answering();
    let answer = stripe
        .climate_orders()
        .create(())
        .await
        .expect("climate_orders.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/climate/orders");

    let http = answering();
    let answer = stripe
        .climate_orders()
        .retrieve("id1", ())
        .await
        .expect("climate_orders.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/climate/orders/id1");

    let http = answering();
    let answer = stripe
        .climate_orders()
        .update("id1", ())
        .await
        .expect("climate_orders.update");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/climate/orders/id1",
    );

    let http = answering();
    let answer = stripe
        .climate_orders()
        .cancel("id1", ())
        .await
        .expect("climate_orders.cancel");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/climate/orders/id1/cancel",
    );
}

#[laravel::test(app = create)]
async fn climate_products(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .climate_products()
        .list(())
        .await
        .expect("climate_products.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/climate/products");

    let http = answering();
    let answer = stripe
        .climate_products()
        .retrieve("id1", ())
        .await
        .expect("climate_products.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/climate/products/id1",
    );
}

#[laravel::test(app = create)]
async fn climate_suppliers(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .climate_suppliers()
        .list(())
        .await
        .expect("climate_suppliers.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/climate/suppliers");

    let http = answering();
    let answer = stripe
        .climate_suppliers()
        .retrieve("id1", ())
        .await
        .expect("climate_suppliers.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/climate/suppliers/id1",
    );
}

#[laravel::test(app = create)]
async fn confirmation_tokens(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .confirmation_tokens()
        .retrieve("id1", ())
        .await
        .expect("confirmation_tokens.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/confirmation_tokens/id1",
    );
}

#[laravel::test(app = create)]
async fn country_specs(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .country_specs()
        .list(())
        .await
        .expect("country_specs.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/country_specs");

    let http = answering();
    let answer = stripe
        .country_specs()
        .retrieve("id1", ())
        .await
        .expect("country_specs.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/country_specs/id1");
}

#[laravel::test(app = create)]
async fn coupons(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe.coupons().list(()).await.expect("coupons.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/coupons");

    let http = answering();
    let answer = stripe.coupons().create(()).await.expect("coupons.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/coupons");

    let http = answering();
    let answer = stripe
        .coupons()
        .delete("id1", ())
        .await
        .expect("coupons.delete");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "DELETE", "https://api.stripe.com/v1/coupons/id1");

    let http = answering();
    let answer = stripe
        .coupons()
        .retrieve("id1", ())
        .await
        .expect("coupons.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/coupons/id1");

    let http = answering();
    let answer = stripe
        .coupons()
        .update("id1", ())
        .await
        .expect("coupons.update");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/coupons/id1");
}

#[laravel::test(app = create)]
async fn credit_notes(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .credit_notes()
        .list(())
        .await
        .expect("credit_notes.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/credit_notes");

    let http = answering();
    let answer = stripe
        .credit_notes()
        .create(())
        .await
        .expect("credit_notes.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/credit_notes");

    let http = answering();
    let answer = stripe
        .credit_notes()
        .preview(())
        .await
        .expect("credit_notes.preview");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/credit_notes/preview",
    );

    let http = answering();
    let answer = stripe
        .credit_notes()
        .preview_lines(())
        .await
        .expect("credit_notes.preview_lines");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/credit_notes/preview/lines",
    );

    let http = answering();
    let answer = stripe
        .credit_notes()
        .list_lines("id1", ())
        .await
        .expect("credit_notes.list_lines");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/credit_notes/id1/lines",
    );

    let http = answering();
    let answer = stripe
        .credit_notes()
        .retrieve("id1", ())
        .await
        .expect("credit_notes.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/credit_notes/id1");

    let http = answering();
    let answer = stripe
        .credit_notes()
        .update("id1", ())
        .await
        .expect("credit_notes.update");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/credit_notes/id1");

    let http = answering();
    let answer = stripe
        .credit_notes()
        .void_credit_note("id1", ())
        .await
        .expect("credit_notes.void_credit_note");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/credit_notes/id1/void",
    );
}

#[laravel::test(app = create)]
async fn customer_sessions(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .customer_sessions()
        .create(())
        .await
        .expect("customer_sessions.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/customer_sessions");
}

#[laravel::test(app = create)]
async fn customers(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe.customers().list(()).await.expect("customers.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/customers");

    let http = answering();
    let answer = stripe
        .customers()
        .create(())
        .await
        .expect("customers.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/customers");

    let http = answering();
    let answer = stripe
        .customers()
        .search(())
        .await
        .expect("customers.search");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/customers/search");

    let http = answering();
    let answer = stripe
        .customers()
        .delete("id1", ())
        .await
        .expect("customers.delete");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "DELETE", "https://api.stripe.com/v1/customers/id1");

    let http = answering();
    let answer = stripe
        .customers()
        .retrieve("id1", ())
        .await
        .expect("customers.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/customers/id1");

    let http = answering();
    let answer = stripe
        .customers()
        .update("id1", ())
        .await
        .expect("customers.update");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/customers/id1");

    let http = answering();
    let answer = stripe
        .customers()
        .list_balance_transactions("id1", ())
        .await
        .expect("customers.list_balance_transactions");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/customers/id1/balance_transactions",
    );

    let http = answering();
    let answer = stripe
        .customers()
        .create_balance_transaction("id1", ())
        .await
        .expect("customers.create_balance_transaction");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/customers/id1/balance_transactions",
    );

    let http = answering();
    let answer = stripe
        .customers()
        .retrieve_balance_transaction("id1", "id2", ())
        .await
        .expect("customers.retrieve_balance_transaction");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/customers/id1/balance_transactions/id2",
    );

    let http = answering();
    let answer = stripe
        .customers()
        .update_balance_transaction("id1", "id2", ())
        .await
        .expect("customers.update_balance_transaction");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/customers/id1/balance_transactions/id2",
    );

    let http = answering();
    let answer = stripe
        .customers()
        .retrieve_cash_balance("id1", ())
        .await
        .expect("customers.retrieve_cash_balance");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/customers/id1/cash_balance",
    );

    let http = answering();
    let answer = stripe
        .customers()
        .update_cash_balance("id1", ())
        .await
        .expect("customers.update_cash_balance");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/customers/id1/cash_balance",
    );

    let http = answering();
    let answer = stripe
        .customers()
        .list_cash_balance_transactions("id1", ())
        .await
        .expect("customers.list_cash_balance_transactions");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/customers/id1/cash_balance_transactions",
    );

    let http = answering();
    let answer = stripe
        .customers()
        .retrieve_cash_balance_transaction("id1", "id2", ())
        .await
        .expect("customers.retrieve_cash_balance_transaction");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/customers/id1/cash_balance_transactions/id2",
    );

    let http = answering();
    let answer = stripe
        .customers()
        .delete_discount("id1", ())
        .await
        .expect("customers.delete_discount");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "DELETE",
        "https://api.stripe.com/v1/customers/id1/discount",
    );

    let http = answering();
    let answer = stripe
        .customers()
        .create_funding_instructions("id1", ())
        .await
        .expect("customers.create_funding_instructions");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/customers/id1/funding_instructions",
    );

    let http = answering();
    let answer = stripe
        .customers()
        .list_payment_methods("id1", ())
        .await
        .expect("customers.list_payment_methods");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/customers/id1/payment_methods",
    );

    let http = answering();
    let answer = stripe
        .customers()
        .retrieve_payment_method("id1", "id2", ())
        .await
        .expect("customers.retrieve_payment_method");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/customers/id1/payment_methods/id2",
    );

    let http = answering();
    let answer = stripe
        .customers()
        .list_sources("id1", ())
        .await
        .expect("customers.list_sources");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/customers/id1/sources",
    );

    let http = answering();
    let answer = stripe
        .customers()
        .create_source("id1", ())
        .await
        .expect("customers.create_source");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/customers/id1/sources",
    );

    let http = answering();
    let answer = stripe
        .customers()
        .delete_source("id1", "id2", ())
        .await
        .expect("customers.delete_source");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "DELETE",
        "https://api.stripe.com/v1/customers/id1/sources/id2",
    );

    let http = answering();
    let answer = stripe
        .customers()
        .retrieve_source("id1", "id2", ())
        .await
        .expect("customers.retrieve_source");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/customers/id1/sources/id2",
    );

    let http = answering();
    let answer = stripe
        .customers()
        .update_source("id1", "id2", ())
        .await
        .expect("customers.update_source");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/customers/id1/sources/id2",
    );

    let http = answering();
    let answer = stripe
        .customers()
        .verify_source("id1", "id2", ())
        .await
        .expect("customers.verify_source");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/customers/id1/sources/id2/verify",
    );

    let http = answering();
    let answer = stripe
        .customers()
        .list_tax_ids("id1", ())
        .await
        .expect("customers.list_tax_ids");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/customers/id1/tax_ids",
    );

    let http = answering();
    let answer = stripe
        .customers()
        .create_tax_id("id1", ())
        .await
        .expect("customers.create_tax_id");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/customers/id1/tax_ids",
    );

    let http = answering();
    let answer = stripe
        .customers()
        .delete_tax_id("id1", "id2", ())
        .await
        .expect("customers.delete_tax_id");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "DELETE",
        "https://api.stripe.com/v1/customers/id1/tax_ids/id2",
    );

    let http = answering();
    let answer = stripe
        .customers()
        .retrieve_tax_id("id1", "id2", ())
        .await
        .expect("customers.retrieve_tax_id");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/customers/id1/tax_ids/id2",
    );
}

#[laravel::test(app = create)]
async fn disputes(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe.disputes().list(()).await.expect("disputes.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/disputes");

    let http = answering();
    let answer = stripe
        .disputes()
        .retrieve("id1", ())
        .await
        .expect("disputes.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/disputes/id1");

    let http = answering();
    let answer = stripe
        .disputes()
        .update("id1", ())
        .await
        .expect("disputes.update");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/disputes/id1");

    let http = answering();
    let answer = stripe
        .disputes()
        .close("id1", ())
        .await
        .expect("disputes.close");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/disputes/id1/close",
    );
}

#[laravel::test(app = create)]
async fn entitlements_active_entitlements(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .entitlements_active_entitlements()
        .list(())
        .await
        .expect("entitlements_active_entitlements.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/entitlements/active_entitlements",
    );

    let http = answering();
    let answer = stripe
        .entitlements_active_entitlements()
        .retrieve("id1", ())
        .await
        .expect("entitlements_active_entitlements.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/entitlements/active_entitlements/id1",
    );
}

#[laravel::test(app = create)]
async fn entitlements_features(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .entitlements_features()
        .list(())
        .await
        .expect("entitlements_features.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/entitlements/features",
    );

    let http = answering();
    let answer = stripe
        .entitlements_features()
        .create(())
        .await
        .expect("entitlements_features.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/entitlements/features",
    );

    let http = answering();
    let answer = stripe
        .entitlements_features()
        .retrieve("id1", ())
        .await
        .expect("entitlements_features.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/entitlements/features/id1",
    );

    let http = answering();
    let answer = stripe
        .entitlements_features()
        .update("id1", ())
        .await
        .expect("entitlements_features.update");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/entitlements/features/id1",
    );
}

#[laravel::test(app = create)]
async fn ephemeral_keys(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .ephemeral_keys()
        .create(())
        .await
        .expect("ephemeral_keys.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/ephemeral_keys");

    let http = answering();
    let answer = stripe
        .ephemeral_keys()
        .delete("id1", ())
        .await
        .expect("ephemeral_keys.delete");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "DELETE",
        "https://api.stripe.com/v1/ephemeral_keys/id1",
    );
}

#[laravel::test(app = create)]
async fn events(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe.events().list(()).await.expect("events.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/events");

    let http = answering();
    let answer = stripe
        .events()
        .retrieve("id1", ())
        .await
        .expect("events.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/events/id1");
}

#[laravel::test(app = create)]
async fn exchange_rates(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .exchange_rates()
        .list(())
        .await
        .expect("exchange_rates.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/exchange_rates");

    let http = answering();
    let answer = stripe
        .exchange_rates()
        .retrieve("id1", ())
        .await
        .expect("exchange_rates.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/exchange_rates/id1");
}

#[laravel::test(app = create)]
async fn file_links(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe.file_links().list(()).await.expect("file_links.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/file_links");

    let http = answering();
    let answer = stripe
        .file_links()
        .create(())
        .await
        .expect("file_links.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/file_links");

    let http = answering();
    let answer = stripe
        .file_links()
        .retrieve("id1", ())
        .await
        .expect("file_links.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/file_links/id1");

    let http = answering();
    let answer = stripe
        .file_links()
        .update("id1", ())
        .await
        .expect("file_links.update");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/file_links/id1");
}

#[laravel::test(app = create)]
async fn files(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe.files().list(()).await.expect("files.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/files");

    let http = answering();
    let answer = stripe
        .files()
        .create(&Upload::new("a.pdf", b"file".to_vec()), ())
        .await
        .expect("files.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://files.stripe.com/v1/files");

    let http = answering();
    let answer = stripe
        .files()
        .retrieve("id1", ())
        .await
        .expect("files.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/files/id1");
}

#[laravel::test(app = create)]
async fn financial_connections_accounts(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .financial_connections_accounts()
        .list(())
        .await
        .expect("financial_connections_accounts.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/financial_connections/accounts",
    );

    let http = answering();
    let answer = stripe
        .financial_connections_accounts()
        .retrieve("id1", ())
        .await
        .expect("financial_connections_accounts.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/financial_connections/accounts/id1",
    );

    let http = answering();
    let answer = stripe
        .financial_connections_accounts()
        .disconnect("id1", ())
        .await
        .expect("financial_connections_accounts.disconnect");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/financial_connections/accounts/id1/disconnect",
    );

    let http = answering();
    let answer = stripe
        .financial_connections_accounts()
        .list_owners("id1", ())
        .await
        .expect("financial_connections_accounts.list_owners");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/financial_connections/accounts/id1/owners",
    );

    let http = answering();
    let answer = stripe
        .financial_connections_accounts()
        .refresh("id1", ())
        .await
        .expect("financial_connections_accounts.refresh");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/financial_connections/accounts/id1/refresh",
    );

    let http = answering();
    let answer = stripe
        .financial_connections_accounts()
        .subscribe("id1", ())
        .await
        .expect("financial_connections_accounts.subscribe");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/financial_connections/accounts/id1/subscribe",
    );

    let http = answering();
    let answer = stripe
        .financial_connections_accounts()
        .unsubscribe("id1", ())
        .await
        .expect("financial_connections_accounts.unsubscribe");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/financial_connections/accounts/id1/unsubscribe",
    );
}

#[laravel::test(app = create)]
async fn financial_connections_sessions(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .financial_connections_sessions()
        .create(())
        .await
        .expect("financial_connections_sessions.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/financial_connections/sessions",
    );

    let http = answering();
    let answer = stripe
        .financial_connections_sessions()
        .retrieve("id1", ())
        .await
        .expect("financial_connections_sessions.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/financial_connections/sessions/id1",
    );
}

#[laravel::test(app = create)]
async fn financial_connections_transactions(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .financial_connections_transactions()
        .list(())
        .await
        .expect("financial_connections_transactions.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/financial_connections/transactions",
    );

    let http = answering();
    let answer = stripe
        .financial_connections_transactions()
        .retrieve("id1", ())
        .await
        .expect("financial_connections_transactions.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/financial_connections/transactions/id1",
    );
}

#[laravel::test(app = create)]
async fn forwarding_requests(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .forwarding_requests()
        .list(())
        .await
        .expect("forwarding_requests.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/forwarding/requests",
    );

    let http = answering();
    let answer = stripe
        .forwarding_requests()
        .create(())
        .await
        .expect("forwarding_requests.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/forwarding/requests",
    );

    let http = answering();
    let answer = stripe
        .forwarding_requests()
        .retrieve("id1", ())
        .await
        .expect("forwarding_requests.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/forwarding/requests/id1",
    );
}

#[laravel::test(app = create)]
async fn identity_verification_reports(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .identity_verification_reports()
        .list(())
        .await
        .expect("identity_verification_reports.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/identity/verification_reports",
    );

    let http = answering();
    let answer = stripe
        .identity_verification_reports()
        .retrieve("id1", ())
        .await
        .expect("identity_verification_reports.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/identity/verification_reports/id1",
    );
}

#[laravel::test(app = create)]
async fn identity_verification_sessions(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .identity_verification_sessions()
        .list(())
        .await
        .expect("identity_verification_sessions.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/identity/verification_sessions",
    );

    let http = answering();
    let answer = stripe
        .identity_verification_sessions()
        .create(())
        .await
        .expect("identity_verification_sessions.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/identity/verification_sessions",
    );

    let http = answering();
    let answer = stripe
        .identity_verification_sessions()
        .retrieve("id1", ())
        .await
        .expect("identity_verification_sessions.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/identity/verification_sessions/id1",
    );

    let http = answering();
    let answer = stripe
        .identity_verification_sessions()
        .update("id1", ())
        .await
        .expect("identity_verification_sessions.update");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/identity/verification_sessions/id1",
    );

    let http = answering();
    let answer = stripe
        .identity_verification_sessions()
        .cancel("id1", ())
        .await
        .expect("identity_verification_sessions.cancel");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/identity/verification_sessions/id1/cancel",
    );

    let http = answering();
    let answer = stripe
        .identity_verification_sessions()
        .redact("id1", ())
        .await
        .expect("identity_verification_sessions.redact");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/identity/verification_sessions/id1/redact",
    );
}

#[laravel::test(app = create)]
async fn invoice_items(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .invoice_items()
        .list(())
        .await
        .expect("invoice_items.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/invoiceitems");

    let http = answering();
    let answer = stripe
        .invoice_items()
        .create(())
        .await
        .expect("invoice_items.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/invoiceitems");

    let http = answering();
    let answer = stripe
        .invoice_items()
        .delete("id1", ())
        .await
        .expect("invoice_items.delete");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "DELETE",
        "https://api.stripe.com/v1/invoiceitems/id1",
    );

    let http = answering();
    let answer = stripe
        .invoice_items()
        .retrieve("id1", ())
        .await
        .expect("invoice_items.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/invoiceitems/id1");

    let http = answering();
    let answer = stripe
        .invoice_items()
        .update("id1", ())
        .await
        .expect("invoice_items.update");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/invoiceitems/id1");
}

#[laravel::test(app = create)]
async fn invoice_payments(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .invoice_payments()
        .list(())
        .await
        .expect("invoice_payments.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/invoice_payments");

    let http = answering();
    let answer = stripe
        .invoice_payments()
        .retrieve("id1", ())
        .await
        .expect("invoice_payments.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/invoice_payments/id1",
    );
}

#[laravel::test(app = create)]
async fn invoice_rendering_templates(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .invoice_rendering_templates()
        .list(())
        .await
        .expect("invoice_rendering_templates.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/invoice_rendering_templates",
    );

    let http = answering();
    let answer = stripe
        .invoice_rendering_templates()
        .retrieve("id1", ())
        .await
        .expect("invoice_rendering_templates.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/invoice_rendering_templates/id1",
    );

    let http = answering();
    let answer = stripe
        .invoice_rendering_templates()
        .archive("id1", ())
        .await
        .expect("invoice_rendering_templates.archive");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/invoice_rendering_templates/id1/archive",
    );

    let http = answering();
    let answer = stripe
        .invoice_rendering_templates()
        .unarchive("id1", ())
        .await
        .expect("invoice_rendering_templates.unarchive");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/invoice_rendering_templates/id1/unarchive",
    );
}

#[laravel::test(app = create)]
async fn invoices(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe.invoices().list(()).await.expect("invoices.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/invoices");

    let http = answering();
    let answer = stripe.invoices().create(()).await.expect("invoices.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/invoices");

    let http = answering();
    let answer = stripe
        .invoices()
        .create_preview(())
        .await
        .expect("invoices.create_preview");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/invoices/create_preview",
    );

    let http = answering();
    let answer = stripe.invoices().search(()).await.expect("invoices.search");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/invoices/search");

    let http = answering();
    let answer = stripe
        .invoices()
        .delete("id1", ())
        .await
        .expect("invoices.delete");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "DELETE", "https://api.stripe.com/v1/invoices/id1");

    let http = answering();
    let answer = stripe
        .invoices()
        .retrieve("id1", ())
        .await
        .expect("invoices.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/invoices/id1");

    let http = answering();
    let answer = stripe
        .invoices()
        .update("id1", ())
        .await
        .expect("invoices.update");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/invoices/id1");

    let http = answering();
    let answer = stripe
        .invoices()
        .add_lines("id1", ())
        .await
        .expect("invoices.add_lines");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/invoices/id1/add_lines",
    );

    let http = answering();
    let answer = stripe
        .invoices()
        .attach_payment("id1", ())
        .await
        .expect("invoices.attach_payment");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/invoices/id1/attach_payment",
    );

    let http = answering();
    let answer = stripe
        .invoices()
        .finalize_invoice("id1", ())
        .await
        .expect("invoices.finalize_invoice");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/invoices/id1/finalize",
    );

    let http = answering();
    let answer = stripe
        .invoices()
        .list_lines("id1", ())
        .await
        .expect("invoices.list_lines");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/invoices/id1/lines");

    let http = answering();
    let answer = stripe
        .invoices()
        .update_line("id1", "id2", ())
        .await
        .expect("invoices.update_line");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/invoices/id1/lines/id2",
    );

    let http = answering();
    let answer = stripe
        .invoices()
        .mark_uncollectible("id1", ())
        .await
        .expect("invoices.mark_uncollectible");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/invoices/id1/mark_uncollectible",
    );

    let http = answering();
    let answer = stripe
        .invoices()
        .pay("id1", ())
        .await
        .expect("invoices.pay");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/invoices/id1/pay");

    let http = answering();
    let answer = stripe
        .invoices()
        .remove_lines("id1", ())
        .await
        .expect("invoices.remove_lines");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/invoices/id1/remove_lines",
    );

    let http = answering();
    let answer = stripe
        .invoices()
        .send_invoice("id1", ())
        .await
        .expect("invoices.send_invoice");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/invoices/id1/send");

    let http = answering();
    let answer = stripe
        .invoices()
        .update_lines("id1", ())
        .await
        .expect("invoices.update_lines");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/invoices/id1/update_lines",
    );

    let http = answering();
    let answer = stripe
        .invoices()
        .void_invoice("id1", ())
        .await
        .expect("invoices.void_invoice");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/invoices/id1/void");
}

#[laravel::test(app = create)]
async fn issuing_authorizations(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .issuing_authorizations()
        .list(())
        .await
        .expect("issuing_authorizations.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/issuing/authorizations",
    );

    let http = answering();
    let answer = stripe
        .issuing_authorizations()
        .retrieve("id1", ())
        .await
        .expect("issuing_authorizations.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/issuing/authorizations/id1",
    );

    let http = answering();
    let answer = stripe
        .issuing_authorizations()
        .update("id1", ())
        .await
        .expect("issuing_authorizations.update");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/issuing/authorizations/id1",
    );

    let http = answering();
    let answer = stripe
        .issuing_authorizations()
        .approve("id1", ())
        .await
        .expect("issuing_authorizations.approve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/issuing/authorizations/id1/approve",
    );

    let http = answering();
    let answer = stripe
        .issuing_authorizations()
        .decline("id1", ())
        .await
        .expect("issuing_authorizations.decline");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/issuing/authorizations/id1/decline",
    );
}

#[laravel::test(app = create)]
async fn issuing_cardholders(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .issuing_cardholders()
        .list(())
        .await
        .expect("issuing_cardholders.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/issuing/cardholders",
    );

    let http = answering();
    let answer = stripe
        .issuing_cardholders()
        .create(())
        .await
        .expect("issuing_cardholders.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/issuing/cardholders",
    );

    let http = answering();
    let answer = stripe
        .issuing_cardholders()
        .retrieve("id1", ())
        .await
        .expect("issuing_cardholders.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/issuing/cardholders/id1",
    );

    let http = answering();
    let answer = stripe
        .issuing_cardholders()
        .update("id1", ())
        .await
        .expect("issuing_cardholders.update");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/issuing/cardholders/id1",
    );
}

#[laravel::test(app = create)]
async fn issuing_cards(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .issuing_cards()
        .list(())
        .await
        .expect("issuing_cards.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/issuing/cards");

    let http = answering();
    let answer = stripe
        .issuing_cards()
        .create(())
        .await
        .expect("issuing_cards.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/issuing/cards");

    let http = answering();
    let answer = stripe
        .issuing_cards()
        .retrieve("id1", ())
        .await
        .expect("issuing_cards.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/issuing/cards/id1");

    let http = answering();
    let answer = stripe
        .issuing_cards()
        .update("id1", ())
        .await
        .expect("issuing_cards.update");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/issuing/cards/id1");
}

#[laravel::test(app = create)]
async fn issuing_disputes(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .issuing_disputes()
        .list(())
        .await
        .expect("issuing_disputes.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/issuing/disputes");

    let http = answering();
    let answer = stripe
        .issuing_disputes()
        .create(())
        .await
        .expect("issuing_disputes.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/issuing/disputes");

    let http = answering();
    let answer = stripe
        .issuing_disputes()
        .retrieve("id1", ())
        .await
        .expect("issuing_disputes.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/issuing/disputes/id1",
    );

    let http = answering();
    let answer = stripe
        .issuing_disputes()
        .update("id1", ())
        .await
        .expect("issuing_disputes.update");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/issuing/disputes/id1",
    );

    let http = answering();
    let answer = stripe
        .issuing_disputes()
        .submit("id1", ())
        .await
        .expect("issuing_disputes.submit");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/issuing/disputes/id1/submit",
    );
}

#[laravel::test(app = create)]
async fn issuing_personalization_designs(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .issuing_personalization_designs()
        .list(())
        .await
        .expect("issuing_personalization_designs.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/issuing/personalization_designs",
    );

    let http = answering();
    let answer = stripe
        .issuing_personalization_designs()
        .create(())
        .await
        .expect("issuing_personalization_designs.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/issuing/personalization_designs",
    );

    let http = answering();
    let answer = stripe
        .issuing_personalization_designs()
        .retrieve("id1", ())
        .await
        .expect("issuing_personalization_designs.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/issuing/personalization_designs/id1",
    );

    let http = answering();
    let answer = stripe
        .issuing_personalization_designs()
        .update("id1", ())
        .await
        .expect("issuing_personalization_designs.update");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/issuing/personalization_designs/id1",
    );
}

#[laravel::test(app = create)]
async fn issuing_physical_bundles(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .issuing_physical_bundles()
        .list(())
        .await
        .expect("issuing_physical_bundles.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/issuing/physical_bundles",
    );

    let http = answering();
    let answer = stripe
        .issuing_physical_bundles()
        .retrieve("id1", ())
        .await
        .expect("issuing_physical_bundles.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/issuing/physical_bundles/id1",
    );
}

#[laravel::test(app = create)]
async fn issuing_tokens(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .issuing_tokens()
        .list(())
        .await
        .expect("issuing_tokens.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/issuing/tokens");

    let http = answering();
    let answer = stripe
        .issuing_tokens()
        .retrieve("id1", ())
        .await
        .expect("issuing_tokens.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/issuing/tokens/id1");

    let http = answering();
    let answer = stripe
        .issuing_tokens()
        .update("id1", ())
        .await
        .expect("issuing_tokens.update");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/issuing/tokens/id1",
    );
}

#[laravel::test(app = create)]
async fn issuing_transactions(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .issuing_transactions()
        .list(())
        .await
        .expect("issuing_transactions.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/issuing/transactions",
    );

    let http = answering();
    let answer = stripe
        .issuing_transactions()
        .retrieve("id1", ())
        .await
        .expect("issuing_transactions.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/issuing/transactions/id1",
    );

    let http = answering();
    let answer = stripe
        .issuing_transactions()
        .update("id1", ())
        .await
        .expect("issuing_transactions.update");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/issuing/transactions/id1",
    );
}

#[laravel::test(app = create)]
async fn mandates(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .mandates()
        .retrieve("id1", ())
        .await
        .expect("mandates.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/mandates/id1");
}

#[laravel::test(app = create)]
async fn payment_attempt_records(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .payment_attempt_records()
        .list(())
        .await
        .expect("payment_attempt_records.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/payment_attempt_records",
    );

    let http = answering();
    let answer = stripe
        .payment_attempt_records()
        .retrieve("id1", ())
        .await
        .expect("payment_attempt_records.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/payment_attempt_records/id1",
    );
}

#[laravel::test(app = create)]
async fn payment_intents(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .payment_intents()
        .list(())
        .await
        .expect("payment_intents.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/payment_intents");

    let http = answering();
    let answer = stripe
        .payment_intents()
        .create(())
        .await
        .expect("payment_intents.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/payment_intents");

    let http = answering();
    let answer = stripe
        .payment_intents()
        .search(())
        .await
        .expect("payment_intents.search");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/payment_intents/search",
    );

    let http = answering();
    let answer = stripe
        .payment_intents()
        .retrieve("id1", ())
        .await
        .expect("payment_intents.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/payment_intents/id1",
    );

    let http = answering();
    let answer = stripe
        .payment_intents()
        .update("id1", ())
        .await
        .expect("payment_intents.update");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/payment_intents/id1",
    );

    let http = answering();
    let answer = stripe
        .payment_intents()
        .list_amount_details_line_items("id1", ())
        .await
        .expect("payment_intents.list_amount_details_line_items");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/payment_intents/id1/amount_details_line_items",
    );

    let http = answering();
    let answer = stripe
        .payment_intents()
        .apply_customer_balance("id1", ())
        .await
        .expect("payment_intents.apply_customer_balance");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/payment_intents/id1/apply_customer_balance",
    );

    let http = answering();
    let answer = stripe
        .payment_intents()
        .cancel("id1", ())
        .await
        .expect("payment_intents.cancel");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/payment_intents/id1/cancel",
    );

    let http = answering();
    let answer = stripe
        .payment_intents()
        .capture("id1", ())
        .await
        .expect("payment_intents.capture");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/payment_intents/id1/capture",
    );

    let http = answering();
    let answer = stripe
        .payment_intents()
        .confirm("id1", ())
        .await
        .expect("payment_intents.confirm");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/payment_intents/id1/confirm",
    );

    let http = answering();
    let answer = stripe
        .payment_intents()
        .increment_authorization("id1", ())
        .await
        .expect("payment_intents.increment_authorization");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/payment_intents/id1/increment_authorization",
    );

    let http = answering();
    let answer = stripe
        .payment_intents()
        .verify_microdeposits("id1", ())
        .await
        .expect("payment_intents.verify_microdeposits");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/payment_intents/id1/verify_microdeposits",
    );
}

#[laravel::test(app = create)]
async fn payment_links(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .payment_links()
        .list(())
        .await
        .expect("payment_links.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/payment_links");

    let http = answering();
    let answer = stripe
        .payment_links()
        .create(())
        .await
        .expect("payment_links.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/payment_links");

    let http = answering();
    let answer = stripe
        .payment_links()
        .retrieve("id1", ())
        .await
        .expect("payment_links.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/payment_links/id1");

    let http = answering();
    let answer = stripe
        .payment_links()
        .update("id1", ())
        .await
        .expect("payment_links.update");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/payment_links/id1");

    let http = answering();
    let answer = stripe
        .payment_links()
        .list_line_items("id1", ())
        .await
        .expect("payment_links.list_line_items");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/payment_links/id1/line_items",
    );
}

#[laravel::test(app = create)]
async fn payment_method_configurations(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .payment_method_configurations()
        .list(())
        .await
        .expect("payment_method_configurations.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/payment_method_configurations",
    );

    let http = answering();
    let answer = stripe
        .payment_method_configurations()
        .create(())
        .await
        .expect("payment_method_configurations.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/payment_method_configurations",
    );

    let http = answering();
    let answer = stripe
        .payment_method_configurations()
        .retrieve("id1", ())
        .await
        .expect("payment_method_configurations.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/payment_method_configurations/id1",
    );

    let http = answering();
    let answer = stripe
        .payment_method_configurations()
        .update("id1", ())
        .await
        .expect("payment_method_configurations.update");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/payment_method_configurations/id1",
    );
}

#[laravel::test(app = create)]
async fn payment_method_domains(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .payment_method_domains()
        .list(())
        .await
        .expect("payment_method_domains.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/payment_method_domains",
    );

    let http = answering();
    let answer = stripe
        .payment_method_domains()
        .create(())
        .await
        .expect("payment_method_domains.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/payment_method_domains",
    );

    let http = answering();
    let answer = stripe
        .payment_method_domains()
        .retrieve("id1", ())
        .await
        .expect("payment_method_domains.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/payment_method_domains/id1",
    );

    let http = answering();
    let answer = stripe
        .payment_method_domains()
        .update("id1", ())
        .await
        .expect("payment_method_domains.update");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/payment_method_domains/id1",
    );

    let http = answering();
    let answer = stripe
        .payment_method_domains()
        .validate("id1", ())
        .await
        .expect("payment_method_domains.validate");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/payment_method_domains/id1/validate",
    );
}

#[laravel::test(app = create)]
async fn payment_methods(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .payment_methods()
        .list(())
        .await
        .expect("payment_methods.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/payment_methods");

    let http = answering();
    let answer = stripe
        .payment_methods()
        .create(())
        .await
        .expect("payment_methods.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/payment_methods");

    let http = answering();
    let answer = stripe
        .payment_methods()
        .retrieve("id1", ())
        .await
        .expect("payment_methods.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/payment_methods/id1",
    );

    let http = answering();
    let answer = stripe
        .payment_methods()
        .update("id1", ())
        .await
        .expect("payment_methods.update");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/payment_methods/id1",
    );

    let http = answering();
    let answer = stripe
        .payment_methods()
        .attach("id1", ())
        .await
        .expect("payment_methods.attach");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/payment_methods/id1/attach",
    );

    let http = answering();
    let answer = stripe
        .payment_methods()
        .detach("id1", ())
        .await
        .expect("payment_methods.detach");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/payment_methods/id1/detach",
    );
}

#[laravel::test(app = create)]
async fn payment_records(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .payment_records()
        .list(())
        .await
        .expect("payment_records.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/payment_records");

    let http = answering();
    let answer = stripe
        .payment_records()
        .report_payment(())
        .await
        .expect("payment_records.report_payment");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/payment_records/report_payment",
    );

    let http = answering();
    let answer = stripe
        .payment_records()
        .retrieve("id1", ())
        .await
        .expect("payment_records.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/payment_records/id1",
    );

    let http = answering();
    let answer = stripe
        .payment_records()
        .report_payment_attempt("id1", ())
        .await
        .expect("payment_records.report_payment_attempt");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/payment_records/id1/report_payment_attempt",
    );

    let http = answering();
    let answer = stripe
        .payment_records()
        .report_payment_attempt_canceled("id1", ())
        .await
        .expect("payment_records.report_payment_attempt_canceled");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/payment_records/id1/report_payment_attempt_canceled",
    );

    let http = answering();
    let answer = stripe
        .payment_records()
        .report_payment_attempt_failed("id1", ())
        .await
        .expect("payment_records.report_payment_attempt_failed");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/payment_records/id1/report_payment_attempt_failed",
    );

    let http = answering();
    let answer = stripe
        .payment_records()
        .report_payment_attempt_guaranteed("id1", ())
        .await
        .expect("payment_records.report_payment_attempt_guaranteed");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/payment_records/id1/report_payment_attempt_guaranteed",
    );

    let http = answering();
    let answer = stripe
        .payment_records()
        .report_payment_attempt_informational("id1", ())
        .await
        .expect("payment_records.report_payment_attempt_informational");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/payment_records/id1/report_payment_attempt_informational",
    );

    let http = answering();
    let answer = stripe
        .payment_records()
        .report_refund("id1", ())
        .await
        .expect("payment_records.report_refund");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/payment_records/id1/report_refund",
    );
}

#[laravel::test(app = create)]
async fn payouts(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe.payouts().list(()).await.expect("payouts.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/payouts");

    let http = answering();
    let answer = stripe.payouts().create(()).await.expect("payouts.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/payouts");

    let http = answering();
    let answer = stripe
        .payouts()
        .retrieve("id1", ())
        .await
        .expect("payouts.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/payouts/id1");

    let http = answering();
    let answer = stripe
        .payouts()
        .update("id1", ())
        .await
        .expect("payouts.update");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/payouts/id1");

    let http = answering();
    let answer = stripe
        .payouts()
        .cancel("id1", ())
        .await
        .expect("payouts.cancel");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/payouts/id1/cancel",
    );

    let http = answering();
    let answer = stripe
        .payouts()
        .reverse("id1", ())
        .await
        .expect("payouts.reverse");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/payouts/id1/reverse",
    );
}

#[laravel::test(app = create)]
async fn plans(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe.plans().list(()).await.expect("plans.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/plans");

    let http = answering();
    let answer = stripe.plans().create(()).await.expect("plans.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/plans");

    let http = answering();
    let answer = stripe
        .plans()
        .delete("id1", ())
        .await
        .expect("plans.delete");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "DELETE", "https://api.stripe.com/v1/plans/id1");

    let http = answering();
    let answer = stripe
        .plans()
        .retrieve("id1", ())
        .await
        .expect("plans.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/plans/id1");

    let http = answering();
    let answer = stripe
        .plans()
        .update("id1", ())
        .await
        .expect("plans.update");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/plans/id1");
}

#[laravel::test(app = create)]
async fn prices(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe.prices().list(()).await.expect("prices.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/prices");

    let http = answering();
    let answer = stripe.prices().create(()).await.expect("prices.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/prices");

    let http = answering();
    let answer = stripe.prices().search(()).await.expect("prices.search");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/prices/search");

    let http = answering();
    let answer = stripe
        .prices()
        .retrieve("id1", ())
        .await
        .expect("prices.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/prices/id1");

    let http = answering();
    let answer = stripe
        .prices()
        .update("id1", ())
        .await
        .expect("prices.update");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/prices/id1");
}

#[laravel::test(app = create)]
async fn product_catalog_trial_offers(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .product_catalog_trial_offers()
        .list(())
        .await
        .expect("product_catalog_trial_offers.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/product_catalog/trial_offers",
    );

    let http = answering();
    let answer = stripe
        .product_catalog_trial_offers()
        .create(())
        .await
        .expect("product_catalog_trial_offers.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/product_catalog/trial_offers",
    );

    let http = answering();
    let answer = stripe
        .product_catalog_trial_offers()
        .retrieve("id1", ())
        .await
        .expect("product_catalog_trial_offers.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/product_catalog/trial_offers/id1",
    );

    let http = answering();
    let answer = stripe
        .product_catalog_trial_offers()
        .update("id1", ())
        .await
        .expect("product_catalog_trial_offers.update");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/product_catalog/trial_offers/id1",
    );
}

#[laravel::test(app = create)]
async fn products(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe.products().list(()).await.expect("products.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/products");

    let http = answering();
    let answer = stripe.products().create(()).await.expect("products.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/products");

    let http = answering();
    let answer = stripe.products().search(()).await.expect("products.search");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/products/search");

    let http = answering();
    let answer = stripe
        .products()
        .delete("id1", ())
        .await
        .expect("products.delete");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "DELETE", "https://api.stripe.com/v1/products/id1");

    let http = answering();
    let answer = stripe
        .products()
        .retrieve("id1", ())
        .await
        .expect("products.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/products/id1");

    let http = answering();
    let answer = stripe
        .products()
        .update("id1", ())
        .await
        .expect("products.update");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/products/id1");

    let http = answering();
    let answer = stripe
        .products()
        .list_features("id1", ())
        .await
        .expect("products.list_features");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/products/id1/features",
    );

    let http = answering();
    let answer = stripe
        .products()
        .create_feature("id1", ())
        .await
        .expect("products.create_feature");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/products/id1/features",
    );

    let http = answering();
    let answer = stripe
        .products()
        .delete_feature("id1", "id2", ())
        .await
        .expect("products.delete_feature");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "DELETE",
        "https://api.stripe.com/v1/products/id1/features/id2",
    );

    let http = answering();
    let answer = stripe
        .products()
        .retrieve_feature("id1", "id2", ())
        .await
        .expect("products.retrieve_feature");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/products/id1/features/id2",
    );
}

#[laravel::test(app = create)]
async fn promotion_codes(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .promotion_codes()
        .list(())
        .await
        .expect("promotion_codes.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/promotion_codes");

    let http = answering();
    let answer = stripe
        .promotion_codes()
        .create(())
        .await
        .expect("promotion_codes.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/promotion_codes");

    let http = answering();
    let answer = stripe
        .promotion_codes()
        .retrieve("id1", ())
        .await
        .expect("promotion_codes.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/promotion_codes/id1",
    );

    let http = answering();
    let answer = stripe
        .promotion_codes()
        .update("id1", ())
        .await
        .expect("promotion_codes.update");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/promotion_codes/id1",
    );
}

#[laravel::test(app = create)]
async fn quotes(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe.quotes().list(()).await.expect("quotes.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/quotes");

    let http = answering();
    let answer = stripe.quotes().create(()).await.expect("quotes.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/quotes");

    let http = answering();
    let answer = stripe
        .quotes()
        .retrieve("id1", ())
        .await
        .expect("quotes.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/quotes/id1");

    let http = answering();
    let answer = stripe
        .quotes()
        .update("id1", ())
        .await
        .expect("quotes.update");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/quotes/id1");

    let http = answering();
    let answer = stripe
        .quotes()
        .accept("id1", ())
        .await
        .expect("quotes.accept");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/quotes/id1/accept");

    let http = answering();
    let answer = stripe
        .quotes()
        .cancel("id1", ())
        .await
        .expect("quotes.cancel");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/quotes/id1/cancel");

    let http = answering();
    let answer = stripe
        .quotes()
        .list_computed_upfront_line_items("id1", ())
        .await
        .expect("quotes.list_computed_upfront_line_items");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/quotes/id1/computed_upfront_line_items",
    );

    let http = answering();
    let answer = stripe
        .quotes()
        .finalize_quote("id1", ())
        .await
        .expect("quotes.finalize_quote");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/quotes/id1/finalize",
    );

    let http = answering();
    let answer = stripe
        .quotes()
        .list_line_items("id1", ())
        .await
        .expect("quotes.list_line_items");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/quotes/id1/line_items",
    );

    let http = answering();
    let answer = stripe.quotes().pdf("id1", ()).await.expect("quotes.pdf");
    assert!(!answer.is_empty());
    sent(&http, "GET", "https://files.stripe.com/v1/quotes/id1/pdf");
}

#[laravel::test(app = create)]
async fn radar_early_fraud_warnings(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .radar_early_fraud_warnings()
        .list(())
        .await
        .expect("radar_early_fraud_warnings.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/radar/early_fraud_warnings",
    );

    let http = answering();
    let answer = stripe
        .radar_early_fraud_warnings()
        .retrieve("id1", ())
        .await
        .expect("radar_early_fraud_warnings.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/radar/early_fraud_warnings/id1",
    );
}

#[laravel::test(app = create)]
async fn radar_payment_evaluations(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .radar_payment_evaluations()
        .create(())
        .await
        .expect("radar_payment_evaluations.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/radar/payment_evaluations",
    );
}

#[laravel::test(app = create)]
async fn radar_value_list_items(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .radar_value_list_items()
        .list(())
        .await
        .expect("radar_value_list_items.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/radar/value_list_items",
    );

    let http = answering();
    let answer = stripe
        .radar_value_list_items()
        .create(())
        .await
        .expect("radar_value_list_items.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/radar/value_list_items",
    );

    let http = answering();
    let answer = stripe
        .radar_value_list_items()
        .delete("id1", ())
        .await
        .expect("radar_value_list_items.delete");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "DELETE",
        "https://api.stripe.com/v1/radar/value_list_items/id1",
    );

    let http = answering();
    let answer = stripe
        .radar_value_list_items()
        .retrieve("id1", ())
        .await
        .expect("radar_value_list_items.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/radar/value_list_items/id1",
    );
}

#[laravel::test(app = create)]
async fn radar_value_lists(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .radar_value_lists()
        .list(())
        .await
        .expect("radar_value_lists.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/radar/value_lists");

    let http = answering();
    let answer = stripe
        .radar_value_lists()
        .create(())
        .await
        .expect("radar_value_lists.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/radar/value_lists");

    let http = answering();
    let answer = stripe
        .radar_value_lists()
        .delete("id1", ())
        .await
        .expect("radar_value_lists.delete");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "DELETE",
        "https://api.stripe.com/v1/radar/value_lists/id1",
    );

    let http = answering();
    let answer = stripe
        .radar_value_lists()
        .retrieve("id1", ())
        .await
        .expect("radar_value_lists.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/radar/value_lists/id1",
    );

    let http = answering();
    let answer = stripe
        .radar_value_lists()
        .update("id1", ())
        .await
        .expect("radar_value_lists.update");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/radar/value_lists/id1",
    );
}

#[laravel::test(app = create)]
async fn refunds(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe.refunds().list(()).await.expect("refunds.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/refunds");

    let http = answering();
    let answer = stripe.refunds().create(()).await.expect("refunds.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/refunds");

    let http = answering();
    let answer = stripe
        .refunds()
        .retrieve("id1", ())
        .await
        .expect("refunds.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/refunds/id1");

    let http = answering();
    let answer = stripe
        .refunds()
        .update("id1", ())
        .await
        .expect("refunds.update");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/refunds/id1");

    let http = answering();
    let answer = stripe
        .refunds()
        .cancel("id1", ())
        .await
        .expect("refunds.cancel");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/refunds/id1/cancel",
    );
}

#[laravel::test(app = create)]
async fn reporting_report_runs(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .reporting_report_runs()
        .list(())
        .await
        .expect("reporting_report_runs.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/reporting/report_runs",
    );

    let http = answering();
    let answer = stripe
        .reporting_report_runs()
        .create(())
        .await
        .expect("reporting_report_runs.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/reporting/report_runs",
    );

    let http = answering();
    let answer = stripe
        .reporting_report_runs()
        .retrieve("id1", ())
        .await
        .expect("reporting_report_runs.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/reporting/report_runs/id1",
    );
}

#[laravel::test(app = create)]
async fn reporting_report_types(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .reporting_report_types()
        .list(())
        .await
        .expect("reporting_report_types.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/reporting/report_types",
    );

    let http = answering();
    let answer = stripe
        .reporting_report_types()
        .retrieve("id1", ())
        .await
        .expect("reporting_report_types.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/reporting/report_types/id1",
    );
}

#[laravel::test(app = create)]
async fn reviews(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe.reviews().list(()).await.expect("reviews.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/reviews");

    let http = answering();
    let answer = stripe
        .reviews()
        .retrieve("id1", ())
        .await
        .expect("reviews.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/reviews/id1");

    let http = answering();
    let answer = stripe
        .reviews()
        .approve("id1", ())
        .await
        .expect("reviews.approve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/reviews/id1/approve",
    );
}

#[laravel::test(app = create)]
async fn setup_attempts(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .setup_attempts()
        .list(())
        .await
        .expect("setup_attempts.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/setup_attempts");
}

#[laravel::test(app = create)]
async fn setup_intents(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .setup_intents()
        .list(())
        .await
        .expect("setup_intents.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/setup_intents");

    let http = answering();
    let answer = stripe
        .setup_intents()
        .create(())
        .await
        .expect("setup_intents.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/setup_intents");

    let http = answering();
    let answer = stripe
        .setup_intents()
        .retrieve("id1", ())
        .await
        .expect("setup_intents.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/setup_intents/id1");

    let http = answering();
    let answer = stripe
        .setup_intents()
        .update("id1", ())
        .await
        .expect("setup_intents.update");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/setup_intents/id1");

    let http = answering();
    let answer = stripe
        .setup_intents()
        .cancel("id1", ())
        .await
        .expect("setup_intents.cancel");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/setup_intents/id1/cancel",
    );

    let http = answering();
    let answer = stripe
        .setup_intents()
        .confirm("id1", ())
        .await
        .expect("setup_intents.confirm");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/setup_intents/id1/confirm",
    );

    let http = answering();
    let answer = stripe
        .setup_intents()
        .verify_microdeposits("id1", ())
        .await
        .expect("setup_intents.verify_microdeposits");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/setup_intents/id1/verify_microdeposits",
    );
}

#[laravel::test(app = create)]
async fn shipping_rates(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .shipping_rates()
        .list(())
        .await
        .expect("shipping_rates.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/shipping_rates");

    let http = answering();
    let answer = stripe
        .shipping_rates()
        .create(())
        .await
        .expect("shipping_rates.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/shipping_rates");

    let http = answering();
    let answer = stripe
        .shipping_rates()
        .retrieve("id1", ())
        .await
        .expect("shipping_rates.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/shipping_rates/id1");

    let http = answering();
    let answer = stripe
        .shipping_rates()
        .update("id1", ())
        .await
        .expect("shipping_rates.update");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/shipping_rates/id1",
    );
}

#[laravel::test(app = create)]
async fn sigma_scheduled_query_runs(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .sigma_scheduled_query_runs()
        .list(())
        .await
        .expect("sigma_scheduled_query_runs.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/sigma/scheduled_query_runs",
    );

    let http = answering();
    let answer = stripe
        .sigma_scheduled_query_runs()
        .retrieve("id1", ())
        .await
        .expect("sigma_scheduled_query_runs.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/sigma/scheduled_query_runs/id1",
    );
}

#[laravel::test(app = create)]
async fn sources(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe.sources().create(()).await.expect("sources.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/sources");

    let http = answering();
    let answer = stripe
        .sources()
        .retrieve("id1", ())
        .await
        .expect("sources.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/sources/id1");

    let http = answering();
    let answer = stripe
        .sources()
        .update("id1", ())
        .await
        .expect("sources.update");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/sources/id1");

    let http = answering();
    let answer = stripe
        .sources()
        .source_transactions("id1", ())
        .await
        .expect("sources.source_transactions");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/sources/id1/source_transactions",
    );

    let http = answering();
    let answer = stripe
        .sources()
        .verify("id1", ())
        .await
        .expect("sources.verify");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/sources/id1/verify",
    );
}

#[laravel::test(app = create)]
async fn subscription_items(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .subscription_items()
        .list(())
        .await
        .expect("subscription_items.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/subscription_items");

    let http = answering();
    let answer = stripe
        .subscription_items()
        .create(())
        .await
        .expect("subscription_items.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/subscription_items",
    );

    let http = answering();
    let answer = stripe
        .subscription_items()
        .delete("id1", ())
        .await
        .expect("subscription_items.delete");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "DELETE",
        "https://api.stripe.com/v1/subscription_items/id1",
    );

    let http = answering();
    let answer = stripe
        .subscription_items()
        .retrieve("id1", ())
        .await
        .expect("subscription_items.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/subscription_items/id1",
    );

    let http = answering();
    let answer = stripe
        .subscription_items()
        .update("id1", ())
        .await
        .expect("subscription_items.update");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/subscription_items/id1",
    );
}

#[laravel::test(app = create)]
async fn subscription_schedules(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .subscription_schedules()
        .list(())
        .await
        .expect("subscription_schedules.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/subscription_schedules",
    );

    let http = answering();
    let answer = stripe
        .subscription_schedules()
        .create(())
        .await
        .expect("subscription_schedules.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/subscription_schedules",
    );

    let http = answering();
    let answer = stripe
        .subscription_schedules()
        .retrieve("id1", ())
        .await
        .expect("subscription_schedules.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/subscription_schedules/id1",
    );

    let http = answering();
    let answer = stripe
        .subscription_schedules()
        .update("id1", ())
        .await
        .expect("subscription_schedules.update");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/subscription_schedules/id1",
    );

    let http = answering();
    let answer = stripe
        .subscription_schedules()
        .cancel("id1", ())
        .await
        .expect("subscription_schedules.cancel");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/subscription_schedules/id1/cancel",
    );

    let http = answering();
    let answer = stripe
        .subscription_schedules()
        .release("id1", ())
        .await
        .expect("subscription_schedules.release");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/subscription_schedules/id1/release",
    );
}

#[laravel::test(app = create)]
async fn subscriptions(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .subscriptions()
        .list(())
        .await
        .expect("subscriptions.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/subscriptions");

    let http = answering();
    let answer = stripe
        .subscriptions()
        .create(())
        .await
        .expect("subscriptions.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/subscriptions");

    let http = answering();
    let answer = stripe
        .subscriptions()
        .search(())
        .await
        .expect("subscriptions.search");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/subscriptions/search",
    );

    let http = answering();
    let answer = stripe
        .subscriptions()
        .cancel("id1", ())
        .await
        .expect("subscriptions.cancel");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "DELETE",
        "https://api.stripe.com/v1/subscriptions/id1",
    );

    let http = answering();
    let answer = stripe
        .subscriptions()
        .retrieve("id1", ())
        .await
        .expect("subscriptions.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/subscriptions/id1");

    let http = answering();
    let answer = stripe
        .subscriptions()
        .update("id1", ())
        .await
        .expect("subscriptions.update");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/subscriptions/id1");

    let http = answering();
    let answer = stripe
        .subscriptions()
        .delete_discount("id1", ())
        .await
        .expect("subscriptions.delete_discount");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "DELETE",
        "https://api.stripe.com/v1/subscriptions/id1/discount",
    );

    let http = answering();
    let answer = stripe
        .subscriptions()
        .migrate("id1", ())
        .await
        .expect("subscriptions.migrate");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/subscriptions/id1/migrate",
    );

    let http = answering();
    let answer = stripe
        .subscriptions()
        .pause("id1", ())
        .await
        .expect("subscriptions.pause");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/subscriptions/id1/pause",
    );

    let http = answering();
    let answer = stripe
        .subscriptions()
        .resume("id1", ())
        .await
        .expect("subscriptions.resume");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/subscriptions/id1/resume",
    );
}

#[laravel::test(app = create)]
async fn tax_associations(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .tax_associations()
        .find(())
        .await
        .expect("tax_associations.find");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/tax/associations/find",
    );
}

#[laravel::test(app = create)]
async fn tax_calculations(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .tax_calculations()
        .create(())
        .await
        .expect("tax_calculations.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/tax/calculations");

    let http = answering();
    let answer = stripe
        .tax_calculations()
        .retrieve("id1", ())
        .await
        .expect("tax_calculations.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/tax/calculations/id1",
    );

    let http = answering();
    let answer = stripe
        .tax_calculations()
        .list_line_items("id1", ())
        .await
        .expect("tax_calculations.list_line_items");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/tax/calculations/id1/line_items",
    );
}

#[laravel::test(app = create)]
async fn tax_codes(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe.tax_codes().list(()).await.expect("tax_codes.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/tax_codes");

    let http = answering();
    let answer = stripe
        .tax_codes()
        .retrieve("id1", ())
        .await
        .expect("tax_codes.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/tax_codes/id1");
}

#[laravel::test(app = create)]
async fn tax_ids(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe.tax_ids().list(()).await.expect("tax_ids.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/tax_ids");

    let http = answering();
    let answer = stripe.tax_ids().create(()).await.expect("tax_ids.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/tax_ids");

    let http = answering();
    let answer = stripe
        .tax_ids()
        .delete("id1", ())
        .await
        .expect("tax_ids.delete");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "DELETE", "https://api.stripe.com/v1/tax_ids/id1");

    let http = answering();
    let answer = stripe
        .tax_ids()
        .retrieve("id1", ())
        .await
        .expect("tax_ids.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/tax_ids/id1");
}

#[laravel::test(app = create)]
async fn tax_locations(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .tax_locations()
        .list(())
        .await
        .expect("tax_locations.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/tax/locations");

    let http = answering();
    let answer = stripe
        .tax_locations()
        .create(())
        .await
        .expect("tax_locations.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/tax/locations");

    let http = answering();
    let answer = stripe
        .tax_locations()
        .retrieve("id1", ())
        .await
        .expect("tax_locations.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/tax/locations/id1");
}

#[laravel::test(app = create)]
async fn tax_rates(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe.tax_rates().list(()).await.expect("tax_rates.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/tax_rates");

    let http = answering();
    let answer = stripe
        .tax_rates()
        .create(())
        .await
        .expect("tax_rates.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/tax_rates");

    let http = answering();
    let answer = stripe
        .tax_rates()
        .retrieve("id1", ())
        .await
        .expect("tax_rates.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/tax_rates/id1");

    let http = answering();
    let answer = stripe
        .tax_rates()
        .update("id1", ())
        .await
        .expect("tax_rates.update");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/tax_rates/id1");
}

#[laravel::test(app = create)]
async fn tax_registrations(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .tax_registrations()
        .list(())
        .await
        .expect("tax_registrations.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/tax/registrations");

    let http = answering();
    let answer = stripe
        .tax_registrations()
        .create(())
        .await
        .expect("tax_registrations.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/tax/registrations");

    let http = answering();
    let answer = stripe
        .tax_registrations()
        .retrieve("id1", ())
        .await
        .expect("tax_registrations.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/tax/registrations/id1",
    );

    let http = answering();
    let answer = stripe
        .tax_registrations()
        .update("id1", ())
        .await
        .expect("tax_registrations.update");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/tax/registrations/id1",
    );
}

#[laravel::test(app = create)]
async fn tax_settings(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .tax_settings()
        .retrieve(())
        .await
        .expect("tax_settings.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/tax/settings");

    let http = answering();
    let answer = stripe
        .tax_settings()
        .update(())
        .await
        .expect("tax_settings.update");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/tax/settings");
}

#[laravel::test(app = create)]
async fn tax_transactions(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .tax_transactions()
        .create_from_calculation(())
        .await
        .expect("tax_transactions.create_from_calculation");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/tax/transactions/create_from_calculation",
    );

    let http = answering();
    let answer = stripe
        .tax_transactions()
        .create_reversal(())
        .await
        .expect("tax_transactions.create_reversal");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/tax/transactions/create_reversal",
    );

    let http = answering();
    let answer = stripe
        .tax_transactions()
        .retrieve("id1", ())
        .await
        .expect("tax_transactions.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/tax/transactions/id1",
    );

    let http = answering();
    let answer = stripe
        .tax_transactions()
        .list_line_items("id1", ())
        .await
        .expect("tax_transactions.list_line_items");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/tax/transactions/id1/line_items",
    );
}

#[laravel::test(app = create)]
async fn terminal_configurations(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .terminal_configurations()
        .list(())
        .await
        .expect("terminal_configurations.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/terminal/configurations",
    );

    let http = answering();
    let answer = stripe
        .terminal_configurations()
        .create(())
        .await
        .expect("terminal_configurations.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/terminal/configurations",
    );

    let http = answering();
    let answer = stripe
        .terminal_configurations()
        .delete("id1", ())
        .await
        .expect("terminal_configurations.delete");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "DELETE",
        "https://api.stripe.com/v1/terminal/configurations/id1",
    );

    let http = answering();
    let answer = stripe
        .terminal_configurations()
        .retrieve("id1", ())
        .await
        .expect("terminal_configurations.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/terminal/configurations/id1",
    );

    let http = answering();
    let answer = stripe
        .terminal_configurations()
        .update("id1", ())
        .await
        .expect("terminal_configurations.update");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/terminal/configurations/id1",
    );
}

#[laravel::test(app = create)]
async fn terminal_connection_tokens(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .terminal_connection_tokens()
        .create(())
        .await
        .expect("terminal_connection_tokens.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/terminal/connection_tokens",
    );
}

#[laravel::test(app = create)]
async fn terminal_locations(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .terminal_locations()
        .list(())
        .await
        .expect("terminal_locations.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/terminal/locations");

    let http = answering();
    let answer = stripe
        .terminal_locations()
        .create(())
        .await
        .expect("terminal_locations.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/terminal/locations",
    );

    let http = answering();
    let answer = stripe
        .terminal_locations()
        .delete("id1", ())
        .await
        .expect("terminal_locations.delete");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "DELETE",
        "https://api.stripe.com/v1/terminal/locations/id1",
    );

    let http = answering();
    let answer = stripe
        .terminal_locations()
        .retrieve("id1", ())
        .await
        .expect("terminal_locations.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/terminal/locations/id1",
    );

    let http = answering();
    let answer = stripe
        .terminal_locations()
        .update("id1", ())
        .await
        .expect("terminal_locations.update");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/terminal/locations/id1",
    );
}

#[laravel::test(app = create)]
async fn terminal_onboarding_links(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .terminal_onboarding_links()
        .create(())
        .await
        .expect("terminal_onboarding_links.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/terminal/onboarding_links",
    );
}

#[laravel::test(app = create)]
async fn terminal_readers(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .terminal_readers()
        .list(())
        .await
        .expect("terminal_readers.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/terminal/readers");

    let http = answering();
    let answer = stripe
        .terminal_readers()
        .create(())
        .await
        .expect("terminal_readers.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/terminal/readers");

    let http = answering();
    let answer = stripe
        .terminal_readers()
        .delete("id1", ())
        .await
        .expect("terminal_readers.delete");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "DELETE",
        "https://api.stripe.com/v1/terminal/readers/id1",
    );

    let http = answering();
    let answer = stripe
        .terminal_readers()
        .retrieve("id1", ())
        .await
        .expect("terminal_readers.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/terminal/readers/id1",
    );

    let http = answering();
    let answer = stripe
        .terminal_readers()
        .update("id1", ())
        .await
        .expect("terminal_readers.update");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/terminal/readers/id1",
    );

    let http = answering();
    let answer = stripe
        .terminal_readers()
        .cancel_action("id1", ())
        .await
        .expect("terminal_readers.cancel_action");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/terminal/readers/id1/cancel_action",
    );

    let http = answering();
    let answer = stripe
        .terminal_readers()
        .collect_inputs("id1", ())
        .await
        .expect("terminal_readers.collect_inputs");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/terminal/readers/id1/collect_inputs",
    );

    let http = answering();
    let answer = stripe
        .terminal_readers()
        .collect_payment_method("id1", ())
        .await
        .expect("terminal_readers.collect_payment_method");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/terminal/readers/id1/collect_payment_method",
    );

    let http = answering();
    let answer = stripe
        .terminal_readers()
        .confirm_payment_intent("id1", ())
        .await
        .expect("terminal_readers.confirm_payment_intent");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/terminal/readers/id1/confirm_payment_intent",
    );

    let http = answering();
    let answer = stripe
        .terminal_readers()
        .process_payment_intent("id1", ())
        .await
        .expect("terminal_readers.process_payment_intent");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/terminal/readers/id1/process_payment_intent",
    );

    let http = answering();
    let answer = stripe
        .terminal_readers()
        .process_setup_intent("id1", ())
        .await
        .expect("terminal_readers.process_setup_intent");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/terminal/readers/id1/process_setup_intent",
    );

    let http = answering();
    let answer = stripe
        .terminal_readers()
        .refund_payment("id1", ())
        .await
        .expect("terminal_readers.refund_payment");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/terminal/readers/id1/refund_payment",
    );

    let http = answering();
    let answer = stripe
        .terminal_readers()
        .set_reader_display("id1", ())
        .await
        .expect("terminal_readers.set_reader_display");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/terminal/readers/id1/set_reader_display",
    );
}

#[laravel::test(app = create)]
async fn test_helpers_confirmation_tokens(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .test_helpers_confirmation_tokens()
        .create(())
        .await
        .expect("test_helpers_confirmation_tokens.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/confirmation_tokens",
    );
}

#[laravel::test(app = create)]
async fn test_helpers_customers(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .test_helpers_customers()
        .fund_cash_balance("id1", ())
        .await
        .expect("test_helpers_customers.fund_cash_balance");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/customers/id1/fund_cash_balance",
    );
}

#[laravel::test(app = create)]
async fn test_helpers_issuing_authorizations(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .test_helpers_issuing_authorizations()
        .create(())
        .await
        .expect("test_helpers_issuing_authorizations.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/issuing/authorizations",
    );

    let http = answering();
    let answer = stripe
        .test_helpers_issuing_authorizations()
        .capture("id1", ())
        .await
        .expect("test_helpers_issuing_authorizations.capture");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/issuing/authorizations/id1/capture",
    );

    let http = answering();
    let answer = stripe
        .test_helpers_issuing_authorizations()
        .expire("id1", ())
        .await
        .expect("test_helpers_issuing_authorizations.expire");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/issuing/authorizations/id1/expire",
    );

    let http = answering();
    let answer = stripe
        .test_helpers_issuing_authorizations()
        .finalize_amount("id1", ())
        .await
        .expect("test_helpers_issuing_authorizations.finalize_amount");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/issuing/authorizations/id1/finalize_amount",
    );

    let http = answering();
    let answer = stripe
        .test_helpers_issuing_authorizations()
        .respond("id1", ())
        .await
        .expect("test_helpers_issuing_authorizations.respond");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/issuing/authorizations/id1/fraud_challenges/respond",
    );

    let http = answering();
    let answer = stripe
        .test_helpers_issuing_authorizations()
        .increment("id1", ())
        .await
        .expect("test_helpers_issuing_authorizations.increment");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/issuing/authorizations/id1/increment",
    );

    let http = answering();
    let answer = stripe
        .test_helpers_issuing_authorizations()
        .reverse("id1", ())
        .await
        .expect("test_helpers_issuing_authorizations.reverse");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/issuing/authorizations/id1/reverse",
    );
}

#[laravel::test(app = create)]
async fn test_helpers_issuing_cards(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .test_helpers_issuing_cards()
        .deliver_card("id1", ())
        .await
        .expect("test_helpers_issuing_cards.deliver_card");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/issuing/cards/id1/shipping/deliver",
    );

    let http = answering();
    let answer = stripe
        .test_helpers_issuing_cards()
        .fail_card("id1", ())
        .await
        .expect("test_helpers_issuing_cards.fail_card");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/issuing/cards/id1/shipping/fail",
    );

    let http = answering();
    let answer = stripe
        .test_helpers_issuing_cards()
        .return_card("id1", ())
        .await
        .expect("test_helpers_issuing_cards.return_card");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/issuing/cards/id1/shipping/return",
    );

    let http = answering();
    let answer = stripe
        .test_helpers_issuing_cards()
        .ship_card("id1", ())
        .await
        .expect("test_helpers_issuing_cards.ship_card");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/issuing/cards/id1/shipping/ship",
    );

    let http = answering();
    let answer = stripe
        .test_helpers_issuing_cards()
        .submit_card("id1", ())
        .await
        .expect("test_helpers_issuing_cards.submit_card");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/issuing/cards/id1/shipping/submit",
    );
}

#[laravel::test(app = create)]
async fn test_helpers_issuing_personalization_designs(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .test_helpers_issuing_personalization_designs()
        .activate("id1", ())
        .await
        .expect("test_helpers_issuing_personalization_designs.activate");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/issuing/personalization_designs/id1/activate",
    );

    let http = answering();
    let answer = stripe
        .test_helpers_issuing_personalization_designs()
        .deactivate("id1", ())
        .await
        .expect("test_helpers_issuing_personalization_designs.deactivate");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/issuing/personalization_designs/id1/deactivate",
    );

    let http = answering();
    let answer = stripe
        .test_helpers_issuing_personalization_designs()
        .reject("id1", ())
        .await
        .expect("test_helpers_issuing_personalization_designs.reject");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/issuing/personalization_designs/id1/reject",
    );
}

#[laravel::test(app = create)]
async fn test_helpers_issuing_transactions(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .test_helpers_issuing_transactions()
        .create_force_capture(())
        .await
        .expect("test_helpers_issuing_transactions.create_force_capture");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/issuing/transactions/create_force_capture",
    );

    let http = answering();
    let answer = stripe
        .test_helpers_issuing_transactions()
        .create_unlinked_refund(())
        .await
        .expect("test_helpers_issuing_transactions.create_unlinked_refund");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/issuing/transactions/create_unlinked_refund",
    );

    let http = answering();
    let answer = stripe
        .test_helpers_issuing_transactions()
        .refund("id1", ())
        .await
        .expect("test_helpers_issuing_transactions.refund");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/issuing/transactions/id1/refund",
    );
}

#[laravel::test(app = create)]
async fn test_helpers_refunds(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .test_helpers_refunds()
        .expire("id1", ())
        .await
        .expect("test_helpers_refunds.expire");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/refunds/id1/expire",
    );
}

#[laravel::test(app = create)]
async fn test_helpers_terminal_readers(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .test_helpers_terminal_readers()
        .present_payment_method("id1", ())
        .await
        .expect("test_helpers_terminal_readers.present_payment_method");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/terminal/readers/id1/present_payment_method",
    );

    let http = answering();
    let answer = stripe
        .test_helpers_terminal_readers()
        .succeed_input_collection("id1", ())
        .await
        .expect("test_helpers_terminal_readers.succeed_input_collection");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/terminal/readers/id1/succeed_input_collection",
    );

    let http = answering();
    let answer = stripe
        .test_helpers_terminal_readers()
        .timeout_input_collection("id1", ())
        .await
        .expect("test_helpers_terminal_readers.timeout_input_collection");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/terminal/readers/id1/timeout_input_collection",
    );
}

#[laravel::test(app = create)]
async fn test_helpers_test_clocks(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .test_helpers_test_clocks()
        .list(())
        .await
        .expect("test_helpers_test_clocks.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/test_helpers/test_clocks",
    );

    let http = answering();
    let answer = stripe
        .test_helpers_test_clocks()
        .create(())
        .await
        .expect("test_helpers_test_clocks.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/test_clocks",
    );

    let http = answering();
    let answer = stripe
        .test_helpers_test_clocks()
        .delete("id1", ())
        .await
        .expect("test_helpers_test_clocks.delete");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "DELETE",
        "https://api.stripe.com/v1/test_helpers/test_clocks/id1",
    );

    let http = answering();
    let answer = stripe
        .test_helpers_test_clocks()
        .retrieve("id1", ())
        .await
        .expect("test_helpers_test_clocks.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/test_helpers/test_clocks/id1",
    );

    let http = answering();
    let answer = stripe
        .test_helpers_test_clocks()
        .advance("id1", ())
        .await
        .expect("test_helpers_test_clocks.advance");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/test_clocks/id1/advance",
    );
}

#[laravel::test(app = create)]
async fn test_helpers_treasury_inbound_transfers(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .test_helpers_treasury_inbound_transfers()
        .fail("id1", ())
        .await
        .expect("test_helpers_treasury_inbound_transfers.fail");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/treasury/inbound_transfers/id1/fail",
    );

    let http = answering();
    let answer = stripe
        .test_helpers_treasury_inbound_transfers()
        .return_inbound_transfer("id1", ())
        .await
        .expect("test_helpers_treasury_inbound_transfers.return_inbound_transfer");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/treasury/inbound_transfers/id1/return",
    );

    let http = answering();
    let answer = stripe
        .test_helpers_treasury_inbound_transfers()
        .succeed("id1", ())
        .await
        .expect("test_helpers_treasury_inbound_transfers.succeed");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/treasury/inbound_transfers/id1/succeed",
    );
}

#[laravel::test(app = create)]
async fn test_helpers_treasury_outbound_payments(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .test_helpers_treasury_outbound_payments()
        .update("id1", ())
        .await
        .expect("test_helpers_treasury_outbound_payments.update");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/treasury/outbound_payments/id1",
    );

    let http = answering();
    let answer = stripe
        .test_helpers_treasury_outbound_payments()
        .fail("id1", ())
        .await
        .expect("test_helpers_treasury_outbound_payments.fail");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/treasury/outbound_payments/id1/fail",
    );

    let http = answering();
    let answer = stripe
        .test_helpers_treasury_outbound_payments()
        .post("id1", ())
        .await
        .expect("test_helpers_treasury_outbound_payments.post");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/treasury/outbound_payments/id1/post",
    );

    let http = answering();
    let answer = stripe
        .test_helpers_treasury_outbound_payments()
        .return_outbound_payment("id1", ())
        .await
        .expect("test_helpers_treasury_outbound_payments.return_outbound_payment");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/treasury/outbound_payments/id1/return",
    );
}

#[laravel::test(app = create)]
async fn test_helpers_treasury_outbound_transfers(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .test_helpers_treasury_outbound_transfers()
        .update("id1", ())
        .await
        .expect("test_helpers_treasury_outbound_transfers.update");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/treasury/outbound_transfers/id1",
    );

    let http = answering();
    let answer = stripe
        .test_helpers_treasury_outbound_transfers()
        .fail("id1", ())
        .await
        .expect("test_helpers_treasury_outbound_transfers.fail");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/treasury/outbound_transfers/id1/fail",
    );

    let http = answering();
    let answer = stripe
        .test_helpers_treasury_outbound_transfers()
        .post("id1", ())
        .await
        .expect("test_helpers_treasury_outbound_transfers.post");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/treasury/outbound_transfers/id1/post",
    );

    let http = answering();
    let answer = stripe
        .test_helpers_treasury_outbound_transfers()
        .return_outbound_transfer("id1", ())
        .await
        .expect("test_helpers_treasury_outbound_transfers.return_outbound_transfer");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/treasury/outbound_transfers/id1/return",
    );
}

#[laravel::test(app = create)]
async fn test_helpers_treasury_received_credits(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .test_helpers_treasury_received_credits()
        .create(())
        .await
        .expect("test_helpers_treasury_received_credits.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/treasury/received_credits",
    );
}

#[laravel::test(app = create)]
async fn test_helpers_treasury_received_debits(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .test_helpers_treasury_received_debits()
        .create(())
        .await
        .expect("test_helpers_treasury_received_debits.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/test_helpers/treasury/received_debits",
    );
}

#[laravel::test(app = create)]
async fn three_d_secure_authentications(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .three_d_secure_authentications()
        .list(())
        .await
        .expect("three_d_secure_authentications.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/three_d_secure/authentications",
    );

    let http = answering();
    let answer = stripe
        .three_d_secure_authentications()
        .create(())
        .await
        .expect("three_d_secure_authentications.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/three_d_secure/authentications",
    );

    let http = answering();
    let answer = stripe
        .three_d_secure_authentications()
        .retrieve("id1", ())
        .await
        .expect("three_d_secure_authentications.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/three_d_secure/authentications/id1",
    );

    let http = answering();
    let answer = stripe
        .three_d_secure_authentications()
        .cancel("id1", ())
        .await
        .expect("three_d_secure_authentications.cancel");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/three_d_secure/authentications/id1/cancel",
    );

    let http = answering();
    let answer = stripe
        .three_d_secure_authentications()
        .submit("id1", ())
        .await
        .expect("three_d_secure_authentications.submit");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/three_d_secure/authentications/id1/submit",
    );
}

#[laravel::test(app = create)]
async fn tokens(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe.tokens().create(()).await.expect("tokens.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/tokens");

    let http = answering();
    let answer = stripe
        .tokens()
        .retrieve("id1", ())
        .await
        .expect("tokens.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/tokens/id1");
}

#[laravel::test(app = create)]
async fn topups(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe.topups().list(()).await.expect("topups.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/topups");

    let http = answering();
    let answer = stripe.topups().create(()).await.expect("topups.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/topups");

    let http = answering();
    let answer = stripe
        .topups()
        .retrieve("id1", ())
        .await
        .expect("topups.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/topups/id1");

    let http = answering();
    let answer = stripe
        .topups()
        .update("id1", ())
        .await
        .expect("topups.update");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/topups/id1");

    let http = answering();
    let answer = stripe
        .topups()
        .cancel("id1", ())
        .await
        .expect("topups.cancel");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/topups/id1/cancel");
}

#[laravel::test(app = create)]
async fn transfers(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe.transfers().list(()).await.expect("transfers.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/transfers");

    let http = answering();
    let answer = stripe
        .transfers()
        .create(())
        .await
        .expect("transfers.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/transfers");

    let http = answering();
    let answer = stripe
        .transfers()
        .list_reversals("id1", ())
        .await
        .expect("transfers.list_reversals");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/transfers/id1/reversals",
    );

    let http = answering();
    let answer = stripe
        .transfers()
        .create_reversal("id1", ())
        .await
        .expect("transfers.create_reversal");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/transfers/id1/reversals",
    );

    let http = answering();
    let answer = stripe
        .transfers()
        .retrieve("id1", ())
        .await
        .expect("transfers.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "GET", "https://api.stripe.com/v1/transfers/id1");

    let http = answering();
    let answer = stripe
        .transfers()
        .update("id1", ())
        .await
        .expect("transfers.update");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/transfers/id1");

    let http = answering();
    let answer = stripe
        .transfers()
        .retrieve_reversal("id1", "id2", ())
        .await
        .expect("transfers.retrieve_reversal");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/transfers/id1/reversals/id2",
    );

    let http = answering();
    let answer = stripe
        .transfers()
        .update_reversal("id1", "id2", ())
        .await
        .expect("transfers.update_reversal");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/transfers/id1/reversals/id2",
    );
}

#[laravel::test(app = create)]
async fn treasury_credit_reversals(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .treasury_credit_reversals()
        .list(())
        .await
        .expect("treasury_credit_reversals.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/treasury/credit_reversals",
    );

    let http = answering();
    let answer = stripe
        .treasury_credit_reversals()
        .create(())
        .await
        .expect("treasury_credit_reversals.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/treasury/credit_reversals",
    );

    let http = answering();
    let answer = stripe
        .treasury_credit_reversals()
        .retrieve("id1", ())
        .await
        .expect("treasury_credit_reversals.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/treasury/credit_reversals/id1",
    );
}

#[laravel::test(app = create)]
async fn treasury_debit_reversals(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .treasury_debit_reversals()
        .list(())
        .await
        .expect("treasury_debit_reversals.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/treasury/debit_reversals",
    );

    let http = answering();
    let answer = stripe
        .treasury_debit_reversals()
        .create(())
        .await
        .expect("treasury_debit_reversals.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/treasury/debit_reversals",
    );

    let http = answering();
    let answer = stripe
        .treasury_debit_reversals()
        .retrieve("id1", ())
        .await
        .expect("treasury_debit_reversals.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/treasury/debit_reversals/id1",
    );
}

#[laravel::test(app = create)]
async fn treasury_financial_accounts(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .treasury_financial_accounts()
        .list(())
        .await
        .expect("treasury_financial_accounts.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/treasury/financial_accounts",
    );

    let http = answering();
    let answer = stripe
        .treasury_financial_accounts()
        .create(())
        .await
        .expect("treasury_financial_accounts.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/treasury/financial_accounts",
    );

    let http = answering();
    let answer = stripe
        .treasury_financial_accounts()
        .retrieve("id1", ())
        .await
        .expect("treasury_financial_accounts.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/treasury/financial_accounts/id1",
    );

    let http = answering();
    let answer = stripe
        .treasury_financial_accounts()
        .update("id1", ())
        .await
        .expect("treasury_financial_accounts.update");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/treasury/financial_accounts/id1",
    );

    let http = answering();
    let answer = stripe
        .treasury_financial_accounts()
        .close("id1", ())
        .await
        .expect("treasury_financial_accounts.close");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/treasury/financial_accounts/id1/close",
    );

    let http = answering();
    let answer = stripe
        .treasury_financial_accounts()
        .retrieve_features("id1", ())
        .await
        .expect("treasury_financial_accounts.retrieve_features");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/treasury/financial_accounts/id1/features",
    );

    let http = answering();
    let answer = stripe
        .treasury_financial_accounts()
        .update_features("id1", ())
        .await
        .expect("treasury_financial_accounts.update_features");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/treasury/financial_accounts/id1/features",
    );
}

#[laravel::test(app = create)]
async fn treasury_inbound_transfers(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .treasury_inbound_transfers()
        .list(())
        .await
        .expect("treasury_inbound_transfers.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/treasury/inbound_transfers",
    );

    let http = answering();
    let answer = stripe
        .treasury_inbound_transfers()
        .create(())
        .await
        .expect("treasury_inbound_transfers.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/treasury/inbound_transfers",
    );

    let http = answering();
    let answer = stripe
        .treasury_inbound_transfers()
        .retrieve("id1", ())
        .await
        .expect("treasury_inbound_transfers.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/treasury/inbound_transfers/id1",
    );

    let http = answering();
    let answer = stripe
        .treasury_inbound_transfers()
        .cancel("id1", ())
        .await
        .expect("treasury_inbound_transfers.cancel");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/treasury/inbound_transfers/id1/cancel",
    );
}

#[laravel::test(app = create)]
async fn treasury_outbound_payments(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .treasury_outbound_payments()
        .list(())
        .await
        .expect("treasury_outbound_payments.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/treasury/outbound_payments",
    );

    let http = answering();
    let answer = stripe
        .treasury_outbound_payments()
        .create(())
        .await
        .expect("treasury_outbound_payments.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/treasury/outbound_payments",
    );

    let http = answering();
    let answer = stripe
        .treasury_outbound_payments()
        .retrieve("id1", ())
        .await
        .expect("treasury_outbound_payments.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/treasury/outbound_payments/id1",
    );

    let http = answering();
    let answer = stripe
        .treasury_outbound_payments()
        .cancel("id1", ())
        .await
        .expect("treasury_outbound_payments.cancel");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/treasury/outbound_payments/id1/cancel",
    );
}

#[laravel::test(app = create)]
async fn treasury_outbound_transfers(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .treasury_outbound_transfers()
        .list(())
        .await
        .expect("treasury_outbound_transfers.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/treasury/outbound_transfers",
    );

    let http = answering();
    let answer = stripe
        .treasury_outbound_transfers()
        .create(())
        .await
        .expect("treasury_outbound_transfers.create");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/treasury/outbound_transfers",
    );

    let http = answering();
    let answer = stripe
        .treasury_outbound_transfers()
        .retrieve("id1", ())
        .await
        .expect("treasury_outbound_transfers.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/treasury/outbound_transfers/id1",
    );

    let http = answering();
    let answer = stripe
        .treasury_outbound_transfers()
        .cancel("id1", ())
        .await
        .expect("treasury_outbound_transfers.cancel");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/treasury/outbound_transfers/id1/cancel",
    );
}

#[laravel::test(app = create)]
async fn treasury_received_credits(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .treasury_received_credits()
        .list(())
        .await
        .expect("treasury_received_credits.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/treasury/received_credits",
    );

    let http = answering();
    let answer = stripe
        .treasury_received_credits()
        .retrieve("id1", ())
        .await
        .expect("treasury_received_credits.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/treasury/received_credits/id1",
    );
}

#[laravel::test(app = create)]
async fn treasury_received_debits(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .treasury_received_debits()
        .list(())
        .await
        .expect("treasury_received_debits.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/treasury/received_debits",
    );

    let http = answering();
    let answer = stripe
        .treasury_received_debits()
        .retrieve("id1", ())
        .await
        .expect("treasury_received_debits.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/treasury/received_debits/id1",
    );
}

#[laravel::test(app = create)]
async fn treasury_transaction_entries(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .treasury_transaction_entries()
        .list(())
        .await
        .expect("treasury_transaction_entries.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/treasury/transaction_entries",
    );

    let http = answering();
    let answer = stripe
        .treasury_transaction_entries()
        .retrieve("id1", ())
        .await
        .expect("treasury_transaction_entries.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/treasury/transaction_entries/id1",
    );
}

#[laravel::test(app = create)]
async fn treasury_transactions(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .treasury_transactions()
        .list(())
        .await
        .expect("treasury_transactions.list");
    assert_eq!(answer.data.len(), 1);
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/treasury/transactions",
    );

    let http = answering();
    let answer = stripe
        .treasury_transactions()
        .retrieve("id1", ())
        .await
        .expect("treasury_transactions.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/treasury/transactions/id1",
    );
}

#[laravel::test(app = create)]
async fn webhook_endpoints(_app: Application) {
    let stripe = stripe().await;

    let http = answering();
    let answer = stripe
        .webhook_endpoints()
        .list(())
        .await
        .expect("webhook_endpoints.list");
    assert_eq!(answer.data.len(), 1);
    sent(&http, "GET", "https://api.stripe.com/v1/webhook_endpoints");

    let http = answering();
    let answer = stripe
        .webhook_endpoints()
        .create(())
        .await
        .expect("webhook_endpoints.create");
    assert_eq!(answer.id(), "obj_1");
    sent(&http, "POST", "https://api.stripe.com/v1/webhook_endpoints");

    let http = answering();
    let answer = stripe
        .webhook_endpoints()
        .delete("id1", ())
        .await
        .expect("webhook_endpoints.delete");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "DELETE",
        "https://api.stripe.com/v1/webhook_endpoints/id1",
    );

    let http = answering();
    let answer = stripe
        .webhook_endpoints()
        .retrieve("id1", ())
        .await
        .expect("webhook_endpoints.retrieve");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "GET",
        "https://api.stripe.com/v1/webhook_endpoints/id1",
    );

    let http = answering();
    let answer = stripe
        .webhook_endpoints()
        .update("id1", ())
        .await
        .expect("webhook_endpoints.update");
    assert_eq!(answer.id(), "obj_1");
    sent(
        &http,
        "POST",
        "https://api.stripe.com/v1/webhook_endpoints/id1",
    );
}
