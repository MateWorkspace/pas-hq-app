# PAS HQ App

The central backend for the PAS point-of-sale and inventory platform. One
installation aggregates many physical sites — outlets and warehouses — the products
they sell, the stock they hold, and the audits that explain how it moved. It owns
identity too: users, roles, permissions, and the credentials those users
authenticate with.

A Rust 2024 service on Axum, SQLx and PostgreSQL. One HTTP surface under `/v1` and
nothing else: no gRPC listener, no worker, no queue.

## What it does

- **Identity and access.** Username/password sign-in issuing an HS256 access and
  refresh token pair, plus long-lived API keys that resolve to the same claims.
  Roles hold permissions through a grant table; every administrative operation is
  authorized by a permission check against the caller's role.
- **Catalog.** Products, variant dimensions, the selectable values of each
  dimension, and SKUs — generated, never authored, and reconciled against a
  product's variant design by an explicit regeneration. A product carries two
  optional operational codes: an internal item code and a printed barcode.
- **Pictures.** A product's global gallery and a per-SKU gallery, ordered by
  position with the first entry as the cover. Objects live in S3 and are served
  through short-lived presigned URLs; deleting a product, deleting a SKU, or
  regenerating SKUs removes the objects as well as the rows.
- **Pricing.** One price row per SKU and currency, optionally scoped to a location.
  A `NULL` location is the global price; lookups fall back from the outlet
  override to the global row.
- **Inventory.** Current stock per site and SKU, plus an append-only movement
  ledger. Movements survive the deletion of the SKU or location they refer to.
- **Sites.** Locations with a kind of `store` or `warehouse`.
- **Avatars.** User pictures in S3, stored privately and served through
  short-lived presigned URLs.

## Quick start

You need Rust (2024 edition), a PostgreSQL server, and — only for avatars — an S3
bucket. The app confirms the bucket at startup and creates it when it is missing
(`PASHQ_S3_BUCKET`), so a deployment only has to supply reachable credentials.

The PostgreSQL database itself is created manually by default. Set
`PASHQ_POSTGRES_CREATE_DATABASE=true` to have the app create it at startup instead;
the role then needs `CREATEDB`. It stays off by default so a typo in
`PASHQ_POSTGRES_DATABASE` cannot silently become a new, empty database.

```sh
cp .env.example .env          # fill in the required secrets
cargo run
```

The binary applies pending migrations and seeds on startup, then binds
`PASHQ_HTTP_ADDR` (default `0.0.0.0:8080`). `GET /v1/version` is public and answers
with the build name and version.

With Docker:

```sh
cp .env.example .env
docker compose up -d --build
```

## Configuration

Every variable is read in exactly one place, `src/config/env.rs`, from `.env`
followed by the process environment, which wins. All use the `PASHQ_` prefix; see
`.env.example` for the authoritative list.

Object storage is optional and all-or-nothing: `PASHQ_S3_URI` decides whether
avatars and product pictures are enabled, and the API starts normally without it. Two endpoints are
required because they serve different readers —

| variable               | used for                                   |
| ---------------------- | ------------------------------------------ |
| `PASHQ_S3_URI`      | reads and writes, over the private network |
| `PASHQ_S3_BASE_URL_REPLACE` | signing the link a browser follows         |

A presigned URL cannot survive a path rewrite, so the gateway must strip
`PASHQ_S3_BASE_URL_REPLACE`'s path rather than the app omitting it. See `AGENTS.md`.

## Deployment

The binary reads `.env` from the working directory (optional) and then the process
environment. It applies migrations and seeds automatically — there is no separate
migrate step — binds the configured address, and exits zero on `SIGINT`/`SIGTERM`
after draining, non-zero on any failure.

Build a release binary with `cargo build --release`. Do not bake `.env`,
`PASHQ_AUTH_ACCESS_SECRET`, or database credentials into an image; pass them at
runtime.

## Tests

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

No test needs a database or a running service: repositories are exercised through
their decorators and the router through stubs.

## Documentation

- `AGENTS.md` — the authoritative guide: schema, layer-by-layer conventions, error
  mapping, environment variables, and the rules a change must follow.
- `docs/erd/` — the ERD as modular DBML. Read it before changing persistence.
- `database/migrations/` and `database/seeds/` — schema and ordered static data,
  with separate version tables.
