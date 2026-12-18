# Parsun API (Rust)

Parsun API es el backend de la plataforma de gestión empresarial Parsun. Expone los contratos HTTP consumidos por la aplicación back-office y el portal de clientes, y es responsable de datos transaccionales, reglas de negocio, persistencia, autenticación, autorización y reportes.

Esta implementación es el port funcional de la API Spring original (`Parsun-Api`) sobre **Laravel for Rust 0.3 + PostgreSQL**. No usa JPA, Hibernate ni Spring.

## Módulos de negocio

| Área | Ruta en `src/features` | Responsabilidad |
| --- | --- | --- |
| Platform auth | `platform/auth` | Autenticación, JWT, refresh tokens, MFA, usuarios, roles, departamentos, preferencias y autorización |
| Platform company | `platform/company` | Empresa instalada, configuración, unidades y logos/PDF branding |
| Platform notifications | `platform/notifications` | Notificaciones de usuario y preferencias por módulo |
| Platform audit | `platform/audit` | Auditoría de eventos y filtros de consulta |
| Partners | `partners/customers`, `partners/suppliers` | Clientes (perfil, balance, crédito, acceso a almacenes) y proveedores |
| Catalog | `catalog/products`, `catalog/categories`, `catalog/price_types` | Productos, categorías, tipos de precio y catálogo comercial |
| Inventory | `inventory/warehouses` | Almacenes, stock, reservas, movimientos, ajustes, transferencias y reportes de inventario |
| Sales | `sales/invoices`, `sales/orders`, `sales/quotes` | Facturas (con devoluciones, notas de crédito/débito y reportes), pedidos y presupuestos |
| Procurement | `procurement/purchases` | Compras, devoluciones de compra, notas de compra y reportes de compras/inventario |
| Finance treasury | `finance/treasury` | Métodos de pago, pagos/cobros, cuentas por cobrar, cuentas por pagar y reportes financieros |
| Analytics | `analytics/dashboard` | Resumen del dashboard, ventas mensuales, ganancias, top productos/clientes y vencimientos |
| Portal | `portal` | Autenticación y operaciones del portal de clientes (facturas, pedidos, presupuestos, pagos, productos, notificaciones y perfil) |

## Arquitectura

El backend sigue Arquitectura Hexagonal con límites por módulo de negocio:

- `domain`: entidades, value objects, servicios de dominio, eventos y puertos de repositorio.
- `application`: casos de uso, DTOs, mappers, validaciones, puertos de entrada/salida y listeners locales.
- `infrastructure`: controladores REST, rutas del módulo, middleware de permisos, persistencia, archivos, integraciones y generadores de PDF/XLSX.
- `shared`: tipos transversales usados por más de un contexto (`PageResponse`, reportes PDF/XLSX, i18n, seguridad/JWT).

Reglas del proyecto:

- Las rutas viven dentro de cada módulo en `src/features/<module>/**/infrastructure/web/routes.rs`; la composición central está en `src/features/routes.rs` y `src/app.rs`.
- Los controladores solo orquestan: reciben la petición, invocan un caso de uso/servicio de aplicación y construyen la respuesta HTTP. No contienen SQL ni reglas de negocio.
- Los permisos se declaran por módulo en `infrastructure/web/permissions.rs` y se aplican con el middleware propio del módulo en `infrastructure/web/permission_middleware.rs`.
- Los eventos y listeners pertenecen a su módulo; no existen carpetas raíz `src/events`, `src/listeners` ni `src/models`.
- La aplicación es un único despliegue API y una única base PostgreSQL. Los límites de módulo no implican microservicios separados.

## Stack de ejecución

| Aspecto | Tecnología |
| --- | --- |
| Lenguaje y framework | Rust 2024, Laravel for Rust 0.3 (`database-postgres`) |
| Build | Cargo |
| Base de datos | PostgreSQL 16 |
| Seguridad | JWT HS256 (`jsonwebtoken`), guards y permisos propios |
| Reportes | PDF/XLSX propios (`src/shared/infrastructure/report`) |
| Pruebas | `#[laravel::test]` + PostgreSQL |
| Runtime local | Docker Compose (`parsun-api-rust` + `parsun-rust-postgres`) |

## Runtime local

Requisitos: Docker con Compose y Git.

```bash
docker compose up -d --build
```

La API queda disponible en `http://localhost:8082` (el contenedor escucha en `8080`):

```bash
curl http://localhost:8082/up
curl http://localhost:8082/actuator/health
curl http://localhost:8082/api/version
```

Servicios:

- `api` / contenedor `parsun-api-rust`: `Dockerfile.dev`, hot reload con `cargo watch -x run`, puerto host `8082`.
- `postgres` / contenedor `parsun-rust-postgres`: PostgreSQL 16, base `parsun`, puerto host `5433`.

