# markisaungu-laravel

`markisaungu-laravel` menyediakan member, tier, dan poin loyalitas untuk aplikasi
Laravel for Rust. Package ini tidak mengetahui order; pemanggil yang menghubungkan
poin dengan pesanan.

Provider `MarkisaUnguServiceProvider` mendaftarkan migrasi package. Daftarkan
provider di aplikasi:

```rust
use laravel::Application;
use markisaungu_laravel::MarkisaUnguServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(MarkisaUnguServiceProvider);
    })
    .create();
```

`Loyalty` adalah service tanpa state:

```rust
use markisaungu_laravel::{EarnPoints, Loyalty, NewTier};

let loyalty = Loyalty::new();

loyalty.create_tier(NewTier::new("silver", 500)).await?;

let member = loyalty.enroll(contact_id, "MBR-001").await?;

loyalty
    .earn(EarnPoints::new(member.id, 120, "purchase").idempotency_key("order:1:earn"))
    .await?;

assert_eq!(loyalty.balance(member.id).await?, 120);
```
