//! Money, tax, and rounding primitives for [Laravel for Rust](https://crates.io/crates/laravel-rust).
//!
//! [`DukuPalembangServiceProvider`] registers the package's migrations. Register it in
//! your application:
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

mod provider;

pub use provider::DukuPalembangServiceProvider;
