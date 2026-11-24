# Architecture: Website Backend

Status: proposed · Applies to: `website/backend` · Supersedes: none (see `Plan1.md` for the
original scope, `roadmap.md` for the product direction).

## 1. Purpose

This document defines the internal architecture of the Halite II website backend and the rules
that keep it testable as it grows. The backend is currently a prototype whose handlers log
requests and return fixture data. The next milestones — real sessions, bot uploads, a game
catalog, persistence — will add logic that must not become entangled with HTTP, filesystem, or
database concerns.

The guiding constraint:

> **The core is pure. The shell owns every effect.**

We use "functional core, imperative shell" (a.k.a. SANS-IO) in a pragmatic form:

- **Core** = pure functions, data types, and pure state machines. Given the same inputs, they
  return the same outputs. They never read the clock, generate randomness, touch the filesystem,
  or log.
- **Shell** = adapters and HTTP handlers. They extract input, call the core, perform effects
  (IO, time, randomness, logging), and map results to responses.
- **Ports** = traits describing the effects the shell needs.
- **Adapters** = concrete implementations of ports (filesystem, in-memory, later Postgres).

Effects are *inputs and outputs of the shell*, never ambient dependencies of the core.

## 2. Principles

1. **Dependency rule.** `core` depends on nothing. `shell` depends on `core`. Nothing depends on
   `http` except `main`. The compiler enforces the first rule; review enforces the rest.
2. **No ambient state in core.** Time, randomness, identity, and configuration are passed in as
   values (`Timestamp`, `Token`, `Email`, `UploadPolicy`). No `SystemTime::now`,
   `Uuid::new_v4`, `std::env`, or `std::fs` in core.
3. **Synchronous core.** Core contains no `async`. Async is a property of effects; keeping core
   sync makes its tests trivial and prevents runtime coupling.
4. **Domain errors are values.** Core returns typed errors (`EmailError`, `UploadError`). Only
   the shell knows about `StatusCode`.
5. **Serialization at the edge.** Wire types (serde DTOs) live in the shell and are mapped from
   core types. The JSON contract in `website/frontend/src/api.ts` is frozen independently of
   internal types.
6. **Ports only at IO boundaries.** Do not introduce a trait for every function. Introduce a
   port when there is an effect to fake: catalog listing, session persistence, bot storage,
   email delivery.
7. **One composition root.** `main.rs` is the only place that selects concrete adapters and
   reads configuration. Handlers receive already-constructed dependencies.
8. **Preserve behavior during refactors.** Extraction steps must not change the HTTP contract.
   Intentional behavior changes are called out explicitly and made in separate commits.

## 3. Target layout

We already have a Cargo workspace (`Cargo.toml`, `resolver = "3"`). Add a second member.

```
website/
  core/                          # crate: halite-core   (zero dependencies)
    Cargo.toml
    src/lib.rs                   # #![forbid(unsafe_code)]
    src/auth.rs                  # Email, EmailError
    src/session.rs               # Sessions state machine, Token, Timestamp
    src/starterkit.rs            # DirEntry, StarterKit, visible(), display_language()
    src/bot.rs                   # UploadPolicy, UploadMeta, UploadError, check_upload()
    src/game.rs                  # GameSummary, GameReplay, GameId
  backend/                       # crate: halite-backend (imperative shell)
    Cargo.toml
    src/main.rs                  # composition root: config -> adapters -> router -> serve
    src/app.rs                   # Deps, router(), AuthUser extractor
    src/ports.rs                 # trait definitions (effectful signatures)
    src/dto.rs                   # serde request/response types + From<core::…>
    src/http/
      mod.rs
      auth.rs                    # thin handlers
      starterkits.rs
      bots.rs
      games.rs
      error.rs                   # ApiError + domain-error mapping
    src/adapters/
      mod.rs
      fs_catalog.rs              # FsStarterKitCatalog
      memory_sessions.rs         # MemorySessionStore (wraps RwLock<core::Sessions>)
      fixtures.rs                # FixtureGameCatalog, FixtureBotRepository
      clock.rs                   # SystemClock
      tokens.rs                  # UuidTokenSource
```

### Workspace wiring

```toml
# Cargo.toml (workspace)
[workspace]
resolver = "3"
members = ["website/backend", "website/core"]
```

```toml
# website/core/Cargo.toml
[package]
name = "halite-core"
version = "0.1.0"
edition = "2021"

[dependencies]          # intentionally empty — the compiler enforces purity
```

