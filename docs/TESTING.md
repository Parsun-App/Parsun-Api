# Testing

Los tests viven en `tests/` y replican exactamente la estructura de `src/`: mismos módulos, mismas capas (`domain`, `application`, `infrastructure`, `reporting`) y el mismo nombre de archivo que el archivo que prueban.

## Estructura

```text
src/features/catalog/categories/application/create/use_case/create_category_use_case.rs
tests/features/catalog/categories/application/create/use_case/create_category_use_case.rs
```

- Cada feature tiene su binario de test en `tests/features/<feature>.rs` (`tests/features/catalog.rs`, `tests/features/sales.rs`, ...), declarado en `Cargo.toml` con `[[test]]` y `path`. El archivo raíz declara sus hijos con `#[path = "<feature>/..."] mod ...;` para resolver la carpeta espejo.
- Cada `mod.rs` del espejo declara solo los submódulos que tienen tests.
- `tests/support/` es la única carpeta fuera del espejo: helpers de autenticación, fixtures, fakes y lectura de PDF/XLSX.
- Tipos de test por capa:
  - `domain`: `#[test]` o `#[tokio::test]`, sin base de datos.
  - `application`: casos de uso con fakes de puertos (`tests/support/fakes`) o integración con base si el caso de uso consulta con `db::query!`.
  - `infrastructure/web`: `#[laravel::test]` HTTP (401, 403/404, 400, happy path y estado persistido).
  - `infrastructure/persistence/adapters`: `#[laravel::test]` contra PostgreSQL.
  - `reporting`: contenido de PDF/XLSX con `support::pdf::pdf_text`.
  - `config`, `mappers`, `exceptions`: unitarios.

## Base de datos de pruebas

- `src/testing.rs` llama a `refresh_database()` y `seed_once(crate::seeders::testing)`.
- El seeder `testing` (`database/seeders/testing/mod.rs`) compone `default_data` (compañía, roles `SYSTEM_ADMIN`/`OPERATOR`, departamentos, usuarios y categorías base) y es el lugar para fixtures reutilizables de prueba.
- Los datos por test se crean con `tests/support/fixtures.rs` o `app.seed(crate::seeders::testing::...)` (el seeder corre en la transacción del test y se revierte).
- Los UUIDs fijos sembrados están en `database/seeders/default_data.rs`; `tests/support/auth.rs` emite tokens JWT para `admin_token()`, `second_admin_token()` y `operator_token()`.
- Inserts de fixtures siempre idempotentes (`ON CONFLICT DO NOTHING`) y respetando el orden de FKs del esquema.

## Comandos (host)

Copiar la configuración de ejemplo y crear la base `parsun_test` una sola vez (el usuario `parsun` tiene permiso):

```bash
cp .env.testing.example .env.testing
docker exec parsun-rust-postgres psql -U parsun -d postgres -c "CREATE DATABASE parsun_test"
```

`.env.testing` apunta a `postgres://parsun:parsun@127.0.0.1:5433/parsun_test`. Cada test corre contra una copia `parsun_test_N` y hace rollback al terminar.

```bash
cargo test
cargo test --test catalog
cargo test --test app
```

## Comandos (Docker aislado)

`docker-compose.test.yml` nunca se mezcla con el compose de desarrollo: levanta su propio PostgreSQL efímero (`tmpfs`) y un contenedor de tests.

```bash
docker compose -f docker-compose.test.yml run --rm api-test
```

## Docker de desarrollo

`docker-compose.yml` usa `Dockerfile.dev` (hot reload con `cargo watch`) y monta el repo con `target` en un volumen `cargo_target`.

```bash
docker compose up -d api
```

## Convenciones

- Nombre de test descriptivo en inglés, sin comentarios salvo un `why` no obvio.
- No probar internals del framework; probar comportamiento de la aplicación.
- Para cada endpoint: sin token (`401`), sin permiso / recurso ajeno (`403`/`404`), input inválido (`400`), happy path y estado en base.
- Los archivos se agregan al espejo cuando su módulo correspondiente empieza a testearse; no se crean archivos vacíos.
