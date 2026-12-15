# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## 0.1.8 - 2026-12-15

### Changed

- Bump crate and internal dependency versions for release consistency.

## 0.1.0 - 2026-12-12

### Added

- Tiers in `markisaungu_tiers`, memberships in `markisaungu_members`, and balance changes
  in `markisaungu_point_entries`.
- `Loyalty::enroll`, `earn`, `redeem`, `balance`, `evaluate_tier`, `expire`, and
  `create_tier`.
- Idempotent earning and redemption, a non-negative balance check, and expiry that
  never processes the same earn entry twice.
- Tier evaluation from lifetime earned points rather than the current balance.
