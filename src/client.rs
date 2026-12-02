use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use laravel::http::Method;
use laravel::http::client::{self, Attachment, Response};
use serde_json::Value;

use crate::config::StripeConfig;
use crate::error::{ApiError, Error, Result};
use crate::object::{List, Object};
use crate::params::Params;

/// The API version this package was written for, and asks for unless `STRIPE_API_VERSION` says
/// otherwise.
pub const API_VERSION: &str = crate::api::API_VERSION;

/// A file to upload.
#[derive(Debug, Clone)]
pub struct Upload {
    /// The file's name, with its extension.
    pub name: String,
    /// The file's contents.
    pub contents: Vec<u8>,
}

impl Upload {
    /// A file with a name and its contents.
    pub fn new(name: impl Into<String>, contents: impl Into<Vec<u8>>) -> Self {
        Self {
            name: name.into(),
            contents: contents.into(),
        }
    }
}

/// A connection to Stripe.
///
/// Every part of the API is a method away: [`Stripe::customers`], [`Stripe::payment_intents`],
/// [`Stripe::subscriptions`], and so on. Cloning is cheap.
#[derive(Clone)]
pub struct Stripe {
    inner: Arc<Inner>,
    account: Option<String>,
    idempotency_key: Option<String>,
}

struct Inner {
    secret: String,
    url: String,
    files_url: String,
    version: String,
    timeout: Duration,
    max_retries: u32,
}

/// Which of Stripe's hosts a request goes to.
#[derive(Clone, Copy)]
enum Host {
    Api,
    Files,
}

impl std::fmt::Debug for Stripe {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Never the key: a debug print ends up in a log.
        formatter
            .debug_struct("Stripe")
            .field("live", &self.is_live())
            .field("version", &self.inner.version)
            .field("account", &self.account)
            .finish_non_exhaustive()
    }
}

impl Stripe {
    /// A connection with a secret or restricted key. The rest comes from the configuration.
    ///
    /// # Errors
    ///
    /// Fails when the key is empty or a publishable key.
    pub fn with_secret(secret: impl Into<String>) -> Result<Self> {
        let config = laravel::config::config();

        Self::configured(secret, config.section::<StripeConfig>())
    }

    pub(crate) fn configured(secret: impl Into<String>, config: &StripeConfig) -> Result<Self> {
        let secret = secret.into().trim().to_owned();
        if secret.is_empty() {
            return Err(Error::Setup(
                "Stripe needs a secret key. Set STRIPE_SECRET.".to_owned(),
            ));
        }
        if secret.starts_with("pk_") {
            return Err(Error::Setup(
                "STRIPE_SECRET holds a publishable key (pk_…), which is for the browser. Use the secret key (sk_…) \
                 or a restricted key (rk_…)."
                    .to_owned(),
            ));
        }
        let filled = |text: &Option<String>| text.clone().filter(|text| !text.trim().is_empty());

        Ok(Self {
            inner: Arc::new(Inner {
                secret,
                url: config.url.trim_end_matches('/').to_owned(),
                files_url: config.files_url.trim_end_matches('/').to_owned(),
                version: filled(&config.api_version).unwrap_or_else(|| API_VERSION.to_owned()),
                timeout: Duration::from_secs(config.timeout_seconds.max(1)),
                max_retries: config.max_retries,
            }),
            account: filled(&config.account),
            idempotency_key: None,
        })
    }

    /// The same connection, acting for a connected account (`acct_…`).
    #[must_use]
    pub fn for_account(&self, account: impl Into<String>) -> Self {
        Self {
            account: Some(account.into()),
            ..self.clone()
        }
    }

    /// The same connection, whose next request carries your idempotency key, such as an order's
    /// ID: however often the request is sent, Stripe does it once. Without one, each request
    /// gets a key of its own, which makes its retries safe but not a second call of yours.
    #[must_use]
    pub fn idempotent(&self, key: impl Into<String>) -> Self {
        Self {
            idempotency_key: Some(key.into()),
            ..self.clone()
        }
    }

    /// Whether the key is a live key, which moves real money.
    pub fn is_live(&self) -> bool {
        !(self.inner.secret.starts_with("sk_test_") || self.inner.secret.starts_with("rk_test_"))
    }

