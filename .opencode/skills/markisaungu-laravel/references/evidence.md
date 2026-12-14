# Evidence

Scope: the documentation set for `markisaungu-laravel` `0.1.1` (commit `79a2c18`, no tag),
analyzed `2026-12-14`. This file records what was read, what was checked, and what was not run.

Files covered:

- `README.md`
- `docs/introduction.md`, `docs/installation.md`, `docs/usage.md`, `docs/architecture.md`,
  `docs/errors.md`, `docs/compatibility.md`
- `.opencode/skills/markisaungu-laravel/SKILL.md` and
  `references/{api,recipes,errors-and-pitfalls,internals,compatibility,evidence}.md`

## 1. Coverage ledger

Every public export in `src/lib.rs:27-33` and every `Loyalty` method has a home in the docs and
the skill.

### Types and constants

| Export | Documented in | Source |
| --- | --- | --- |
| `Loyalty` | README, `docs/usage.md`, `references/api.md` | `src/services/loyalty/mod.rs:21-30` |
| `Member` | README, `docs/architecture.md`, `references/api.md` | `src/models/member.rs:4-27` |
| `Tier` | README, `docs/architecture.md`, `references/api.md` | `src/models/tier.rs:4-25` |
| `PointEntry` | README, `docs/architecture.md`, `references/api.md` | `src/models/point_entry.rs:32-56` |
| `PointKind` | README, `docs/architecture.md`, `references/api.md` | `src/models/point_entry.rs:6-30` |
| `NewTier` | README, `docs/usage.md`, `references/api.md` | `src/support/types/new_tier.rs:4-38` |
| `EarnPoints` | README, `docs/usage.md`, `references/api.md` | `src/support/types/earn_points.rs:4-59` |
| `RedeemPoints` | README, `docs/usage.md`, `references/api.md` | `src/support/types/redeem_points.rs:3-48` |
| `AdjustPoints` | README, `docs/usage.md`, `references/api.md` | `src/support/types/adjust_points.rs:3-39` |
| `MemberEnrolled` | `docs/architecture.md`, `references/api.md` | `src/events.rs:5-10` |
| `MemberExpired` | `docs/architecture.md`, `references/api.md` | `src/events.rs:12-17` |
| `MarkisaError`, `MarkisaResult` | README, `docs/errors.md`, `references/errors-and-pitfalls.md` | `src/error.rs:1-62` |
| `MarkisaunguServiceProvider` | README, `docs/installation.md`, `references/api.md` | `src/provider.rs:9-15` |
| `MemberId` | README, `docs/usage.md`, `references/api.md` | `src/integration.rs:11-37` |
| `HasMember` | README, `docs/usage.md`, `references/api.md` | `src/integration.rs:39-43` |
| `member_column` | README, `docs/usage.md`, `references/api.md` | `src/integration.rs:45-49` |
| `MEMBER_TABLE`, `MEMBER_COLUMN` | `docs/usage.md`, `references/api.md` | `src/integration.rs:6-9` |

### Methods

