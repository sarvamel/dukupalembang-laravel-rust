//! Money, tax, and rounding primitives for [Laravel for Rust](https://crates.io/crates/laravel-rust).
//!
//! The package stays a Laravel for Rust package: [`DukuPalembangServiceProvider`] registers an
//! empty migration set, and the domain types below stay independent of the framework.
//!
//! ```no_run
//! use laravel::Application;
//! use dukupalembang_laravel::DukuPalembangServiceProvider;
//!
//! let _app = Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(DukuPalembangServiceProvider);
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
pub use provider::DukuPalembangServiceProvider;
pub use rate::{Rounding, TaxMode, TaxRate};