    /// The API version requests are made with.
    pub fn api_version(&self) -> &str {
        &self.inner.version
    }

    /// Sends a `GET` request to a path such as `/v1/customers/cus_1`. For what the methods
    /// don't cover yet.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn get(&self, path: &str, params: impl Into<Params>) -> Result<Object> {
        self.object(Method::GET, path, params.into()).await
    }

    /// Sends a `POST` request.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn post(&self, path: &str, params: impl Into<Params>) -> Result<Object> {
        self.object(Method::POST, path, params.into()).await
    }

    /// Sends a `DELETE` request.
    ///
    /// # Errors
    ///
    /// Fails when Stripe answers with an error or can't be reached.
    pub async fn delete(&self, path: &str, params: impl Into<Params>) -> Result<Object> {
        self.object(Method::DELETE, path, params.into()).await
    }

    pub(crate) async fn object(
        &self,
        method: Method,
        path: &str,
        params: Params,
    ) -> Result<Object> {
        let answer = self.send(&method, Host::Api, path, &params, None).await?;

        read(&answer, &method, path).map(Object::from)
    }

    pub(crate) async fn list(&self, path: &str, params: impl Into<Params>) -> Result<List> {
        let params = params.into();
        let answer = self
            .send(&Method::GET, Host::Api, path, &params, None)
            .await?;

        Ok(List::read(read(&answer, &Method::GET, path)?, path, params))
    }

    /// Downloads from Stripe's file host.
    pub(crate) async fn download(&self, path: &str, params: Params) -> Result<Vec<u8>> {
        Ok(self
            .send(&Method::GET, Host::Files, path, &params, None)
            .await?
            .bytes()
            .to_vec())
    }

    /// Uploads to Stripe's file host.
    pub(crate) async fn upload(&self, path: &str, file: &Upload, params: Params) -> Result<Object> {
        let answer = self
            .send(&Method::POST, Host::Files, path, &params, Some(file))
            .await?;

        read(&answer, &Method::POST, path).map(Object::from)
    }

    /// Sends a request, and sends it again when that may help: Stripe couldn't be reached, was
    /// busy, or said so itself. A `POST` carries the same idempotency key every time, so a
    /// payment that went through but whose answer got lost isn't made twice.
    async fn send(
        &self,
        method: &Method,
        host: Host,
        path: &str,
        params: &Params,
        file: Option<&Upload>,
    ) -> Result<Response> {
        let idempotency_key = (*method == Method::POST).then(|| {
            self.idempotency_key
                .clone()
                .unwrap_or_else(|| laravel::str::uuid().to_string())
        });
        if !stays_in_place(path) {
            return Err(Error::Invalid(format!(
                "{method} {path} wasn't sent: an ID in it is empty, `.` or `..`, which would make it another request."
            )));
        }
        let mut attempt = 0;

        loop {
            let outcome = self
                .attempt(method, host, path, params, file, idempotency_key.as_deref())
                .await;
            let may_retry = attempt < self.inner.max_retries;
            attempt += 1;

            match outcome {
                Ok(answer) if answer.successful() => return Ok(answer),
                Ok(answer) if may_retry && is_worth_retrying(&answer) => {
                    tokio::time::sleep(wait_before(attempt, answer.header("retry-after"))).await;
                }
                Ok(answer) => return Err(error_of(&answer, method, path)),
                Err(_) if may_retry => tokio::time::sleep(wait_before(attempt, None)).await,
                Err(error) => return Err(error.into()),
            }
        }
    }

    async fn attempt(
        &self,
        method: &Method,
        host: Host,
        path: &str,
        params: &Params,
        file: Option<&Upload>,
        idempotency_key: Option<&str>,
    ) -> std::result::Result<Response, client::Error> {
        let base = match host {
            Host::Api => &self.inner.url,
            Host::Files => &self.inner.files_url,
        };
        let mut request = client::request(method.clone(), format!("{base}{path}"))
            .token(&self.inner.secret)
            .accept_json()
            .timeout(self.inner.timeout)
            .header("stripe-version", &self.inner.version)
            .header(
                "user-agent",
                concat!("stripe-for-laravel-rust/", env!("CARGO_PKG_VERSION")),
            );
        if let Some(account) = &self.account {
            request = request.header("stripe-account", account);
        }
        if let Some(key) = idempotency_key {
            request = request.header("idempotency-key", key);
        }

        request = match (method == Method::POST, file) {
            (true, Some(file)) => request.form(params.pairs().to_vec()).attach(
                "file",
                Attachment::from_data(file.contents.clone(), file.name.clone()),
            ),
            (true, None) => request.form(params.pairs().to_vec()),
            (false, _) if params.is_empty() => request,
            (false, _) => request.query(params.pairs().to_vec()),
        };

        request.await
    }
}

