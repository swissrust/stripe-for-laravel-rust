//! Webhooks: what Stripe tells your application, and the proof that it was Stripe.

use std::ops::Deref;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use hmac::{Hmac, KeyInit, Mac};
use laravel::http::Request;
use sha2::Sha256;

use crate::config::StripeConfig;
use crate::error::{Error, Result};
use crate::object::Object;

/// Something that happened in your Stripe account.
///
/// ```
/// # use serde_json::json;
/// # let event = stripe::webhook::Event::from(stripe::Object::from(json!({
/// #     "id": "evt_1", "type": "payment_intent.succeeded", "livemode": false,
/// #     "data": { "object": { "id": "pi_1", "amount": 2000 } },
/// # })));
/// match event.kind() {
///     "payment_intent.succeeded" => {
///         let intent = event.object();
///         assert_eq!(intent.i64("amount"), Some(2000));
///     }
///     _ => {}
/// }
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Event(Object);

impl Event {
    /// What happened, such as `payment_intent.succeeded` or `customer.subscription.deleted`.
    pub fn kind(&self) -> &str {
        self.0.str("type").unwrap_or_default()
    }

    /// What it happened to: the payment intent, the subscription, the invoice, as it was at
    /// that moment.
    pub fn object(&self) -> Object {
        self.0
            .object("data.object")
            .unwrap_or_else(|| Object::from(serde_json::Value::Null))
    }

    /// Whether it happened in live mode.
    pub fn is_live(&self) -> bool {
        self.0.bool("livemode").unwrap_or(false)
    }

    /// The connected account it happened in, for a Connect webhook.
    pub fn account(&self) -> Option<&str> {
        self.0.str("account")
    }
}

impl Deref for Event {
    type Target = Object;

    fn deref(&self) -> &Object {
        &self.0
    }
}

impl From<Object> for Event {
    fn from(object: Object) -> Self {
        Self(object)
    }
}

/// The event of a webhook request, once its signature is checked against
/// `STRIPE_WEBHOOK_SECRET`.
///
/// ```no_run
/// use laravel::prelude::*;
///
/// pub async fn store(request: Request) -> laravel::Result<&'static str> {
///     let Ok(event) = stripe::webhook::event(&request) else {
///         laravel::abort!(400);
///     };
///
///     // Handle event.kind()...
///
///     Ok("")
/// }
/// ```
///
/// The route must be outside of CSRF protection, as routes in the `api` group are.
///
/// # Errors
///
/// Fails when the secret isn't set, the signature is missing, wrong, or too old, or the body
/// isn't an event. Whatever the reason, answer with a `400` and do nothing else.
pub fn event(request: &Request) -> Result<Event> {
    let config = laravel::config::config();
    let config = config.section::<StripeConfig>();
    let secret = config
        .webhook_secret
        .as_deref()
        .map(str::trim)
        .filter(|secret| !secret.is_empty())
        .ok_or_else(|| {
            Error::Setup(
                "Webhooks need their signing secret. Set STRIPE_WEBHOOK_SECRET.".to_owned(),
            )
        })?;
    let payload = request
        .content()
        .ok_or_else(|| Error::Signature("The webhook has no body.".to_owned()))?;
    let signature = request.header("stripe-signature").ok_or_else(|| {
        Error::Signature("The webhook has no Stripe-Signature header.".to_owned())
    })?;

    verify(
        payload,
        signature,
        secret,
        Duration::from_secs(config.webhook_tolerance_seconds),
    )
}

/// Checks a webhook's signature and reads its event.
///
/// `payload` must be the body exactly as it arrived: parsed and written again, it no longer
/// matches the signature.
///
/// # Errors
///
/// Fails when the signature is missing, wrong, or older than `tolerance`, or the body isn't an
/// event.
pub fn verify(payload: &[u8], signature: &str, secret: &str, tolerance: Duration) -> Result<Event> {
    verify_at(payload, signature, secret, tolerance, now())
}

/// Stripe sends one signature for each of an endpoint's secrets, two while one is rolled.
const MOST_SIGNATURES: usize = 8;

fn verify_at(
    payload: &[u8],
    signature: &str,
    secret: &str,
    tolerance: Duration,
    now: u64,
) -> Result<Event> {
    let mut timestamp = None;
    let mut candidates = Vec::new();
    for part in signature.split(',') {
        match part.trim().split_once('=') {
            Some(("t", value)) => timestamp = value.parse::<u64>().ok(),
            Some(("v1", value)) => candidates.push(value),
            _ => {}
        }
    }
    let timestamp =
        timestamp.ok_or_else(|| Error::Signature("The signature has no timestamp.".to_owned()))?;

    if secret.trim().is_empty() {
        return Err(Error::Setup(
            "A webhook can't be checked against an empty signing secret.".to_owned(),
        ));
    }

    // Signed once, however many signatures the header holds: whoever sends it writes the
    // header, and must not decide how often the body is hashed. Each comparison takes the same
    // time wherever the signatures differ.
    let mut mac =
        Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("HMAC accepts keys of any length");
    mac.update(timestamp.to_string().as_bytes());
    mac.update(b".");
    mac.update(payload);
    let matches = candidates
        .iter()
        .take(MOST_SIGNATURES)
        .filter_map(|candidate| bytes_of(candidate))
        .any(|candidate| mac.clone().verify_slice(&candidate).is_ok());
    if !matches {
        return Err(Error::Signature("The webhook's signature doesn't match. It wasn't sent by Stripe, or the signing secret is another endpoint's.".to_owned()));
    }
    // Checked after the signature, so only Stripe's own old events are told that they are old.
    if now.abs_diff(timestamp) > tolerance.as_secs() {
        return Err(Error::Signature(
            "The webhook is too old. It may be a replay.".to_owned(),
        ));
    }

    let object: Object = serde_json::from_slice(payload).map_err(|source| Error::Decode {
        request: "the webhook".to_owned(),
        source,
    })?;

    Ok(Event(object))
}

