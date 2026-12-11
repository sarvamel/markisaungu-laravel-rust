//! Members, tiers, and loyalty points for [Laravel for Rust](https://crates.io/crates/laravel-rust).
//!
//! [`MarkisaUnguServiceProvider`] registers the package's migrations. Register it in
//! your application:
//!
//! ```no_run
//! use laravel::Application;
//! use markisaungu_laravel::MarkisaUnguServiceProvider;
//!
//! let _app = Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(MarkisaUnguServiceProvider);
//!     })
//!     .create();
//! ```

mod provider;

pub use provider::MarkisaUnguServiceProvider;
