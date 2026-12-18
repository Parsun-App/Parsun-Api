# Parsun API (Rust)

Parsun API is the backend for the Parsun business management platform. It exposes the HTTP contracts consumed by the back-office application and the customer portal, and owns transactional data, business rules, persistence, authentication, authorization and reporting.

This implementation is the functional port of the original Spring API (`Parsun-Api`) to **Laravel for Rust 0.3 + PostgreSQL**. It does not use JPA, Hibernate or Spring.

## Business modules

| Area | Path under `src/features` | Responsibility |
| --- | --- | --- |
| Platform auth | `platform/auth` | Authentication, JWT, refresh tokens, MFA, users, roles, departments, preferences and authorization |
| Platform company | `platform/company` | Installation company settings, units and logo/PDF branding |
| Platform notifications | `platform/notifications` | User notifications and per-module preferences |
| Platform audit | `platform/audit` | Audit trail events and query filters |
| Partners | `partners/customers`, `partners/suppliers` | Customers (profile, balance, credit, warehouse access) and suppliers |
| Catalog | `catalog/products`, `catalog/categories`, `catalog/price_types` | Products, categories, price types and commercial catalog reporting |
| Inventory | `inventory/warehouses` | Warehouses, stock, reservations, movements, adjustments, transfers and inventory reporting |
| Sales | `sales/invoices`, `sales/orders`, `sales/quotes` | Invoices (with returns, credit/debit notes and reports), orders and quotes |
| Procurement | `procurement/purchases` | Purchases, purchase returns, purchase notes and purchase/inventory reporting |
| Finance treasury | `finance/treasury` | Payment methods, payments/collections, receivables, payables and finance reporting |
| Analytics | `analytics/dashboard` | Dashboard summary, monthly sales, profit, top products/customers and due schedules |
| Portal | `portal` | Customer portal authentication and operations (invoices, orders, quotes, payments, products, notifications and profile) |

## Architecture

The backend follows Hexagonal Architecture with boundaries per business module:

- `domain`: entities, value objects, domain services, events and repository ports.
- `application`: use cases, DTOs, mappers, validation, input/output ports and module-local listeners.
- `infrastructure`: REST controllers, module routes, permission middleware, persistence, storage, integrations and PDF/XLSX generators.
- `shared`: cross-cutting types used by more than one bounded context (`PageResponse`, PDF/XLSX reports, i18n, JWT/security).

Project rules:

- Routes live inside each module at `src/features/<module>/**/infrastructure/web/routes.rs`; central composition is in `src/features/routes.rs` and `src/app.rs`.
- Controllers only orchestrate: they receive the request, invoke a use case/application service and build the HTTP response. They contain no SQL or business rules.
- Permissions are declared per module in `infrastructure/web/permissions.rs` and enforced by the module's own middleware in `infrastructure/web/permission_middleware.rs`.
- Events and listeners belong to their module; there are no root-level `src/events`, `src/listeners` or `src/models` folders.
- The application is a single API deployment with a single PostgreSQL database. Module boundaries do not imply separate microservices.

## Runtime stack

| Concern | Technology |
| --- | --- |
| Language and framework | Rust 2024, Laravel for Rust 0.3 (`database-postgres`) |
| Build | Cargo |
| Database | PostgreSQL 16 |
| Security | JWT HS256 (`jsonwebtoken`), custom guards and permissions |
| File storage | `laravel::storage` disk `uploads` (local or S3-compatible MinIO) |
| Reporting | Custom PDF/XLSX (`src/shared/infrastructure/report`) |
| Testing | `#[laravel::test]` + PostgreSQL |
| Local runtime | Docker Compose (`parsun-api-rust` + `parsun-rust-postgres` + `parsun-rust-minio`) |

## Local runtime

Prerequisites: Docker with Compose and Git.

```bash
docker compose up -d --build
```

The API is available at `http://localhost:8082` (the container listens on `8080`):

```bash
curl http://localhost:8082/up
curl http://localhost:8082/actuator/health
curl http://localhost:8082/api/version
```

Services:

- `api` / container `parsun-api-rust`: `Dockerfile.dev`, hot reload with `cargo watch -x run`, host port `8082`.
- `postgres` / container `parsun-rust-postgres`: PostgreSQL 16, database `parsun`, host port `5433`.
- `minio` / container `parsun-rust-minio`: MinIO image built by `Dockerfile.minio`, host ports `9002` (S3 API) and `9003` (console), volume `minio_data`.
- `minio-init` / container `parsun-rust-minio-init`: one-shot job that creates the `parsun-files` bucket before the API starts.

## File storage

Uploads use the `uploads` disk configured in `src/config/filesystems.rs` and accessed through `src/shared/infrastructure/storage.rs`. The configuration follows the same storage variables as the Spring API:

| Variable | Purpose | Compose default |
| --- | --- | --- |
| `STORAGE_TYPE` | `local` or `s3` (MinIO/S3-compatible) | `s3` |
| `STORAGE_LOCAL_PATH` | Local disk root when `STORAGE_TYPE=local` | `./uploads` |
| `STORAGE_S3_ENDPOINT` | S3 API endpoint | `http://minio:9000` |
| `STORAGE_S3_ACCESS_KEY` / `STORAGE_S3_SECRET_KEY` | S3 credentials | `minioadmin` / `minioadmin` |
| `STORAGE_S3_BUCKET` | Bucket name | `parsun-files` |
| `STORAGE_S3_REGION` | S3 region | `us-east-1` |

