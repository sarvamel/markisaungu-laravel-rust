# markisaungu-laravel-rust

Package Laravel for Rust untuk member, tier, dan poin loyalitas pada backend kafe `kedondongmasam`.

- Crate: `markisaungu-laravel`
- Provider: `MarkisaUnguServiceProvider`
- Target: Rust 1.99, edition 2024, `laravel-rust` 0.3.0
- Desain sistem dan DAG: `../kedondongmasam-laravel-rust/PLAN.md`
- Aturan wajib: `../kedondongmasam-laravel-rust/AGENTS.md`

## Test

```sh
cargo test -p markisaungu-laravel --all-targets --features sqlite
cargo clippy -p markisaungu-laravel --all-targets --features sqlite -- -D warnings
```