```toml
# website/backend/Cargo.toml
[dependencies]
halite-core = { path = "../core" }
# existing: axum, axum-extra, tokio, tower, tower-http, tracing, tracing-subscriber, serde, uuid
async-trait = "0.1"     # dyn-compatible async ports
```

If zero dependencies proves too strict, the only acceptable additions to `core` are `serde`
(for newtypes) and `thiserror` (for errors). Prefer hand-written `Display`/`Error` impls; they
are a few lines and preserve the compiler-enforced rule.

## 4. Dependency rules

| Module | May depend on | Must not depend on |
|---|---|---|
| `core` | `std` (pure parts only) | `axum`, `tokio`, `tower`, `uuid`, `tracing`, `serde`, `std::fs`, `std::env`, `SystemTime`, `Instant` |
| `ports` | `core` | `http`, `adapters`, `axum` (ideally), concrete adapters |
| `adapters` | `core`, `ports`, std/tokio/fs | `http` |
| `http` | `core`, `ports`, `dto` | `adapters`, concrete IO |
| `dto` | `core`, `serde` | `adapters`, `http` |
| `app` | `ports`, `http`, `dto` | `adapters` |
| `main` | everything | — |

Consequences:

- A handler cannot reach the filesystem; it can only ask a port.
- An adapter cannot know about cookies or status codes; it only implements a port.
- The core cannot know that HTTP exists.

## 5. Core

### 5.1 `auth.rs`

```rust
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Email(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmailError {
    Empty,
    MissingAtSign,
}

impl Email {
    /// Trims surrounding whitespace and enforces the current (deliberately weak) rule.
    /// Case normalization is a product decision; see §12.
    pub fn parse(raw: &str) -> Result<Self, EmailError>;

    pub fn as_str(&self) -> &str;
}
```

The `Email` newtype prevents mixing emails with session tokens or arbitrary strings at
compile time. It is the only place the login rule exists.

### 5.2 `session.rs`

A pure state machine. The shell supplies time and tokens; the core decides validity.

```rust
pub type Timestamp = u64; // milliseconds since the Unix epoch, monotonic not required

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Token(String);

#[derive(Debug, Clone)]
struct Entry {
    email: Email,
    expires_at: Option<Timestamp>,
}

#[derive(Debug, Default)]
pub struct Sessions {
    by_token: std::collections::HashMap<Token, Entry>,
}

impl Sessions {
    /// Inserts a session. `ttl = None` preserves today's "sessions never expire" behavior.
    pub fn login(&mut self, token: Token, email: Email, now: Timestamp, ttl: Option<Duration>);

    /// Returns the email for a valid, unexpired token.
    pub fn lookup(&self, token: &Token, now: Timestamp) -> Option<&Email>;

    pub fn logout(&mut self, token: &Token) -> bool;

    /// Evicts expired entries; returns how many were removed.
    pub fn purge_expired(&mut self, now: Timestamp) -> usize;
}
```

Notes:

- Expiry is evaluated against the `now` argument, never a clock read. Tests need no sleeping.
- `lookup` takes `&self` so the adapter can use a read lock. Expired entries are invisible to
  `lookup` and reclaimed by `purge_expired` (called from the adapter on login).
- Session storage remains in-process memory for now; a restart still drops sessions, exactly as
  today. The port makes a persistent adapter a drop-in later.

### 5.3 `starterkit.rs`

```rust
pub struct DirEntry {
    pub name: String,
    pub is_dir: bool,
}

pub struct StarterKit {
    pub name: String,
    pub language: String,
}

/// Filters, names, and sorts. Deterministic output order is part of the contract.
pub fn visible(entries: impl IntoIterator<Item = DirEntry>) -> Vec<StarterKit>;

/// "Python3" -> "Python 3", "CSharp" -> "C#", "ML-StarterBot-Python" -> "Python 3 (ML)".
pub fn display_language(directory: &str) -> String;
```

The visibility rule (`is_dir`, no dot-prefixed names, exclude `README.MD` and
`starterkitdocs`) moves here from the route handler. Download URLs are presentation concerns
and stay in the DTO.

### 5.4 `bot.rs`

```rust
pub struct UploadPolicy {
    pub max_bytes: Option<usize>,          // None = unlimited (current behavior)
    pub allowed_extensions: Option<&'static [&'static str]>,
}

pub struct UploadMeta<'a> {
    pub field: &'a str,
    pub file_name: Option<&'a str>,
    pub size: usize,
}

pub enum UploadError {
    MissingBotField,
    TooLarge { size: usize, max: usize },
    DisallowedExtension { extension: String },
}

pub fn check_upload(policy: &UploadPolicy, meta: &UploadMeta<'_>) -> Result<(), UploadError>;
```