El contenedor de la API se conecta a la red externa `parsun-api_parsun-network` con alias `parsun-api-rust`, usada por los frontends (app y portal).

## Base de datos y migraciones

- Motor: PostgreSQL 16 (`DATABASE_URL` inyectada por Docker Compose).
- Migraciones Rust en `database/migrations`, forward-only, agrupadas por módulo principal con fecha `2026_12_18_*`:
  - `create_platform`
  - `create_catalog`
  - `create_partners`
  - `create_inventory`
  - `create_sales`
  - `create_finance`
  - `create_procurement`
- Las migraciones crean el esquema final desde cero con `create(...)`: tablas, columnas, constraints, foreign keys e índices viven dentro de la definición de cada tabla, sin migraciones posteriores de `alter`/`drop`.
- Seeders nativos en `database/seeders`:
  - `SEED_DATASET=default`: datos base de todos los módulos (`base`).
  - `SEED_DATASET=valery`: dataset de importación Valery (`valery`), incluyendo facturas con numeración de la app (`INV-{año}-{secuencia:05}`) y secuencias actualizadas.

Comandos:

```bash
# Aplicar migraciones pendientes
docker compose exec api cargo run -- migrate

# Ver estado de migraciones
docker compose exec api cargo run -- migrate:status

# Recrear base desde cero y sembrar (acción destructiva, solo local)
docker compose stop api
docker compose run --rm --no-deps api cargo run -- migrate:fresh --seed --force
docker compose up -d api

# Igual, usando el dataset Valery
docker compose stop api
docker compose run --rm --no-deps -e SEED_DATASET=valery api cargo run -- migrate:fresh --seed --force
docker compose up -d api
```

## Permisos

La autorización usa un código por operación:

```text
MODULE_ACTION
```

Ejemplos:

```text
CATALOG_PRODUCTS_DELETE
FINANCE_TREASURY_RECEIVABLES_PAY_DIRECT
COMPANY_EDIT
```

- Cada módulo declara sus códigos y metadatos en `infrastructure/web/permissions.rs`.
- Cada módulo aplica sus rutas protegidas con su `PermissionMiddleware` en `infrastructure/web/permission_middleware.rs`.
- El middleware genérico de `platform/auth/authorization` valida el permiso contra el rol del usuario (`auth_roles` / `auth_role_permissions`).
- `GET /api/permissions/catalog` expone el catálogo de códigos (171 códigos en el estado actual).
- `GET /api/auth/access` devuelve los permisos del usuario autenticado (`permissions: string[]`).
- El JWT contiene identidad (`sub`, `email`, `type`, `role`); los permisos se resuelven desde la base en cada petición.
- Los usuarios del portal usan tokens `PORTAL_CUSTOMER` y reglas de ownership propias del módulo `portal`.

## Autenticación

Endpoints principales:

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

Variables relevantes: `JWT_SECRET`, `JWT_ACCESS_TOKEN_EXPIRATION`, `JWT_REFRESH_TOKEN_EXPIRATION`. Para producción configure un `JWT_SECRET` real y no use los valores por defecto de desarrollo.

## Verificación

Comandos de calidad:

```bash
# Chequeo completo de compilación (lib + tests)
docker compose exec api cargo check --all-targets

# Formateo
cargo fmt --all

# Tests (por binario de feature)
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

# Tests en Docker aislado (PostgreSQL efímero)
docker compose -f docker-compose.test.yml run --rm api-test
```

Documentación técnica existente:

- [Testing](docs/TESTING.md)
- [Estado de migración](docs/MIGRATION-STATUS.md)
- [Handoff frontend/API](docs/FRONTEND-API-HANDOFF.md)
- [Análisis de migración Spring → Rust](docs/RUST-ANYTHING-ANALYSIS.md)

## Troubleshooting

### El contenedor de la API no refleja cambios

El desarrollo usa `cargo watch -x run` y el volumen `cargo_target:/app/target`. Si un cambio de módulo o migración deja el proceso en un estado inconsistente:

```bash
docker compose restart api
docker compose logs -f api
```

Si el problema es de compilación/artefactos, fuerce recreación del contenedor:

```bash
docker compose up -d --build --force-recreate api
```

### Puerto o conexión a PostgreSQL

- La API espera PostgreSQL en el servicio `postgres` dentro de Docker (`postgres://parsun:parsun@postgres:5432/parsun` en local).
- Desde el host, PostgreSQL está en `127.0.0.1:5433`.
- La API en el host está en `http://127.0.0.1:8082`.

### Reset de base local

Solo para entornos locales/descartables, use `migrate:fresh --seed --force` dentro del contenedor (`docker compose stop api` antes de ejecutarlo). No ejecutar en producción.
