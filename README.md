# markisaungu-laravel-rust

Package Laravel for Rust untuk member, tier, dan poin loyalitas.

- Crate: `markisaungu-laravel`
- Provider: `MarkisaunguServiceProvider`
- Target: Rust 1.99, edition 2024, `laravel-rust` 0.3.0

## Tipe

- `Tier`, `Member`, `PointEntry`.
- `PointKind` (`Earn`, `Redeem`, `Expire`, `Adjust`).
- `NewTier`, `EarnPoints`, `RedeemPoints`.
- `Loyalty`, `MarkisaError`.

## Aturan

- Poin adalah integer, bukan uang.
- Member hanya bisa didaftarkan dari kontak `ContactKind::Customer`; satu kontak
  hanya punya satu membership dan satu kode hanya dipakai satu member.
- `earn` menambah poin, `redeem` mengurangi poin, dan `expire` menulis entry
  `expire`. Semua perubahan saldo tercatat di `markisaungu_point_entries`.
- `earn` dan `redeem` menerima idempotency key; mengulang key yang sama
  mengembalikan entry lama tanpa mengubah saldo lagi.
- `redeem` ditolak bila saldo kurang; saldo tidak pernah negatif.
- `adjust` menulis entry `adjust` dengan delta bertanda; saldo tidak boleh negatif.
  Penyesuaian tidak dihitung sebagai poin earn seumur hidup untuk tier.
- `deactivate_member` menghentikan earn, redeem, dan evaluasi tier tanpa menghapus
  riwayat poin. `set_tier_active` mengeluarkan tier dari evaluasi tanpa menghapusnya.
- `points_balance` di `markisaungu_members` hanyalah cache; `balance` menghitung ulang
  dari jumlah `delta` seluruh entry.
- `expires_at` hanya berarti pada entry `earn`. `expire` menulis satu entry
  `expire` per entry earn yang jatuh tempo, dibatasi saldo yang tersisa, dan tidak
  pernah memproses entry earn yang sama dua kali.
- Tier dihitung dari total poin earn seumur hidup, bukan dari saldo. Tier dengan
  `threshold_points` tertinggi yang sudah tercapai menjadi tier member.
- `earn_bps` divalidasi `0..=10000` basis poin dan disimpan untuk kebutuhan harga
  berikutnya.
- Package ini tidak mengetahui order; pemanggil yang mengaitkan `order_key`.

## Test

```sh
cargo test -p markisaungu-laravel --all-targets --features sqlite
cargo clippy -p markisaungu-laravel --all-targets --features sqlite -- -D warnings
```

## Instalasi

Crate tersedia di crates.io:

```toml
[dependencies]
markisaungu-laravel = "0.1"
```

Daftarkan `MarkisaunguServiceProvider`; lihat `docs/installation.md` untuk langkah lengkap.