Today the handler accepts any size and type. The policy starts permissive so extraction is
behavior-preserving; tightening limits is a separate decision (§12).

### 5.5 `game.rs`

Plain value types (`GameId`, `GameSummary`, `GameReplay`). Fixture *data* is not core: it is an
adapter (`FixtureGameCatalog`) so real persistence can replace it without touching handlers.

## 6. Shell

### 6.1 Composition root (`main.rs`)

Responsibilities, in order:

1. Initialize tracing.
2. Read configuration (bind address, directories). The current `resolve_directory` cwd probing
   stays here; it is shell logic and may be unit-tested as a plain function.
3. Construct adapters: `FsStarterKitCatalog`, `MemorySessionStore { clock, tokens, ttl }`,
   fixture repositories.
4. Build `Deps` and the router.
5. Serve.

`main.rs` must not contain request logic.

### 6.2 State (`app.rs`)

```rust
#[derive(Clone)]
pub struct Deps {
    pub starter_kits: Arc<dyn StarterKitCatalog>,
    pub sessions: Arc<dyn SessionStore>,
    pub games: Arc<dyn GameCatalog>,
    pub bots: Arc<dyn BotRepository>,
}
```

`Deps` holds constructed capabilities only. Concrete types never appear in handler signatures.
Renaming the current `AppState` to `Deps` is optional; consistency matters more than the name.

An `AuthUser` extractor (`FromRequestParts<Deps>`) resolves the session cookie through the
`SessionStore` and yields `Email` or `401`. This removes the repeated
`session_email(...).ok_or_else(...)` blocks in `auth::me`, `bots::upload`, and `bots::my_bots`.

### 6.3 Handler shape

Every handler has three phases:

```rust
pub async fn list(State(deps): State<Deps>) -> Result<Json<StarterKitsResponse>, ApiError> {
    // 1. extract + IO (shell)
    let entries = deps.starter_kits.entries().await.map_err(ApiError::from)?;

    // 2. decide (core, pure)
    let kits = core::starterkit::visible(entries);

    // 3. map + respond (shell)
    Ok(Json(StarterKitsResponse::from(kits)))
}
```

A handler should not contain domain rules, filesystem calls, `Uuid`, `SystemTime`, or
`StatusCode` literals. Target length: roughly 5–20 lines. If a handler grows beyond that, logic
belongs in core or in a port.

### 6.4 Ports

Ports live in the shell (`backend/src/ports.rs`) because their signatures are inherently
effectful. Async traits are used so adapters may be `Arc<dyn …>` and later async (database,
network).

```rust
#[async_trait::async_trait]
pub trait StarterKitCatalog: Send + Sync {
    async fn entries(&self) -> Result<Vec<DirEntry>, PortError>;
}

#[async_trait::async_trait]
pub trait SessionStore: Send + Sync {
    async fn login(&self, email: Email) -> Token;
    async fn lookup(&self, token: &Token) -> Option<Email>;
    async fn logout(&self, token: &Token) -> bool;
}

#[async_trait::async_trait]
pub trait GameCatalog: Send + Sync {
    async fn list(&self) -> Result<Vec<GameSummary>, PortError>;
    async fn get(&self, id: GameId) -> Result<Option<GameReplay>, PortError>;
}

#[async_trait::async_trait]
pub trait BotRepository: Send + Sync {
    async fn list_for(&self, email: &Email) -> Result<Vec<Bot>, PortError>;
}

pub trait Clock: Send + Sync { fn now(&self) -> Timestamp; }
pub trait TokenSource: Send + Sync { fn next(&self) -> Token; }

/// Opaque shell-side IO failure. Carries context for logs; never crosses into core.
pub struct PortError { /* message + source */ }
```

`Clock` and `TokenSource` are used by adapters, not by handlers, and therefore are not fields of
`Deps`. `SessionStore::login` mints the token internally via `TokenSource`, keeping entropy out
of handlers and core.

### 6.5 DTOs

`backend/src/dto.rs` owns the wire contract. It mirrors `website/frontend/src/api.ts` and uses
`#[serde(rename = …)]` where needed (`gamesPlayed`, `uploadDate`, `downloadUrl`, `mapWidth`,
`mapHeight`). DTOs may depend on core types, but core types never derive `Serialize`.