| Method | Documented in | Source |
| --- | --- | --- |
| `new` | README, `references/api.md` | `src/services/loyalty/mod.rs:26-29` |
| `enroll` | README, `docs/usage.md`, `references/api.md`, `references/recipes.md` | `src/services/loyalty/enroll.rs:13` |
| `earn` | README, `docs/usage.md`, `references/api.md`, `references/recipes.md` | `src/services/loyalty/earn.rs:15` |
| `redeem` | README, `docs/usage.md`, `references/api.md`, `references/recipes.md` | `src/services/loyalty/redeem.rs:16` |
| `adjust` | README, `docs/usage.md`, `references/api.md`, `references/recipes.md` | `src/services/loyalty/adjust.rs:15` |
| `expire` | README, `docs/usage.md`, `references/api.md`, `references/recipes.md` | `src/services/loyalty/expire.rs:16` |
| `evaluate_tier` | README, `docs/usage.md`, `references/api.md`, `references/recipes.md` | `src/services/loyalty/evaluate_tier.rs:11` |
| `balance` | README, `docs/usage.md`, `references/api.md` | `src/services/loyalty/balance.rs:8` |
| `create_tier` | README, `docs/usage.md`, `references/api.md`, `references/recipes.md` | `src/services/loyalty/tiers.rs:12` |
| `deactivate_member` | README, `docs/usage.md`, `references/api.md`, `references/recipes.md` | `src/services/loyalty/deactivate_member.rs:14` |
| `set_tier_active` | README, `docs/usage.md`, `references/api.md`, `references/recipes.md` | `src/services/loyalty/set_tier_active.rs:13` |
| `find_member` | `docs/usage.md`, `references/api.md` | `src/services/loyalty/find.rs:8` |
| `find_member_by_code` | `docs/usage.md`, `references/api.md` | `src/services/loyalty/find.rs:13` |
| `find_member_by_contact` | `docs/usage.md`, `references/api.md` | `src/services/loyalty/find.rs:23` |
| `point_entries` | `docs/usage.md`, `references/api.md` | `src/services/loyalty/find.rs:31` |
| `find_tier` | `docs/usage.md`, `references/api.md` | `src/services/loyalty/find.rs:40` |
| `active_tiers` | `docs/usage.md`, `references/api.md` | `src/services/loyalty/find.rs:45` |
| `find_member_by_id` | `references/api.md` | `src/services/loyalty/integration.rs:9` |
| `member_for` | README, `docs/usage.md`, `references/api.md`, `references/recipes.md` | `src/services/loyalty/integration.rs:14` |
| `members_by_ids` | `docs/usage.md`, `references/api.md`, `references/recipes.md` | `src/services/loyalty/integration.rs:22` |

### Behavioral topics

| Topic | Where |
| --- | --- |
| Code, reason, reference, idempotency limits | README, `docs/usage.md`, `references/errors-and-pitfalls.md` |
| Ledger model and cached balance | README, `docs/architecture.md`, `references/internals.md` |
| Transaction boundaries and member lock | `docs/architecture.md`, `references/internals.md` |
| Tier evaluation and the `earn` filter drift | README, `docs/errors.md`, `references/internals.md` |
| Expiry cap and concurrent expiry | README, `docs/usage.md`, `references/errors-and-pitfalls.md` |
| Idempotency key scope | README, `docs/architecture.md`, `references/errors-and-pitfalls.md` |
| Consumer integration | README, `docs/usage.md`, `references/api.md` |
| Errors and retries | `docs/errors.md`, `references/errors-and-pitfalls.md` |
| Versions, features, CI | `docs/compatibility.md`, `references/compatibility.md` |

## 2. Evidence table

