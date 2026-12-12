//! Money, tax, and rounding primitives for [Laravel for Rust](https://crates.io/crates/laravel-rust).
//!
//! The package stays a Laravel for Rust package: [`DukupalembangServiceProvider`] registers an
//! empty migration set, and the domain types below stay independent of the framework.
//!
//! ```no_run
//! use laravel::Application;
//! use dukupalembang_laravel::DukupalembangServiceProvider;
//!
//! let _app = Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(DukupalembangServiceProvider);
//!     })
//!     .create();
//! ```

mod currency;
mod error;
mod money;
mod provider;
mod rate;

pub use currency::Currency;
pub use error::DukuError;
pub use money::{Allocation, Money};
pub use provider::DukupalembangServiceProvider;
pub use rate::{Rounding, TaxMode, TaxRate};
