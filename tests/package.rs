use laravel::http::client;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};
use stripe::{Error, Params, Stripe, StripeServiceProvider, Upload};

const AGENT: &str = "agent-agent-agent-agent-agent-agent";

fn configured(envs: &[(&'static str, &'static str)]) -> Application {
    let mut all = vec![(
        "APP_KEY",
        "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
    )];
    all.extend_from_slice(envs);

    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs(all)
        .with_providers(|providers| {
            providers.add(StripeServiceProvider);
            providers.add(mcp::McpServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.api(|route| {
                route.post("/stripe/webhook", webhook);
            });
        })
        .create()
}

fn create() -> Application {
    configured(&[
        ("STRIPE_SECRET", "sk_test_secret"),
        ("STRIPE_WEBHOOK_SECRET", "whsec_test"),
    ])
}

fn without_a_key() -> Application {
    configured(&[])
}

fn with_a_publishable_key() -> Application {
    configured(&[("STRIPE_SECRET", "pk_test_browser")])
}

fn impatient() -> Application {
    configured(&[
        ("STRIPE_SECRET", "sk_test_secret"),
        ("STRIPE_MAX_RETRIES", "0"),
    ])
}

fn for_a_platform() -> Application {
    configured(&[
        ("STRIPE_SECRET", "sk_test_secret"),
        ("STRIPE_ACCOUNT", "acct_shop"),
        ("STRIPE_API_VERSION", "2020-08-27"),
    ])
}

fn for_agents() -> Application {
    configured(&[
        ("STRIPE_SECRET", "sk_test_secret"),
        ("STRIPE_MCP", "true"),
        ("MCP_TOKEN", AGENT),
        ("MCP_ALLOW_WRITES", "true"),
    ])
}

fn for_agents_live() -> Application {
    configured(&[
        ("STRIPE_SECRET", "sk_live_secret"),
        ("STRIPE_MCP", "true"),
        ("MCP_TOKEN", AGENT),
        ("MCP_ALLOW_WRITES", "true"),
    ])
}

fn for_agents_reading() -> Application {
    configured(&[
        ("STRIPE_SECRET", "sk_test_secret"),
        ("STRIPE_MCP", "true"),
        ("MCP_TOKEN", AGENT),
    ])
}

async fn webhook(request: Request) -> laravel::Result<String> {
    let Ok(event) = stripe::webhook::event(&request) else {
        laravel::abort!(400);
    };

    Ok(format!("{} {}", event.kind(), event.object().id()))
}

fn failing(status: u16, error: Value) -> client::FakeResponse {
    client::response()
        .status(status)
        .header("content-type", "application/json")
        .header("request-id", "req_123")
        .body(json!({ "error": error }).to_string())
}

#[laravel::test(app = create)]
async fn a_request_carries_the_key_the_version_and_its_parameters(_app: Application) {
    let http = client::fake().with(
        "*",
        json!({ "id": "pi_1", "object": "payment_intent", "status": "requires_payment_method" }),
    );

    let intent = stripe::client()
        .await
        .expect("a client")
        .payment_intents()
        .create(json!({ "amount": 2000, "currency": "chf", "metadata": { "order": "7" }, "payment_method_types": ["card", "twint"] }))
        .await
        .expect("an intent");

    assert_eq!(intent.id(), "pi_1");
    assert_eq!(intent.kind(), "payment_intent");
    assert_eq!(intent.str("status"), Some("requires_payment_method"));
    http.assert_sent(|request| {
        request.method().as_str() == "POST"
            && request.url() == "https://api.stripe.com/v1/payment_intents"
            && request.has_header("authorization", "Bearer sk_test_secret")
            && request.has_header("stripe-version", stripe::API_VERSION)
            && request
                .header("idempotency-key")
                .is_some_and(|key| key.len() == 36)
            && request.header("stripe-account").is_none()
            && request.data()["amount"] == "2000"
            && request.data()["metadata[order]"] == "7"
            && request.data()["payment_method_types[1]"] == "twint"
    });
}

#[laravel::test(app = create)]
async fn reading_sends_parameters_in_the_address_and_no_idempotency_key(_app: Application) {
    let http = client::fake().with(
        "*",
        json!({ "id": "cus_1", "object": "customer", "email": "anna@example.com" }),
    );

    let customer = stripe::client()
        .await
        .expect("a client")
        .customers()
        .retrieve("cus_1", Params::new().expand("default_source"))
        .await
        .expect("a customer");

    assert_eq!(customer.str("email"), Some("anna@example.com"));
    http.assert_sent(|request| {
        request.method().as_str() == "GET"
            && request
                .url()
                .starts_with("https://api.stripe.com/v1/customers/cus_1?")
            && request.url().contains("default_source")
            && request.header("idempotency-key").is_none()
    });
}

#[laravel::test(app = create)]
async fn an_id_that_would_make_another_request_is_never_sent(_app: Application) {
    let http = client::fake().with("*", json!({ "object": "list", "data": [] }));
    let stripe = stripe::client().await.expect("a client");

    for id in ["..", ".", ""] {
        let error = stripe
            .customers()
            .list_balance_transactions(id, ())
            .await
            .expect_err("no request");

        assert!(matches!(error, Error::Invalid(_)), "{id:?}: {error}");
    }
    http.assert_nothing_sent();
}

#[laravel::test(app = for_a_platform)]
async fn a_platform_acts_for_its_accounts_with_its_own_version_and_keys(_app: Application) {
    let http = client::fake().with("*", json!({ "id": "re_1" }));
    let stripe = stripe::client().await.expect("a client");

    stripe
        .refunds()
        .create(json!({ "charge": "ch_1" }))
        .await
        .expect("a refund");
    http.assert_sent(|request| {
        request.has_header("stripe-account", "acct_shop")
            && request.has_header("stripe-version", "2020-08-27")
    });

    stripe
        .for_account("acct_other")
        .idempotent("order-7-refund")
        .refunds()
        .create(json!({ "charge": "ch_1" }))
        .await
        .expect("a refund");
    http.assert_sent(|request| {
        request.has_header("stripe-account", "acct_other")
            && request.has_header("idempotency-key", "order-7-refund")
    });
}

#[laravel::test(app = create)]
async fn a_declined_card_is_told_from_everything_else(_app: Application) {
    let http = client::fake().with(
        "*",
        failing(402, json!({ "type": "card_error", "code": "card_declined", "decline_code": "insufficient_funds", "message": "Your card has insufficient funds.", "param": "payment_method" })),
    );

    let error = stripe::client()
        .await
        .expect("a client")
        .payment_intents()
        .confirm("pi_1", ())
        .await
        .expect_err("declined");

    assert!(error.is_card_error());
    assert!(!error.is_invalid_request());
    assert_eq!(error.code(), Some("card_declined"));
    let api = error.api().expect("an answer");
    assert_eq!(api.status, 402);
    assert_eq!(api.decline_code.as_deref(), Some("insufficient_funds"));
    assert_eq!(api.message, "Your card has insufficient funds.");
    assert_eq!(api.request_id.as_deref(), Some("req_123"));
    assert_eq!(api.request, "POST /v1/payment_intents/pi_1/confirm");
    assert!(!error.to_string().contains("sk_test_secret"));
    // The card was declined for good: asking again would only decline it again.
    http.assert_sent_count(1);
}

#[laravel::test(app = create)]
async fn a_request_that_may_work_the_next_time_is_sent_again_with_the_same_key(_app: Application) {
    let http = client::fake().with(
        "*",
        client::sequence()
            .push(failing(
                500,
                json!({ "type": "api_error", "message": "Something went wrong." }),
            ))
            .push(json!({ "id": "ch_1" })),
    );

    let charge = stripe::client()
        .await
        .expect("a client")
        .idempotent("order-7")
        .charges()
        .capture("ch_1", ())
        .await
        .expect("a charge");

    assert_eq!(charge.id(), "ch_1");
    http.assert_sent_count(2);
    http.assert_sent(|request| request.has_header("idempotency-key", "order-7"));
}

#[laravel::test(app = create)]
async fn stripe_has_the_last_word_on_retrying(_app: Application) {
    let http = client::fake().with(
        "*",
        failing(500, json!({ "type": "api_error", "message": "No." }))
            .header("stripe-should-retry", "false"),
    );

    let error = stripe::client()
        .await
        .expect("a client")
        .balance()
        .retrieve(())
        .await
        .expect_err("an error");

    assert_eq!(error.status(), Some(500));
    http.assert_sent_count(1);
}

#[laravel::test(app = create)]
async fn a_wrong_request_is_not_sent_again(_app: Application) {
    let http = client::fake().with(
        "*",
        failing(400, json!({ "type": "invalid_request_error", "code": "parameter_missing", "param": "amount", "message": "Missing required param: amount." })),
    );

    let error = stripe::client()
        .await
        .expect("a client")
        .payment_intents()
        .create(json!({ "currency": "chf" }))
        .await
        .expect_err("invalid");

    assert!(error.is_invalid_request());
    assert_eq!(
        error.api().and_then(|api| api.param.as_deref()),
        Some("amount")
    );
    http.assert_sent_count(1);
}

#[laravel::test(app = impatient)]
async fn retrying_can_be_turned_off(_app: Application) {
    let http = client::fake().with(
        "*",
        failing(503, json!({ "type": "api_error", "message": "Busy." })),
    );

    let error = stripe::client()
        .await
        .expect("a client")
        .balance()
        .retrieve(())
        .await
        .expect_err("an error");

    assert_eq!(error.status(), Some(503));
    http.assert_sent_count(1);
}

#[laravel::test(app = create)]
async fn a_list_is_read_page_by_page(_app: Application) {
    let http = client::fake().with(
        "*",
        client::sequence()
            .push(json!({ "object": "list", "has_more": true, "data": [{ "id": "cus_1" }, { "id": "cus_2" }] }))
            .push(json!({ "object": "list", "has_more": false, "data": [{ "id": "cus_3" }] })),
    );
    let stripe = stripe::client().await.expect("a client");

    let first = stripe
        .customers()
        .list(json!({ "limit": 2, "email": "anna@example.com" }))
        .await
        .expect("a page");
    assert_eq!(first.data.len(), 2);
    assert!(first.has_more);

    let every = first.all(&stripe).await.expect("every customer");
    assert_eq!(
        every
            .iter()
            .map(|customer| customer.id())
            .collect::<Vec<_>>(),
        ["cus_1", "cus_2", "cus_3"]
    );
    http.assert_sent_count(2);
    http.assert_sent(|request| {
        request.url().contains("starting_after=cus_2")
            && request.url().contains("limit=2")
            && request.url().contains("email=")
    });
}

#[laravel::test(app = create)]
async fn a_search_is_paged_by_its_marker(_app: Application) {
    let http = client::fake().with(
        "*",
        client::sequence()
            .push(json!({ "object": "search_result", "has_more": true, "next_page": "marker", "total_count": 2, "data": [{ "id": "in_1" }] }))
            .push(json!({ "object": "search_result", "has_more": false, "next_page": null, "data": [{ "id": "in_2" }] })),
    );
    let stripe = stripe::client().await.expect("a client");

    let found = stripe
        .invoices()
        .search(json!({ "query": "status:'open'" }))
        .await
        .expect("a page");
    assert_eq!(found.total_count, Some(2));
    let next = found
        .next(&stripe)
        .await
        .expect("a request")
        .expect("a next page");

    assert_eq!(next.data[0].id(), "in_2");
    assert!(next.next(&stripe).await.expect("no request").is_none());
    http.assert_sent(|request| request.url().contains("page=marker"));
}

#[laravel::test(app = create)]
async fn a_file_is_uploaded_to_the_file_host(_app: Application) {
    let http = client::fake().with("*", json!({ "id": "file_1", "object": "file" }));

    let file = stripe::client()
        .await
        .expect("a client")
        .files()
        .create(
            &Upload::new("receipt.pdf", b"%PDF".to_vec()),
            json!({ "purpose": "dispute_evidence" }),
        )
        .await
        .expect("a file");

    assert_eq!(file.id(), "file_1");
    http.assert_sent(|request| {
        request.url() == "https://files.stripe.com/v1/files"
            && request.has_file("file", "receipt.pdf")
            && request.data()["purpose"] == "dispute_evidence"
    });
}

#[laravel::test(app = create)]
async fn an_id_stays_in_its_place(_app: Application) {
    let http = client::fake().with("*", json!({ "id": "cus_1" }));

    stripe::client()
        .await
        .expect("a client")
        .customers()
        .retrieve("../charges", ())
        .await
        .expect("an answer");

    http.assert_sent(|request| request.url() == "https://api.stripe.com/v1/customers/..%2Fcharges");
}

#[laravel::test(app = without_a_key)]
async fn without_a_key_there_is_no_client(_app: Application) {
    let http = client::fake();

    let error = stripe::client().await.expect_err("no client");

    assert!(matches!(error, Error::Setup(_)));
    assert!(error.to_string().contains("STRIPE_SECRET"));
    http.assert_nothing_sent();
}

#[laravel::test(app = with_a_publishable_key)]
async fn a_publishable_key_is_refused(app: Application) {
    assert!(stripe::client().await.is_err());
    assert!(
        Stripe::with_secret("pk_live_browser")
            .expect_err("refused")
            .to_string()
            .contains("publishable")
    );

    app.command("stripe:check")
        .await
        .assert_failed()
        .assert_error_output_contains("publishable");
}

#[laravel::test(app = create)]
async fn the_key_is_never_printed(_app: Application) {
    let stripe = stripe::client().await.expect("a client");
    let printed = format!(
        "{stripe:?} {:?}",
        laravel::config::config().section::<stripe::StripeConfig>()
    );

    assert!(!printed.contains("sk_test_secret"), "{printed}");
    assert!(!printed.contains("whsec_test"), "{printed}");
    assert!(!stripe.is_live());
    assert!(
        Stripe::with_secret("rk_live_restricted")
            .expect("a client")
            .is_live()
    );
}

#[laravel::test(app = create)]
async fn a_webhook_from_stripe_is_read(app: Application) {
    let payload = br#"{"id":"evt_1","type":"invoice.paid","data":{"object":{"id":"in_1"}}}"#;

    app.post("/api/stripe/webhook")
        .header(
            "stripe-signature",
            stripe::webhook::sign(payload, "whsec_test"),
        )
        .header("content-type", "application/json")
        .body(payload.to_vec())
        .await
        .assert_ok()
        .assert_see("invoice.paid in_1");
}

#[laravel::test(app = create)]
async fn a_webhook_from_anyone_else_is_refused(app: Application) {
    let payload = br#"{"id":"evt_1","type":"invoice.paid","data":{"object":{"id":"in_1"}}}"#;
    let post = |signature: Option<String>, body: &[u8]| {
        let request = app
            .post("/api/stripe/webhook")
            .header("content-type", "application/json")
            .body(body.to_vec());
        match signature {
            Some(signature) => request.header("stripe-signature", signature),
            None => request,
        }
    };

    post(None, payload).await.assert_status(400);
    post(Some(stripe::webhook::sign(payload, "whsec_other")), payload)
        .await
        .assert_status(400);
    post(
        Some(stripe::webhook::sign(payload, "whsec_test")),
        br#"{"id":"evt_1","type":"invoice.paid","data":{"object":{"id":"in_2"}}}"#,
    )
    .await
    .assert_status(400);
    post(Some("t=1,v1=00".to_owned()), payload)
        .await
        .assert_status(400);
}

#[laravel::test(app = without_a_key)]
async fn without_the_signing_secret_every_webhook_is_refused(app: Application) {
    let payload = br#"{"id":"evt_1","type":"invoice.paid"}"#;

    app.post("/api/stripe/webhook")
        .header("stripe-signature", stripe::webhook::sign(payload, ""))
        .header("content-type", "application/json")
        .body(payload.to_vec())
        .await
        .assert_status(400);
}

#[laravel::test(app = create)]
async fn the_connection_is_checked_on_the_command_line(app: Application) {
    let _http = client::fake().with(
        "*",
        json!({ "id": "acct_1", "settings": { "dashboard": { "display_name": "Bergbahn AG" } } }),
    );

    app.command("stripe:check")
        .await
        .assert_successful()
        .assert_error_output_contains("Bergbahn AG in test mode");
}

async fn tool(app: &Application, name: &str, arguments: Value) -> Value {
    let answer: Value = app
        .post("/api/mcp")
        .header("authorization", format!("Bearer {AGENT}"))
        .json(json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": name, "arguments": arguments } }))
        .await
        .assert_ok()
        .json();

    answer["result"].clone()
}

#[laravel::test(app = for_agents)]
async fn an_agent_finds_operations_reads_and_changes_a_test_account(app: Application) {
    let http = client::fake().with(
        "*",
        json!({ "object": "list", "has_more": false, "data": [{ "id": "cus_1" }] }),
    );

    let found = tool(
        &app,
        "stripe_operations",
        json!({ "search": "customers list" }),
    )
    .await;
    assert!(
        found["structuredContent"]["operations"]
            .as_array()
            .is_some_and(|operations| !operations.is_empty())
    );

    let read = tool(
        &app,
        "stripe_get",
        json!({ "path": "/v1/customers", "params": { "email": "anna@example.com" } }),
    )
    .await;
    assert_eq!(read["isError"], false);
    assert_eq!(read["structuredContent"]["data"][0]["id"], "cus_1");
    http.assert_sent(|request| {
        request.url().contains("limit=20") && request.url().contains("email=")
    });

    let outside = tool(
        &app,
        "stripe_get",
        json!({ "path": "/v1/customers/../../v2/anything" }),
    )
    .await;
    assert_eq!(outside["isError"], true);

    let changed = tool(
        &app,
        "stripe_write",
        json!({ "method": "POST", "path": "/v1/refunds", "params": { "charge": "ch_1" }, "idempotency_key": "refund-ch_1" }),
    )
    .await;
    assert_eq!(changed["isError"], false);
    http.assert_sent(|request| {
        request.method().as_str() == "POST" && request.has_header("idempotency-key", "refund-ch_1")
    });
    assert!(mcp::skills().iter().any(|(name, _)| name == "stripe"));
}

#[laravel::test(app = for_agents_live)]
async fn an_agent_can_not_change_a_live_account_unless_the_owner_says_so(app: Application) {
    let http = client::fake().with("*", json!({ "id": "re_1" }));

    let refused = tool(
        &app,
        "stripe_write",
        json!({ "method": "POST", "path": "/v1/refunds", "params": { "charge": "ch_1" } }),
    )
    .await;

    assert_eq!(refused["isError"], true);
    assert!(
        refused["content"][0]["text"]
            .as_str()
            .is_some_and(|text| text.contains("STRIPE_MCP_LIVE_WRITES"))
    );
    http.assert_nothing_sent();
}

#[laravel::test(app = for_agents_reading)]
async fn without_writes_allowed_an_agent_has_no_tool_to_change_anything(app: Application) {
    app.command("mcp:tools")
        .await
        .assert_successful()
        .assert_output_contains("stripe_get");

    let listed: Value = app
        .post("/api/mcp")
        .header("authorization", format!("Bearer {AGENT}"))
        .json(json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" }))
        .await
        .assert_ok()
        .json();
    let names: Vec<&str> = listed["result"]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .filter_map(|tool| tool["name"].as_str())
        .collect();

    assert!(names.contains(&"stripe_get"));
    assert!(!names.contains(&"stripe_write"));
}