| Claim | Anchor | Verification |
| --- | --- | --- |
| Three tables in one migration | `database/migrations/2027_01_10_000700_markisaungu_create_loyalty_tables.rs:4-52` | Read all 52 lines; three `create` blocks |
| Unique `contact_id`, unique `code`, index on `tier_id` | same file `:18-29` | Read; `unique()` on two columns, `index()` on `tier_id` |
| `tier_id` has no foreign key | same file `:22` | Read; plain `big_integer` column |
| Unique `idempotency_key` over the whole table | same file `:45` | Read; `unique()` with no composite |
| Index on `(kind, expires_at)`, no index on `reference` | same file `:42`, `:49` | Read |
| Cascade foreign key to members | same file `:35-38` | Read; `cascade_on_delete()` |
| Provider registers migrations and calls `discover` | `src/provider.rs:9-15` | Read the whole file |
| Provider order in tests | `tests/common/mod.rs:6-17` | Read; Salakbali, then Markisaungu |
| Driver selection from `TEST_DATABASE_URL` | `tests/common/mod.rs:15-28` | Read; defaults to `sqlite::memory:` |
| `enroll` validates code, contact, duplicates, free tier | `src/services/loyalty/enroll.rs:13-36` | Read |
| `enroll` transaction and after-commit event | `src/services/loyalty/enroll.rs:39-61` | Read; `unpack(transaction)` then dispatch |
| `earn` replay by key before locking | `src/services/loyalty/earn.rs:33-40` | Read; key lookup filters only by key |
| `earn` locks, recomputes balance, updates tier | `src/services/loyalty/earn.rs:42-90` | Read |
| `earn` tier loop counts any positive delta | `src/services/loyalty/earn.rs:65-71` | Read; no `kind` check |
| `redeem` balance check and negative entry | `src/services/loyalty/redeem.rs:55-84` | Read |
| `adjust` rejects zero and negative result | `src/services/loyalty/adjust.rs:24-26`, `:55-64` | Read |
| `expire` selects due earn entries in ID order | `src/services/loyalty/expire.rs:17-23` | Read |
| `expire` reference skip | `src/services/loyalty/expire.rs:28-37` | Read; `reference` lookup per entry |
| `expire` caps at current balance | `src/services/loyalty/expire.rs:60-64` | Read; `min(delta, balance)` |
| `expire` skips inactive members | `src/services/loyalty/expire.rs:39-43` | Read |
| `MemberExpired` per written entry | `src/services/loyalty/expire.rs:92-95` | Read; dispatch inside the loop |
| `evaluate_tier` requires `kind == Earn` | `src/services/loyalty/evaluate_tier.rs:22-26` | Read |
| Tier order is only `threshold_points desc` | `src/services/loyalty/evaluate_tier.rs:28-33` | Read |
| `NoTier` returned before any update | `src/services/loyalty/evaluate_tier.rs:34` | Read |
| `balance` sums entries and rejects inactive | `src/services/loyalty/balance.rs:8-23` | Read; `active_member` then `SUM` |
| `active_member` and `lock_member` guards | `src/services/loyalty/mod.rs:54-77` | Read |
| `find_member_by_code` trims, returns `None` when empty | `src/services/loyalty/find.rs:13-20` | Read |
| Code rules: 1–64 bytes, no whitespace | `src/support/normalize_code.rs:3-15` | Read |
| Reason rules: 1–255 bytes | `src/support/normalize_text.rs:3-15` | Read |
| Optional rules: trim, max 255, empty to `None` | `src/support/normalize_optional.rs:3-22` | Read |
| Key rules: trim, max 191, no whitespace | `src/support/normalize_idempotency.rs:3-19` | Read |
| Positive and non-negative guards | `src/support/positive.rs:3-9`, `src/support/non_negative.rs:3-9` | Read |
| `earn_bps` validated through `TaxRate` | `src/services/loyalty/tiers.rs:15-17` | Read |
| `earn_bps` never read after storage | `src/models/tier.rs:13-15` | Read; `rg "earn_bps" src` finds only the field, builder, and validation |
| 14 error variants; no `PartialEq`, no `Serialize` | `src/error.rs:4-62` | Read; counted variants and derives |
| `unpack` keeps typed errors across a transaction | `src/error.rs:70-77` | Read; `downcast_ref` then `Database` |
| Consumer column helper adds no FK | `src/integration.rs:45-49` | Read; nullable plus `index()` |
| `members_by_ids` empty slice and ID order | `src/services/loyalty/integration.rs:22-34` | Read |
| Lockfile pins siblings at `0.1.0` | `Cargo.lock:807-810`, `:1694-1697`, `:3127-3130` | Read each block |
| Manifest requires `laravel-rust 0.3.0` | `Cargo.toml:41-47` | Read |
| Driver features and docs.rs config | `Cargo.toml:49-57` | Read |
| CI jobs and commands | `.github/workflows/ci.yml:20-164` | Read all job blocks |
| Local commands | `justfile:3-47` | Read |
| Changelog ends at `0.1.0` | `CHANGELOG.md:7-17` | Read |
| Earn idempotence test | `tests/loyalty.rs:150` | Read; same key twice, one entry, balance unchanged |
| Redeem idempotence test | `tests/loyalty.rs:169` | Read |
| Lifetime-earn tier test | `tests/loyalty.rs:187` | Read; earns 700, spends 650, stays silver |
| Second expiry run returns `0` | `tests/loyalty.rs:257` | Read |
| Adjustments excluded from `evaluate_tier` | `tests/loyalty.rs:354` | Read; positive adjustment then `NoTier` |
| Deactivated tier is skipped | `tests/loyalty.rs:398` | Read |
| Typed-ID integration tests | `tests/integration.rs:21`, `:49` | Read both tests |