/// The `Stripe-Signature` header Stripe would send for a payload, signed now. For testing your
/// webhook handler.
///
/// ```
/// let payload = br#"{"id":"evt_1","type":"invoice.paid"}"#;
/// let header = stripe::webhook::sign(payload, "whsec_test");
///
/// let event = stripe::webhook::verify(payload, &header, "whsec_test", std::time::Duration::from_secs(300)).unwrap();
/// assert_eq!(event.kind(), "invoice.paid");
/// ```
pub fn sign(payload: &[u8], secret: &str) -> String {
    sign_at(payload, secret, now())
}

fn sign_at(payload: &[u8], secret: &str, timestamp: u64) -> String {
    let mut mac =
        Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("HMAC accepts keys of any length");
    mac.update(timestamp.to_string().as_bytes());
    mac.update(b".");
    mac.update(payload);
    let signature: String = mac
        .finalize()
        .into_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();

    format!("t={timestamp},v1={signature}")
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|since| since.as_secs())
        .unwrap_or_default()
}

fn bytes_of(hex: &str) -> Option<Vec<u8>> {
    if !hex.len().is_multiple_of(2) || !hex.is_ascii() {
        return None;
    }

    (0..hex.len())
        .step_by(2)
        .map(|index| u8::from_str_radix(&hex[index..index + 2], 16).ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAYLOAD: &[u8] = br#"{"id":"evt_1","type":"payment_intent.succeeded","livemode":true,"data":{"object":{"id":"pi_1"}}}"#;
    const SECRET: &str = "whsec_test";
    const FIVE_MINUTES: Duration = Duration::from_secs(300);

    #[test]
    fn a_signed_event_is_read() {
        let event = verify_at(
            PAYLOAD,
            &sign_at(PAYLOAD, SECRET, 1000),
            SECRET,
            FIVE_MINUTES,
            1100,
        )
        .expect("an event");

        assert_eq!(event.kind(), "payment_intent.succeeded");
        assert_eq!(event.object().id(), "pi_1");
        assert_eq!(event.id(), "evt_1");
        assert!(event.is_live());
    }

    #[test]
    fn the_signature_is_the_one_stripe_computes() {
        // HMAC-SHA256 of `12345.{}` with the key `secret`, computed elsewhere.
        let known = "t=12345,v1=4df28e080fc082b61331789f00e00e122571a07d78931a85ae3d327292701d4e";

        assert_eq!(sign_at(b"{}", "secret", 12345), known);
        assert!(verify_at(b"{}", known, "secret", FIVE_MINUTES, 12345).is_ok());
    }

    #[test]
    fn anything_else_is_refused() {
        let signed = sign_at(PAYLOAD, SECRET, 1000);
        let refused = |payload: &[u8], header: &str, secret: &str, now: u64| {
            matches!(
                verify_at(payload, header, secret, FIVE_MINUTES, now),
                Err(Error::Signature(_))
            )
        };

        assert!(
            refused(b"{\"id\":\"evt_2\"}", &signed, SECRET, 1000),
            "another body"
        );
        assert!(
            refused(PAYLOAD, &signed, "whsec_other", 1000),
            "another secret"
        );
        assert!(refused(PAYLOAD, &signed, SECRET, 1301), "too old");
        assert!(refused(PAYLOAD, &signed, SECRET, 600), "from the future");
        assert!(refused(PAYLOAD, "v1=abc", SECRET, 1000), "no timestamp");
        assert!(refused(PAYLOAD, "t=1000", SECRET, 1000), "no signature");
        assert!(
            refused(PAYLOAD, "t=1000,v1=zz,v0=aa", SECRET, 1000),
            "nonsense"
        );
        assert!(refused(PAYLOAD, "", SECRET, 1000), "nothing");
    }

    #[test]
    fn one_matching_signature_among_several_is_enough() {
        // While a secret is rolled, Stripe signs with the old and the new one.
        let signed = sign_at(PAYLOAD, SECRET, 1000);
        let both = signed.replace(",v1=", ",v1=00ff,v1=");

        assert!(verify_at(PAYLOAD, &both, SECRET, FIVE_MINUTES, 1000).is_ok());
    }

    #[test]
    fn only_the_first_few_signatures_are_looked_at() {
        let signed = sign_at(PAYLOAD, SECRET, 1000);
        let buried = signed.replace(
            ",v1=",
            &format!("{},v1=", ",v1=00ff".repeat(MOST_SIGNATURES)),
        );

        assert!(verify_at(PAYLOAD, &buried, SECRET, FIVE_MINUTES, 1000).is_err());
    }

    #[test]
    fn an_empty_secret_checks_nothing() {
        let signed = sign_at(PAYLOAD, "", 1000);

        assert!(matches!(
            verify_at(PAYLOAD, &signed, "", FIVE_MINUTES, 1000),
            Err(Error::Setup(_))
        ));
    }
}
