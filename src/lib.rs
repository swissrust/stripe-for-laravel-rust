#![warn(missing_docs)]
//! The whole [Stripe](https://stripe.com) API for [Laravel for Rust](https://laravel.com/rust)
//! applications.
//!
//! ```no_run
//! # async fn example() -> stripe::Result<()> {
//! use serde_json::json;
//!
//! let stripe = stripe::client().await?;
//!
//! let intent = stripe
//!     .payment_intents()
//!     .create(json!({
//!         "amount": 2000,
//!         "currency": "chf",
//!         "automatic_payment_methods": { "enabled": true },
//!         "metadata": { "order": "7" },
//!     }))
//!     .await?;
//!
//! println!("{} is {:?}", intent.id(), intent.str("status"));
//! # Ok(())
//! # }
//! ```
//!
//! # Getting started
//!
//! Register [`StripeServiceProvider`] in `src/app.rs` and set `STRIPE_SECRET`. [`StripeConfig`]
//! lists every setting.
//!
//! # How it is laid out
//!
//! - [`Stripe`] is the connection. Every part of the API is a method on it that returns a
//!   service: [`Stripe::customers`], [`Stripe::payment_intents`], [`Stripe::invoices`]. The
//!   services and their methods are written from Stripe's own description of its API, so every
//!   operation is there: [`api::OPERATIONS`] lists them.
//! - Parameters are [`Params`], written with `json!` under the names Stripe documents.
//! - Answers are an [`Object`] or a [`List`] of them, read by the names Stripe documents.
//! - [`webhook`] checks that a webhook was sent by Stripe, and reads its [`webhook::Event`].
//! - [`Error`] tells a declined card from a wrong request from an unreachable Stripe.
//!
//! # What it does for you
//!
//! - Every `POST` carries an idempotency key, and requests that may work the next time are
//!   sent again, so a lost answer doesn't charge a customer twice.
//! - The API version is pinned, so an upgrade of your Stripe account changes nothing until you
//!   upgrade this package.
//! - Keys never appear in `Debug` output or in errors.

/// Every operation of the API, written from Stripe's description of it.
pub mod api;
mod client;
mod commands;
mod config;
mod error;
mod object;
mod params;
mod provider;
mod tools;
pub mod webhook;

pub use client::{API_VERSION, Stripe, Upload};
pub use config::StripeConfig;
pub use error::{ApiError, Error, Result};
pub use object::{List, Object};
pub use params::Params;
pub use provider::StripeServiceProvider;

/// The connection the provider made from `STRIPE_SECRET`.
///
/// # Errors
///
/// Fails when the provider isn't registered or `STRIPE_SECRET` isn't set.
pub async fn client() -> Result<Stripe> {
    laravel::container::resolve::<Stripe>()
        .await
        .map(|stripe| (*stripe).clone())
        .map_err(|_| {
            Error::Setup(
                "Stripe isn't set up. Register StripeServiceProvider and set STRIPE_SECRET."
                    .to_owned(),
            )
        })
}