/// Stripe tells whether to retry. Where it doesn't, a conflict, a rate limit, and a server
/// error may each be over the next time.
fn is_worth_retrying(answer: &Response) -> bool {
    match answer.header("stripe-should-retry") {
        Some("true") => true,
        Some("false") => false,
        _ => matches!(answer.status().as_u16(), 409 | 429 | 500..),
    }
}

/// Half a second, then one, then two, at most eight, and never exactly the same as another
/// process that failed in the same moment.
fn wait_before(attempt: u32, retry_after: Option<&str>) -> Duration {
    let base = Duration::from_millis(500 * 2u64.saturating_pow(attempt.saturating_sub(1)))
        .min(Duration::from_secs(8));
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|since| since.subsec_nanos())
        .unwrap_or_default();
    let jittered = base.mul_f64(0.5 + f64::from(nanos % 1000) / 2000.0);

    let asked = retry_after
        .and_then(|seconds| seconds.trim().parse::<u64>().ok())
        .filter(|seconds| *seconds <= 60)
        .map(Duration::from_secs);

    asked.map_or(jittered, |asked| asked.max(jittered))
}

fn read(answer: &Response, method: &Method, path: &str) -> Result<Value> {
    serde_json::from_slice(answer.bytes()).map_err(|source| Error::Decode {
        request: format!("{method} {path}"),
        source,
    })
}

fn error_of(answer: &Response, method: &Method, path: &str) -> Error {
    let body: Value = answer.json().unwrap_or(Value::Null);
    let error = &body["error"];
    let text = |field: &str| error[field].as_str().map(ToOwned::to_owned);

    Error::Api(Box::new(ApiError {
        request: format!("{method} {path}"),
        status: answer.status().as_u16(),
        kind: text("type").unwrap_or_else(|| "api_error".to_owned()),
        code: text("code"),
        decline_code: text("decline_code"),
        param: text("param"),
        message: text("message").unwrap_or_else(|| answer.text().chars().take(300).collect()),
        request_id: answer.header("request-id").map(ToOwned::to_owned),
        body,
    }))
}

/// Whether every segment of a path stays where it is. An empty one, `.`, and `..` don't: a URL
/// drops them, and `/v1/customers/../balance_transactions` is a request for every customer's.
fn stays_in_place(path: &str) -> bool {
    path.trim_start_matches('/')
        .split('/')
        .all(|segment| !matches!(segment, "" | "." | ".."))
}

/// Writes an ID into a path so that it stays one segment, whatever it holds.
pub(crate) fn segment(id: &str) -> String {
    id.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                char::from(byte).to_string()
            }
            byte => format!("%{byte:02X}"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wait_grows_and_listens_to_stripe() {
        assert!(wait_before(1, None) <= Duration::from_millis(500));
        assert!(wait_before(1, None) >= Duration::from_millis(250));
        assert!(wait_before(3, None) >= Duration::from_secs(1));
        assert!(wait_before(30, None) <= Duration::from_secs(8));
        assert_eq!(wait_before(1, Some("3")), Duration::from_secs(3));
        assert!(wait_before(1, Some("3600")) <= Duration::from_millis(500));
    }

    #[test]
    fn an_id_can_not_leave_its_place_in_a_path() {
        assert_eq!(segment("cus_123"), "cus_123");
        assert_eq!(segment("../charges"), "..%2Fcharges");
        assert_eq!(segment("a?b=c"), "a%3Fb%3Dc");
    }
}
