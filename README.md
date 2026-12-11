# markisaungu-laravel-rust

Package Laravel for Rust untuk member, tier, dan poin loyalitas.

- Crate: `markisaungu-laravel`
- Provider: `MarkisaUnguServiceProvider`
- Target: Rust 1.99, edition 2024, `laravel-rust` 0.3.0

## Test

```sh
cargo test -p markisaungu-laravel --all-targets --features sqlite
cargo clippy -p markisaungu-laravel --all-targets --features sqlite -- -D warnings
```
