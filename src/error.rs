use std::fmt;

use laravel::http::client;
use serde_json::Value;

/// What a call to Stripe returns.
pub type Result<T> = std::result::Result<T, Error>;

/// Why a call to Stripe failed.
#[derive(Debug)]
pub enum Error {
    /// Stripe answered with an error.
    Api(Box<ApiError>),
    /// Stripe couldn't be reached, or didn't answer in time, after every retry.
    Transport(Box<client::Error>),
    /// Stripe's answer couldn't be read.
    Decode {
        /// What was read, such as `POST /v1/customers`.
        request: String,
        /// What didn't fit.
        source: serde_json::Error,
    },
    /// A webhook's signature didn't check out. Answer it with a `400`, and do nothing else.
    Signature(String),
    /// The call wasn't sent, because what it was given can't make the request it stands for,
    /// such as `..` for an ID.
    Invalid(String),
    /// The package isn't set up for what was asked, such as a missing key.
    Setup(String),
}

/// An error Stripe answered with.
#[derive(Debug, Clone, PartialEq)]
pub struct ApiError {
    /// The request, such as `POST /v1/payment_intents`.
    pub request: String,
    /// The HTTP status.
    pub status: u16,
    /// The kind of error: `card_error`, `invalid_request_error`, `api_error`,
    /// `idempotency_error`.
    pub kind: String,
    /// What exactly went wrong, such as `card_declined` or `resource_missing`.
    pub code: Option<String>,
    /// Why the card's bank declined, such as `insufficient_funds`.
    pub decline_code: Option<String>,
    /// The parameter that was wrong.
    pub param: Option<String>,
    /// Stripe's message. For a card error, it may be shown to the customer.
    pub message: String,
    /// The ID of the request, which Stripe's support asks for.
    pub request_id: Option<String>,
    /// The whole answer.
    pub body: Value,
}

impl Error {
    /// What Stripe answered with, if it answered.
    pub fn api(&self) -> Option<&ApiError> {
        match self {
            Self::Api(error) => Some(error),
            _ => None,
        }
    }

    /// The HTTP status Stripe answered with, if it answered.
    pub fn status(&self) -> Option<u16> {
        self.api().map(|error| error.status)
    }

    /// What exactly went wrong, such as `card_declined`.
    pub fn code(&self) -> Option<&str> {
        self.api()?.code.as_deref()
    }

    /// Whether the customer's card was the problem: declined, expired, wrong number. The
    /// message may be shown to the customer.
    pub fn is_card_error(&self) -> bool {
        self.api().is_some_and(|error| error.kind == "card_error")
    }

    /// Whether the request was wrong: a missing parameter, an unknown ID.
    pub fn is_invalid_request(&self) -> bool {
        self.api()
            .is_some_and(|error| error.kind == "invalid_request_error")
    }

    /// Whether the thing asked for doesn't exist (`404`).
    pub fn is_not_found(&self) -> bool {
        self.status() == Some(404)
    }

    /// Whether the key is missing, wrong, or revoked (`401`).
    pub fn is_unauthorized(&self) -> bool {
        self.status() == Some(401)
    }

    /// Whether the key may not do this, as a restricted key may not (`403`).
    pub fn is_forbidden(&self) -> bool {
        self.status() == Some(403)
    }

    /// Whether too many requests were sent, and retrying didn't help (`429`).
    pub fn is_rate_limited(&self) -> bool {
        self.status() == Some(429)
    }

    /// Whether an idempotency key was used again with other parameters.
    pub fn is_idempotency_error(&self) -> bool {
        self.api()
            .is_some_and(|error| error.kind == "idempotency_error")
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Api(error) => {
                write!(
                    formatter,
                    "Stripe answered {} with status {}: {}",
                    error.request, error.status, error.message
                )
            }
            Self::Transport(error) => write!(formatter, "Stripe couldn't be reached: {error}"),
            Self::Decode { request, source } => write!(
                formatter,
                "Stripe's answer to {request} couldn't be read: {source}"
            ),
            Self::Signature(problem) | Self::Setup(problem) | Self::Invalid(problem) => {
                formatter.write_str(problem)
            }
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Transport(error) => Some(error.as_ref()),
            Self::Decode { source, .. } => Some(source),
            _ => None,
        }
    }
}

impl From<client::Error> for Error {
    fn from(error: client::Error) -> Self {
        Self::Transport(Box::new(error))
    }
}
