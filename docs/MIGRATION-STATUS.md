# Parsun API Rust migration status

Workspace de prueba (sin commits) para migrar `Parsun-Api` (Spring Boot + MySQL) a Laravel Rust 0.3 + PostgreSQL, usando `rust-anything` como metodología de verificación.

## Stack

- Laravel Rust 0.3 (`laravel-rust`, feature `database-postgres`).
- PostgreSQL 16 (`docker-compose.yml`, puerto host `5433`).
- API Rust en Docker `parsun-api-rust` (host `8082`, red `parsun-api_parsun-network`).
- JWT HS256 con `JWT_SECRET` compatible con los claims de Spring.
- 28 migraciones Flyway convertidas a PostgreSQL + 1 migración de seed inicial.

## Estado de módulos

| Módulo | Endpoints | Estado |
| --- | --- | --- |
| Health | `GET /up`, `GET /actuator/health`, `GET /api/version` | Migrado |
| Auth | `POST /api/auth/login`, `POST /api/auth/refresh`, `POST /api/auth/logout`, `GET /api/auth/profile`, `GET /api/auth/access` | Migrado (slice) |
| Catalog / Categories | `GET/POST /api/categories`, `GET/PUT/DELETE /api/categories/{id}` | Migrado completo |
| Catalog / Price types | `GET/POST /api/price-types`, `GET/PUT/DELETE /api/price-types/{id}` | Migrado completo |
| Company | `GET /api/company`, `GET /api/company/settings` | Migrado (lectura) |
| Resto del API (≈ 270 endpoints) | customers, products, warehouse, orders, quotes, invoices, returns, credit/debit notes, payments, payables, receivables, purchases, reports, PDF, notifications, audit, users/roles/departments, MFA, portal | Pendiente |

## Esquema

Todas las tablas de las 28 migraciones Flyway están creadas en PostgreSQL (`85` tablas).
Los identificadores `BINARY(16)` de MySQL se migraron a `UUID` nativo de PostgreSQL.
Los booleans `tinyint(1)` pasaron a `BOOLEAN`, `json` a `JSONB`, y los índices/FKs se regeneraron.

## Datos de prueba sembrados

- Compañía: `92000000-0000-0000-0000-000000000001` (Parsun Demo, C.A.).
- Roles: `System administrator` (`SYSTEM_ADMIN`) y `Operator` (`OPERATOR`).
- Departamentos: `Administration`, `Sales`.
- Usuarios:
  - `gabriel@gmail.com` / `49510561Gabriel.` (SUPER_ADMIN)
  - `admin@gmail.com` (SUPER_ADMIN)
  - `operator@parsun.local` (OPERATOR)
- Categorías: Alimentos, Bebidas.

## Verificación con rust-anything

- `rust-anything doctor` ejecutado (entorno OK).
- `rust-anything analyze .` ejecutado sobre `Parsun-Api`: 1503 archivos fuente, 627 tests, 815 unidades (372 ready / 95 caution / 348 blocked). Salida en `docs/RUST-ANYTHING-ANALYSIS.md`.
- Próximo paso recomendado: `rust-anything app capture` contra el API Spring (localhost:8080) para grabar casos reales y luego replay contra el API Rust.

## Cómo continuar un módulo

1. Leer controlador + use case + entidad + DTOs del módulo en `Parsun-Api`.
2. Crear `src/http/handlers/<modulo>.rs` (patrón de `categories.rs` / `price_types.rs`).
3. Registrar rutas protegidas en `src/routes/api.rs` dentro del grupo `Authenticate::via::<JwtGuard>()`.
4. Verificar con `cargo check` y probar con curl contra Postgres.
5. Grabar/reproducir con `rust-anything` y añadir tests en `tests/`.