This prevents refactors of core from silently changing the API, and lets the API stay stable
while internals evolve.

### 6.6 Errors

```rust
pub struct ApiError {
    pub status: StatusCode,
    pub message: String,
}
```

- Core errors get `From` impls in `http/error.rs` and `?` in handlers.
- `PortError` maps to `500` and is logged with its source; the client sees a generic message.
- `StatusCode` literals appear only in `http/error.rs` and the router's fallback.
- No `expect`/`unwrap` on locks or IO in a request path. Lock poisoning becomes a logged `500`,
  not a panic.

| Core error | HTTP |
|---|---|
| `EmailError::{Empty, MissingAtSign}` | 400 |
| no valid session | 401 |
| `UploadError::MissingBotField` | 400 |
| `UploadError::TooLarge` | 413 |
| `UploadError::DisallowedExtension` | 400 |
| unknown game / starterkit | 404 |
| `PortError` | 500 |

## 7. Request lifecycle

```
HTTP request
  │
  ├─ tower-http layers (trace, body limit)
  ├─ axum extractors (CookieJar, Multipart, Json)      ── shell: parse
  ├─ AuthUser extractor ──► SessionStore port           ── shell: session lookup
  │
  ├─ handler
  │     ├─ port call (IO)                               ── shell: effects
  │     ├─ core function / state machine (pure)         ── core: decisions
  │     └─ DTO mapping                                  ── shell: serialization
  │
  └─ ApiError → JSON error body                         ── shell: HTTP mapping
```

The same shape applies to login (core validates the email, the adapter mints a token and stores
the session), uploads (shell reads bytes, core applies policy, a future port stores the file),
and games (adapter loads, core/DTO shape).

## 8. Effects inventory

| Effect | Owner | Injected as |
|---|---|---|
| Clock (`SystemTime`) | shell | `Clock` port → `SessionStore` adapter |
| Randomness (`Uuid`) | shell | `TokenSource` port → `SessionStore` adapter |
| Filesystem | shell | `StarterKitCatalog`, future `BotRepository` adapters |
| Network / DB | shell | future adapters |
| Logging (`tracing`) | shell | direct in handlers/adapters |
| Serialization | shell | `dto.rs` |
| Configuration / cwd | shell | `main.rs` |
| HTTP status mapping | shell | `http/error.rs` |
| Validation / naming / expiry / sorting | **core** | pure functions |

## 9. Testing

### Core

Plain `#[test]`, no runtime, no filesystem, no clock:

- `Email::parse`: trimming, empty, missing `@`, Unicode content (no panic).
- `visible`: hidden dirs, non-dirs, excluded names, deterministic sort, language labels.
- `Sessions`: login/lookup/logout; expiry boundary (`now == expires_at` is expired);
  `purge_expired` count; unknown token.
- `check_upload`: permissive default, size boundary, extension matching.
- `display_language`: the existing special cases plus trailing-digit splitting.

### Shell

Handler tests with `tower::ServiceExt::oneshot` against an app built from fake adapters:

```rust
let deps = Deps {
    starter_kits: Arc::new(FakeCatalog::new(vec![
        DirEntry { name: "Python3".into(), is_dir: true },
        DirEntry { name: ".git".into(), is_dir: true },
    ])),
    sessions: Arc::new(MemorySessionStore::with(FakeClock(0), SeqTokens)),
    ..fixtures()
};
let response = app(deps).oneshot(Request::get("/api/starterkits").body(Body::empty())?).await?;
// assert status + JSON
```

Add dev-dependencies: `tower = { version = "0.5", features = ["util"] }`,
`http-body-util = "0.1"`, `serde_json = "1"`, `tokio` test macros.

Tests must not require a real `frontend/dist`, a real `airesources`, a bound port, or the
network.

## 10. Enforcement

1. **Compiler.** `halite-core` has an empty `[dependencies]`. Importing `axum`, `tokio`,
   `uuid`, or `tracing` is a build error. Add `#![forbid(unsafe_code)]`.
2. **Grep gate** (CI or `mise` task) over `website/core/src`:

   ```sh
   ! grep -rnE '\b(async|tokio|axum|tower|uuid|tracing|serde|std::fs|std::env|SystemTime|Instant)\b' website/core/src
   ```

   If an exception from §3 is approved (`serde` or `thiserror` only), remove just that token from
   the pattern and record the exception here.

3. **Clippy (optional, scoped caveat).** `disallowed_methods` in `clippy.toml` applies
   workspace-wide, so it would flag legitimate shell code. Prefer the grep gate unless clippy
   config can be scoped reliably; document whichever is chosen.
