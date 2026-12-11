# markisaungu-laravel

`markisaungu-laravel` menyediakan members, tiers, and loyalty points untuk aplikasi Laravel for Rust.

Provider `MarkisaUnguServiceProvider` mendaftarkan migrasi package. Daftarkan provider
di aplikasi:

```rust
use laravel::Application;
use markisaungu_laravel::MarkisaUnguServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(MarkisaUnguServiceProvider);
    })
    .create();
```