Files are stored under `products/`, `company/`, `users/` and other prefixed paths. `GET /api/files/{*path}` serves product files publicly (needed by portal `<img>` elements) and requires `CATALOG_PRODUCTS_VIEW_DETAIL` for any other prefix; `users/` and `company/` paths always return `404` because those identity assets are served by their dedicated authenticated endpoints.

The API container connects to the external network `parsun-api_parsun-network` with alias `parsun-api-rust`, used by the frontends (app and portal).

## Database and migrations

- Engine: PostgreSQL 16 (`DATABASE_URL` injected by Docker Compose).
- Forward-only Rust migrations in `database/migrations`, grouped by main module with date `2026_12_18_*`:
  - `create_platform`
  - `create_catalog`
  - `create_partners`
  - `create_inventory`
  - `create_sales`
  - `create_finance`
  - `create_procurement`
- Migrations create the final schema from scratch with `create(...)`: tables, columns, constraints, foreign keys and indexes live inside each table definition, with no later `alter`/`drop` migrations.
- Native seeders in `database/seeders`:
  - `SEED_DATASET=default`: base data across all modules (`base`).
  - `SEED_DATASET=valery`: Valery import dataset (`valery`), including invoices with app numbering (`INV-{year}-{sequence:05}`) and updated sequences.

Commands:

```bash
# Run pending migrations
docker compose exec api cargo run -- migrate

# Show migration status
docker compose exec api cargo run -- migrate:status

# Recreate the database from scratch and seed (destructive, local only)
docker compose stop api
docker compose run --rm --no-deps api cargo run -- migrate:fresh --seed --force
docker compose up -d api

# Same, using the Valery dataset
docker compose stop api
docker compose run --rm --no-deps -e SEED_DATASET=valery api cargo run -- migrate:fresh --seed --force
docker compose up -d api
```

## Permissions

Authorization uses one permission code per operation:

```text
MODULE_ACTION
```

Examples:

```text
CATALOG_PRODUCTS_DELETE
FINANCE_TREASURY_RECEIVABLES_PAY_DIRECT
COMPANY_EDIT
```

- Each module declares its codes and metadata in `infrastructure/web/permissions.rs`.
- Each module protects its routes with its `PermissionMiddleware` in `infrastructure/web/permission_middleware.rs`.
- The generic middleware in `platform/auth/authorization` validates the permission against the user's role (`auth_roles` / `auth_role_permissions`).
- `GET /api/permissions/catalog` exposes the code catalog (171 codes in the current state).
- `GET /api/auth/access` returns the authenticated user's permissions (`permissions: string[]`).
- The JWT contains identity claims (`sub`, `email`, `type`, `role`); permissions are resolved from the database on every request.
- Portal users use `PORTAL_CUSTOMER` tokens and ownership rules specific to the `portal` module.

## Authentication

Main endpoints:

```text
POST /api/auth/login
POST /api/auth/refresh
POST /api/auth/logout
GET  /api/auth/profile
GET  /api/auth/access
POST /api/portal/auth/login
POST /api/portal/auth/refresh
POST /api/portal/auth/logout
```

Relevant variables: `JWT_SECRET`, `JWT_ACCESS_TOKEN_EXPIRATION`, `JWT_REFRESH_TOKEN_EXPIRATION`. For production, configure a real `JWT_SECRET` and do not use the development defaults.

## Verification

Quality commands:

```bash
# Full compilation check (lib + tests)
docker compose exec api cargo check --all-targets

# Formatting
cargo fmt --all

# Tests (by feature binary)
docker compose exec api cargo test --test platform -- --test-threads=1
docker compose exec api cargo test --test sales -- --test-threads=1
docker compose exec api cargo test --test catalog -- --test-threads=1
docker compose exec api cargo test --test inventory -- --test-threads=1
docker compose exec api cargo test --test procurement -- --test-threads=1
docker compose exec api cargo test --test partners -- --test-threads=1
docker compose exec api cargo test --test finance -- --test-threads=1
docker compose exec api cargo test --test portal -- --test-threads=1
docker compose exec api cargo test --test analytics -- --test-threads=1
docker compose exec api cargo test --test architecture -- --test-threads=1

# Tests in isolated Docker (ephemeral PostgreSQL)
docker compose -f docker-compose.test.yml run --rm api-test
```

Existing technical documentation:

- [Testing](docs/TESTING.md)
- [Migration status](docs/MIGRATION-STATUS.md)
- [Frontend/API handoff](docs/FRONTEND-API-HANDOFF.md)
- [Spring → Rust migration analysis](docs/RUST-ANYTHING-ANALYSIS.md)

## Troubleshooting

### The API container does not reflect changes

Development uses `cargo watch -x run` and the `cargo_target:/app/target` volume. If a module or migration change leaves the process in an inconsistent state:

```bash
docker compose restart api
docker compose logs -f api
```

If the problem is with compilation/artifacts, force the container to recreate:

```bash
docker compose up -d --build --force-recreate api
```

### Port or PostgreSQL connection

- The API expects PostgreSQL at the `postgres` service inside Docker (`postgres://parsun:parsun@postgres:5432/parsun` locally).
- From the host, PostgreSQL is at `127.0.0.1:5433`.
- The API on the host is at `http://127.0.0.1:8082`.

### Local database reset

For local/disposable environments only, use `migrate:fresh --seed --force` inside the container (`docker compose stop api` before running it). Do not run it in production.