`rg` checks used during writing:

- `rg "earn_bps" src` to confirm the rate is stored but never consumed by earning logic.
- `rg "idempotency_key" src/services` to confirm every lookup filters by key only.
- `rg "reference" src/services/loyalty/expire.rs database/migrations` to confirm the expire marker
  is a plain column with no unique index.
- `rg "tier_id" src/services/loyalty` to confirm `earn`, `evaluate_tier`, and `enroll` are the
  only writers and that `NoTier` writes nothing.

## 3. Drift table

| Item | Observation | Effect on docs |
| --- | --- | --- |
| Tier filter differs between writers | `earn` counts any positive delta (`src/services/loyalty/earn.rs:65-71`); `evaluate_tier` requires `kind == Earn` (`src/services/loyalty/evaluate_tier.rs:22-26`) | Documented as D-001; README, `docs/errors.md`, and `references/internals.md` warn about promotion followed by `NoTier` |
| Changelog lags the crate | `CHANGELOG.md` ends at `0.1.0`; crate is `0.1.1`; release commit `b93e42c` changes only `Cargo.toml` | Documented as D-002; docs cite the source and commit for `adjust`, `deactivate_member`, and `set_tier_active` |
| Idempotency key is global | Lookups filter by key alone (`src/services/loyalty/earn.rs:33-40`, `src/services/loyalty/redeem.rs:33-40`, `src/services/loyalty/adjust.rs:33-40`); unique index spans the table (`migration:45`) | Documented as D-003; docs require operation and member in the key |
| Expiry cap is final | The amount is capped at the balance and the earn entry is marked done by reference (`src/services/loyalty/expire.rs:60-77`) | Documented; the remainder is never expired later |
| Expiry reference is not unique | No unique index on `reference` (`migration:42`); the check is a plain query | Documented as a concurrency limit; run one worker |
| No release tags | `git log -1` is `79a2c18`; the repository has no tags | Docs cite the commit and `Cargo.toml` version, not a tag |
| `earn_bps` is inert | Stored and validated, never read (`src/models/tier.rs:13-15`) | Documented; callers compute awards themselves |
| `NoTier` does not clear `tier_id` | Return before update (`src/services/loyalty/evaluate_tier.rs:34`) | Documented; not a demotion |
| Tier ties are nondeterministic | Only `threshold_points desc` is ordered (`src/services/loyalty/evaluate_tier.rs:28-33`) | Documented; use distinct thresholds |
| Duplicate pre-checks are unlocked | `src/services/loyalty/enroll.rs:17-27`, `src/services/loyalty/tiers.rs:19-21` | Documented; a racing duplicate surfaces as `Database` |
| Playground registers only the loyalty provider | `playground/src/app.rs:7-13` | Not part of the usage path; the playground never enrolls a member |

## 4. Probe log

Working directory for every probe: `/root/project/markisaungu-laravel-rust`.

| Probe | Command | Result | Log |
| --- | --- | --- | --- |
| P-001 | `cargo test -p markisaungu-laravel --all-targets --features sqlite` | exit 0; 18 loyalty tests and 2 integration tests passed; 0 failed | `/tmp/opencode/markisaungu-alltargets.log` |
| P-002 | `cargo test -p markisaungu-laravel --doc --features sqlite` | exit 0; 1 doctest passed | `/tmp/opencode/markisaungu-doc.log` |
| P-003 | `cargo fmt --all -- --check` | exit 0; no diff | `/tmp/opencode/markisaungu-fmt.log` |
| P-004 | `cargo clippy --workspace --all-targets -- -D warnings` | exit 0; finished with no warnings | `/tmp/opencode/markisaungu-clippy.log` |
| P-005 | `bash /tmp/opencode/markisaungu-anchor-probe.sh` | All markdown links resolve; all backtick file anchors exist and are in range; skill frontmatter has `name` and `description` | `/tmp/opencode/markisaungu-anchor-probe.log` |