4. **Review checklist.**
   - Does this handler only extract → call → map?
   - Is any decision reproducible without IO? Then it belongs in core.
   - Is a new effect introduced? Then it needs a port and a fake.
   - Did the wire format change? Check `frontend/src/api.ts` and the DTO.

## 11. Current state (baseline for the migration)

| Area | Today | Target |
|---|---|---|
| Boundary | none; all logic in `src/routes/*` and `src/session.rs` | `halite-core` + thin `src/http/*` |
| Email rule | `routes/auth.rs:31-37` | `core::auth::Email::parse` |
| Session store | `session.rs:6` = `Arc<RwLock<HashMap<String,String>>>`; token minted inside; `.expect` on poisoning | `core::Sessions` + `MemorySessionStore` with `Clock`, `TokenSource`, no panics |
| Session lookup | `routes/mod.rs:49-52`, repeated in three handlers | `AuthUser` extractor over `SessionStore` |
| Starterkit policy | `routes/starterkits.rs:43,76` | `core::starterkit::{visible, display_language}` |
| Starterkit IO | `tokio::fs::read_dir` in handler (`starterkits.rs:25-52`) | `StarterKitCatalog` adapter |
| Upload policy | multipart loop in handler (`bots.rs:41-68`), no limits | `core::bot::check_upload` + future storage port |
| Fixtures | inline in handlers (`games.rs:27-57`, `bots.rs:82-91`) | fixture adapters behind ports |
| Errors | `ApiError` built inline with `StatusCode` everywhere | domain errors + `http/error.rs` mapping |
| Serialization | core structs derive `Serialize` in route modules | `dto.rs`, frozen against `api.ts` |
| Tests | none; no `[dev-dependencies]` | core unit tests + `oneshot` handler tests |
| Logging | mixed with logic in handlers | shell only |

Out of scope for this document: frontend architecture, game runner/tournament service, auth
cryptography, deployment.

## 12. Open decisions

These are product/security choices, not architecture. Record the decision here when made.

1. **Email validation.** Keep the current trim + `contains('@')` rule (behavior-preserving) until
   a real OTP flow lands. Decide on domain lowercasing and maximum length.
2. **Session TTL.** The state machine supports expiry; the initial adapter may pass `None` to
   preserve "never expires". Recommended: 30 days, refreshed on use.
3. **Upload limits.** Initial policy is permissive. Decide max size, allowed extensions, and
   whether compilation happens on upload or asynchronously.
4. **Download authorization.** `GET /api/starterkits/{name}/download` must validate `name`
   against the catalog (path traversal) before streaming a file.
5. **Persistence.** When sessions/bots move to Postgres, only adapters change; core and handlers
   stay put.

## 13. Migration plan

Each step is independently shippable and leaves the app working. Steps are behavior-preserving
unless the acceptance criteria say otherwise.

| Step | Change | Acceptance criteria |
|---|---|---|
| 0 | Land this document | Reviewed and agreed |
| 1 | Add `website/core`, workspace member, dependency; move `display_language` + `visible` + tests; handler delegates | `cargo test -p halite-core` green; `/api/starterkits` JSON shape and ordering unchanged |
| 2 | Add `Email` + `parse` + tests; use it in `login` | Same 400 message and status; core tests green |
| 3 | Add `core::Sessions` + tests; replace `session.rs` with `MemorySessionStore` using `Clock`/`TokenSource`; add `AuthUser` extractor | login/me/logout unchanged; poisoned lock yields 500; no `expect` in request path |
| 4 | Add `Deps` + ports + fake adapters; move fixtures behind `GameCatalog`/`BotRepository`; thin handlers | No handler imports `tokio::fs` or `uuid`; oneshot tests pass |
| 5 | Add `dto.rs` + `http/error.rs`; remove inline `ApiError` construction | `StatusCode` literals only in error module; contract unchanged |
| 6 | Add grep gate to `mise.toml`/CI; update this document's current-state section | Gate fails on a deliberate violation |
| 7 | Separate commit: restore SPA fallback (`index.html`) and drop the unused `ServeFile` import | Deep links work in the production build |

Definition of done:

- `halite-core` has zero dependencies, no `async`, no IO, no logging.
- Every handler follows extract → core → DTO and contains no domain rules.
- Every effect in the request path is behind a port with an in-memory fake.
- `cargo test` runs without network, filesystem fixtures, or a listening socket.
- `cargo check` is warning-free.
