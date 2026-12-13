//! Members, tiers, and loyalty points for [Laravel for Rust](https://crates.io/crates/laravel-rust).
//!
//! Tiers live in `markisaungu_tiers`, memberships in `markisaungu_members`, and every
//! balance change in `markisaungu_point_entries`. [`Loyalty`] computes the balance
//! from the entries, so the cached `points_balance` is never the source of
//! truth.
//!
//! ```no_run
//! use laravel::Application;
//! use markisaungu_laravel::MarkisaunguServiceProvider;
//!
//! let _app = Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(MarkisaunguServiceProvider);
//!     })
//!     .create();
//! ```

mod error;
mod events;
mod integration;
mod models;
mod provider;
mod services;
mod support;

pub use error::{MarkisaError, MarkisaResult};
pub use events::{MemberEnrolled, MemberExpired};
pub use integration::{HasMember, MEMBER_COLUMN, MEMBER_TABLE, MemberId, member_column};
pub use models::{Member, PointEntry, PointKind, Tier};
pub use provider::MarkisaunguServiceProvider;
pub use services::loyalty::Loyalty;
pub use support::{AdjustPoints, EarnPoints, NewTier, RedeemPoints};