P-005 extraction rules: every markdown link target that is not `http`, `mailto`, or a fragment;
every backtick token ending in `.rs`, `.toml`, `.md`, `.lock`, `.yml`, `.yaml`, or `.sh`, plus
`justfile`, with an optional `:line` or `:line-line` suffix inside the backticks; `*` glob tokens
skipped. The first run used a looser extractor that ignored ranges inside backticks and missed
two off-by-one spans (`CHANGELOG.md` has 17 lines, `justfile` has 76) plus bare basenames such as
`src/services/loyalty/earn.rs:32-90`. The extractor was tightened, every bare basename was expanded to its full path,
the two spans were corrected, and the final run is clean.

One skill-relative rule: inside `.opencode/skills/markisaungu-laravel/`, a token that starts with
`references/` is resolved against the skill directory, because the coverage tables cite sibling
references that way.

Not run:

- No PostgreSQL or MySQL run. Docker is not part of this documentation change; CI covers those
  drivers and `TEST_DATABASE_URL` is the local switch.
- No `cargo publish --dry-run`. The docs change does not touch package contents, and CI runs it.
- No MSRV check with `1.99.0`; the local toolchain compiled the crate as part of P-001.
- No load or concurrency test. The concurrency statements come from reading the lock, the
  transaction boundaries, and the unique indexes.

## 5. Decision log

1. **Docs language is English.** The existing README and `docs/installation.md` were Indonesian.
   The sibling ecosystem and the target house style are English, so the full set was written in
   English. No source, test, or manifest changed.
2. **The skill lives per package.** Location: `.opencode/skills/markisaungu-laravel/`, named after
   the crate. The skill is a usage guide with six references, not a copy of the docs.
3. **The tier drift is documented, not smoothed over.** D-001 follows from two source filters that
   disagree. The docs describe the observed path and recommend `evaluate_tier` as the tier of
   record after an adjustment. No source change was made.
4. **The global idempotency key is documented as a trap.** The lookup filters by key alone; the
   docs require keys of the form `operation:member:{id}:source:{key}`. This is behavior at
   `0.1.1`, not a recommendation to change the package here.
5. **Expiry is documented with both limits.** The cap is final and the reference check is not
   unique. Both follow from the migration and the `expire` loop; the docs tell the caller to run
   one worker.
6. **No tag is invented.** The repository has no release tags, so the docs cite `79a2c18` and the
   crate version.
7. **Changelog drift is stated as a fact.** The `0.1.1` features (`adjust`, `deactivate_member`,
   `set_tier_active`, typed contact lookup) are documented from source and commit history because
   the changelog stops at `0.1.0`.
8. **`earn_bps` is documented as inert.** The field is validated and stored but nothing reads it
   at `0.1.1`; the docs do not promise automatic point multiplication.
9. **No claim about PostgreSQL or MySQL behavior was added beyond the code, the migration, and
   CI.** Only SQLite was executed locally.
10. **Docs and skill mirror each other by section, not by copy.** Each reference links to the
    canonical `docs/` page, so a future edit has one primary home per topic.

## Verification limits

- The behavior described comes from reading `src`, `tests`, `Cargo.toml`, `Cargo.lock`,
  `CHANGELOG.md`, `justfile`, and `.github/workflows/ci.yml`, plus the P-001 to P-005 probes.
- Only SQLite was exercised. PostgreSQL and MySQL are documented from the migration, the lock
  usage, and the CI matrix, not from a run.
- The documentation says nothing about performance or scale; no benchmark was run.
