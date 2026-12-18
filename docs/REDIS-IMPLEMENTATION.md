# Plan de implementación: Redis (Enfoque B completo)

## Objetivo

Incorporar Redis como infraestructura compartida de Parsun API Rust para:

1. Ejecutar en cola las notificaciones administrativas que hoy bloquean el request del portal.
2. Compartir cache entre procesos mediante el store `redis`.
3. Aplicar rate limiting sobre Redis en autenticación y portal.
4. Habilitar locks/contadores distribuidos como base para futuros consumidores concurrentes.
5. Cachear la resolución de permisos y el catálogo de lectura frecuente (fase final del alcance).

El alcance no incluye mover sesiones a Redis: la autenticación es JWT stateless (`JwtGuard`) y no usa sesiones de servidor.

## Estado actual verificado

| Área | Estado actual |
| --- | --- |
| `Cargo.toml` | `laravel-rust 0.3` con `default-features = false, features = ["database-postgres"]`; la feature `redis` no está activa |
| `src/config/mod.rs` | Solo `cors`, `database`, `services`; no existe `src/config/redis.rs` |
| `docker-compose.yml` | Solo `postgres` y `api`; no hay Redis ni worker |
| Drivers en Docker dev | `SESSION_DRIVER=memory`, `CACHE_STORE=memory`, `QUEUE_CONNECTION=sync` |
| `.env.testing` / `docker-compose.test.yml` | `memory` y `sync` (se mantienen así) |
| Eventos | `AdminNotificationRequested` con `#[derive(Event)]` sin `Queueable` |
| Listener | `#[listener]` síncrono en `src/features/platform/notifications/application/listeners/admin_notification_listener.rs` |
| Disparadores | `NotificationService::notify_admins` desde pedidos, cotizaciones y pagos del portal |
| Tablas de colas | No existen `jobs`, `failed_jobs`, `job_batches` ni `job_batch_jobs` |
| Permisos | `require_code` llama a `access_service::resolve` en cada request protegido y consulta PostgreSQL |

### Version de framework confirmada

`laravel-rust 0.3.0` expone la feature `redis`, que habilita `laravel_redis/redis`, `laravel_cache/redis`, `laravel_http/redis` y `laravel_queue/redis`.

## Arquitectura objetivo

```text
                 +------------------+
                 |      postgres    |
                 +---------+--------+
                           ^
                           |
+-----------+     +--------+--------+      +------------------+
|  cliente  +---->|      api        +----->|      redis       |
+-----------+     |  (Dockerfile.dev)      | DB0  default/locks|
                  +--------+--------+      | DB1  cache        |
                           |               | DB2  queues       |
                           |               +---------+--------+
                           |                         ^
                           |                         |
                  +--------v--------+                |
                  |     worker      +----------------+
                  | queue:work      |
                  +-----------------+
```

### Distribución de bases en Redis

| Base | Uso | Variable |
| --- | --- | --- |
| DB 0 | Conexión `default` (locks atómicos del cache store) | `REDIS_DB=0` |
| DB 1 | Conexión `cache` (valores del cache store) | `REDIS_CACHE_DB=1` |
| DB 2 | Conexión `queue` (jobs de cola) | `REDIS_QUEUE_DB=2` |

Reglas:

- `REDIS_URL` no debe incluir base en el path (`redis://redis:6379`, no `redis://redis:6379/0`), porque la base del URL pisa a las demás conexiones.
- Cada entorno (local, staging, producción) debe usar servidor o bases distintas. Las claves de cola y las claves manuales no tienen prefijo de aplicación.
- El cache sí lleva prefijo mediante `CACHE_PREFIX=parsun_`.

## Fases de implementación

### Fase 1: Habilitar la feature y configurar conexiones

#### 1.1 `Cargo.toml`

```toml
laravel-rust = { version = "0.3", default-features = false, features = ["database-postgres", "redis"] }
```

#### 1.2 Crear `src/config/redis.rs`

```rust
use laravel::config::redis::{ConnectionConfig, Redis};
use laravel::config::{self, Env};

#[config::section]
fn redis(env: &Env) -> Redis {
    let mut redis = Redis::from_env(env);

    let url: String = env
        .get("REDIS_URL")
        .unwrap_or_else(|| "redis://127.0.0.1:6379".to_owned());
    let queue_database: u32 = env.get("REDIS_QUEUE_DB").unwrap_or(2);

    redis.add_connection("queue", ConnectionConfig::new(url).database(queue_database));

    redis
}
```

Notas:

- `Redis::from_env` ya crea `default` (DB 0) y `cache` (DB 1).
- La conexión `queue` en DB 2 aísla los jobs del cache y de los locks.
- `ConnectionConfig::new(url).database(n)` fuerza la base aunque el URL traiga otra; por eso el URL debe omitir la base.

#### 1.3 Registrar la sección en `src/config/mod.rs`

```rust
mod cors;
mod database;
mod redis;
pub mod services;
```

### Fase 2: Infraestructura Docker y variables de entorno

#### 2.1 Servicio Redis en `docker-compose.yml`

```yaml
  redis:
    image: redis:7-alpine
    container_name: parsun-rust-redis
    restart: "no"
    command: ["redis-server", "--appendonly", "yes"]
    ports:
      - "127.0.0.1:${PARSUN_RUST_REDIS_PORT:-6380}:6379"
    volumes:
      - rust_redis_data:/data
    healthcheck:
      test: ["CMD", "redis-cli", "ping"]
      interval: 5s
      timeout: 3s
      retries: 20
    networks:
      - parsun-rust
```

- `appendonly yes` persiste la cola entre reinicios del contenedor.
- El puerto host 6380 evita choque con un Redis local en 6379; es configurable.
- Agregar `rust_redis_data:` al bloque `volumes`.

#### 2.2 Variables del servicio `api`

Agregar o reemplazar en `environment`:

```yaml
      REDIS_URL: redis://redis:6379
      REDIS_DB: "0"
      REDIS_CACHE_DB: "1"
      REDIS_QUEUE_DB: "2"
      REDIS_QUEUE_CONNECTION: queue
      REDIS_QUEUE: default
      CACHE_PREFIX: parsun_
      CACHE_STORE: redis
      QUEUE_CONNECTION: redis
      SESSION_DRIVER: memory
```

Y en `depends_on`:

```yaml
      redis:
        condition: service_healthy
```

#### 2.3 Servicio worker

Usar el mismo código e imagen de desarrollo con un comando distinto:

```yaml
  worker:
    build:
      context: .
      dockerfile: Dockerfile.dev
    container_name: parsun-worker-rust
    restart: "no"
    command: ["cargo", "watch", "-x", "run -- queue:work --queue=notifications,default --sleep=1"]
    environment:
      APP_NAME: Parsun API
      APP_ENV: local
      APP_DEBUG: "true"
      APP_URL: http://localhost:8082
      APP_KEY: ${APP_KEY:-}
      DATABASE_URL: postgres://parsun:${PARSUN_PG_PASSWORD:-parsun}@postgres:5432/parsun
      SEED_DATASET: ${SEED_DATASET:-default}
      JWT_SECRET: ${JWT_SECRET:-defaultSecretKeyThatIsAtLeast256BitsLongForHS256AlgorithmSecurity}
      REDIS_URL: redis://redis:6379
      REDIS_DB: "0"
      REDIS_CACHE_DB: "1"
      REDIS_QUEUE_DB: "2"
      REDIS_QUEUE_CONNECTION: queue
      REDIS_QUEUE: default
      CACHE_PREFIX: parsun_
      CACHE_STORE: redis
      QUEUE_CONNECTION: redis
      SESSION_DRIVER: memory
    volumes:
      - .:/app
      - cargo_target_worker:/app/target
    depends_on:
      postgres:
        condition: service_healthy
      redis:
        condition: service_healthy
    networks:
      - parsun-rust
```

- Usar un volumen `cargo_target_worker` separado evita contención del lock de Cargo con el contenedor `api`.
- Agregar `cargo_target_worker:` a `volumes`.
- Alternativa DRY: extraer el bloque común de variables con un ancla YAML (`x-app-environment: &app-environment`) y reutilizarla en `api` y `worker`.
- El servicio no expone puertos.

#### 2.4 `.env.example`

Actualizar la sección Redis:

```ini
REDIS_URL=redis://127.0.0.1:6379
REDIS_DB=0
REDIS_CACHE_DB=1
REDIS_QUEUE_DB=2
REDIS_QUEUE_CONNECTION=queue
REDIS_QUEUE=default
CACHE_PREFIX=parsun_

CACHE_STORE=redis
QUEUE_CONNECTION=redis
```

Mantener `SESSION_DRIVER` sin cambios.

#### 2.5 Tests

No tocar `.env.testing` ni `docker-compose.test.yml`: siguen con `SESSION_DRIVER=memory`, `CACHE_STORE=memory` y `QUEUE_CONNECTION=sync`.

### Fase 3: Migración de tablas de colas y failed jobs

Aunque los jobs vivan en Redis, Laravel persiste los trabajos fallidos en la tabla PostgreSQL `failed_jobs` y los lotes usan tablas propias. Crear una migración forward-only nueva:

`database/migrations/2026_12_18_013000_create_queue_tables.rs`

```rust
laravel::queue::tables!();
```

La macro crea `jobs`, `failed_jobs`, `job_batches` y `job_batch_jobs`.

Aplicar con el contenedor reconstruido:

```bash
docker compose build api
docker compose up -d api
docker compose run --rm --no-deps --entrypoint /usr/local/bin/parsun-api-rust api migrate --force
```

No ejecutar `migrate:fresh` en una base con datos reales.

### Fase 4: Listener de notificaciones administrativas en cola

#### 4.1 Evento `Queueable`

`src/features/platform/notifications/domain/events/admin_notification_requested.rs`:

```rust
use laravel::event::Event;
use laravel::queue::Queueable;
use uuid::Uuid;

#[derive(Event, Queueable)]
pub struct AdminNotificationRequested {
    pub kind: String,
    pub title: String,
    pub message: String,
    pub reference_type: String,
    pub reference_id: Uuid,
}
```

`Uuid` ya cuenta con la feature `serde` en `Cargo.toml`; el resto de campos son strings.

#### 4.2 Listener en cola

`src/features/platform/notifications/application/listeners/admin_notification_listener.rs`:

```rust
use laravel::event::{Event, listener};
use laravel::time::ToSpan;

use crate::features::platform::notifications::domain::events::admin_notification_requested::AdminNotificationRequested;
use crate::features::platform::notifications::domain::repository::notification_repository::NotificationRepository;
use crate::features::platform::notifications::infrastructure::persistence::adapters::notification_repository_adapter::NotificationRepositoryAdapter;

#[listener(queued, queue = "notifications", tries = 3, backoff = 1.minutes())]
pub async fn create_admin_notifications(event: Event<AdminNotificationRequested>) -> laravel::Result<()> {
    let repository = NotificationRepositoryAdapter::new();
    repository
        .notify_admins(
            &event.kind,
            &event.title,
            &event.message,
            &event.reference_type,
            event.reference_id,
        )
        .await
}
```

- La cola nombrada `notifications` requiere que el worker consuma `notifications,default`.
- El atributo convierte la función en un struct unitario: el test que hoy llama `admin_notification_listener::create_admin_notifications(event)` deja de compilar y debe migrarse a `app.listener(...)` o `app.job(...)`.
- Los disparadores (`NotificationService::notify_admins` en pedidos, cotizaciones y pagos del portal) no cambian: siguen despachando el evento y ahora solo encolan el trabajo.
- En tests con `QUEUE_CONNECTION=sync` el listener se ejecuta de forma síncrona, preservando las aserciones actuales.

#### 4.3 Test del listener

Actualizar `tests/features/platform/notifications/application/listeners/admin_notification_listener.rs` para ejecutar vía aplicación:

```rust
app.listener(
    admin_notification_listener::create_admin_notifications,
    AdminNotificationRequested {
        kind: "PAYMENT_PENDING_APPROVAL".to_owned(),
        title: "Payment pending".to_owned(),
        message: "Payment requires approval".to_owned(),
        reference_type: "PAYMENT".to_owned(),
        reference_id,
    },
)
.await?;
```

Agregar además una prueba en el flujo HTTP del portal usando `laravel::queue::fake()`:

```rust
use laravel::event::Queued;
use laravel::queue;

let queue = queue::fake();

app.post("/api/portal/orders")
    .token(fixture.token.clone())
    .json(json!({ "lines": [{ "productId": fixture.product, "quantity": 2.0, "unitPrice": 25.0 }], "notes": null }))
    .await
    .assert_created();

queue.assert_pushed::<Queued<admin_notification_listener::create_admin_notifications>>();
```

### Fase 5: Rate limiting sobre Redis

El middleware `Throttle` de Laravel for Rust usa el cache store por defecto; al estar en `CACHE_STORE=redis`, los contadores son compartidos entre procesos. En tests siguen funcionando con `memory`.

Reglas propuestas (ajustables según el uso real del frontend):

| Endpoint | Límite | Bucket |
| --- | --- | --- |
| `POST /api/auth/login` | 10 por minuto | `auth-login` |
| `POST /api/auth/refresh` | 30 por minuto | `auth-refresh` |
| `POST /api/portal/auth/login` | 10 por minuto | `portal-auth-login` |
| `POST /api/portal/auth/refresh` | 30 por minuto | `portal-auth-refresh` |
| `POST /api/auth/mfa/verify` | 10 por minuto | `mfa-verify` |
| `PUT /api/portal/auth/change-password` | 10 por minuto | `portal-change-password` |

Implementación en `src/features/platform/auth/authentication/infrastructure/web/routes.rs`:

```rust
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::features::platform::auth::authentication::infrastructure::web::auth_controller;

pub fn public_routes(route: &mut Router) {
    route
        .post("/auth/login", auth_controller::login)
        .middleware(Throttle::per_minute(10).bucket("auth-login"));
    route
        .post("/auth/refresh", auth_controller::refresh)
        .middleware(Throttle::per_minute(30).bucket("auth-refresh"));
    route.post("/auth/logout", auth_controller::logout);
}
```

Aplicar el mismo patrón en:

- `src/features/portal/infrastructure/web/routes.rs` para login/refresh/change-password del portal.
- `src/features/platform/auth/mfa/infrastructure/web/routes.rs` para `verify`.

Notas:

- En rutas públicas el contador se agrupa por IP.
- En rutas protegidas, como el grupo de auth se aplica antes, `Throttle` se evalúa después de `Authenticate` y agrupa por usuario.
- No aplicar un throttle global a toda la API: el frontend hace ráfagas de peticiones y el límite de 60/min por cliente rompería pantallas normales.
- `/up` no está dentro del grupo `/api`, así que no se ve afectado.
- Los tests de throttling deben limpiar el cache de pruebas (`cache::flush().await?`) al inicio o usar buckets aislados, porque el store `memory` es por proceso.

Respuesta esperada al exceder el límite: `429 Too Many Requests`.

### Fase 6: Cache de aplicación (incluida en el alcance B)

Los dos objetivos con mayor retorno son la resolución de permisos y el catálogo de lectura frecuente.

#### 6.1 Cache del contexto de acceso

Hoy cada request protegido llama a `access_service::require_code`, que ejecuta `resolve(user_id)` y consulta `users` + `auth_roles` + permisos. Con Redis se puede cachear por usuario.

Diseño con clave versionada:

1. Clave de versión global `access:version` (TTL 1 día, siempre mayor que el TTL de las entradas).
2. Clave por usuario `access:v{version}:user:{user_id}` con TTL corto (60 segundos como red de seguridad).
3. Cualquier cambio de rol, permisos, estado activo o asignación de rol incrementa `access:version`, invalidando todas las entradas de golpe.
4. Si el usuario no existe o está inactivo, cachear solo contextos válidos; devolver `Forbidden` fuera de la cache.

Archivo a modificar: `src/features/platform/auth/authorization/application/services/access_service.rs`.

- `AccessContext` debe derivar `serde::Serialize` y `serde::Deserialize` porque `cache::remember` exige serialización (usa JSON).
- Separar la consulta actual en un helper interno que devuelva `laravel::Result<Option<AccessContext>>` y envolverlo con `cache::remember`.
- Exponer `invalidate_access_cache()` que lea la versión actual y escriba `version + 1`.

Puntos de invalidación a revisar:

- `src/features/platform/auth/role/application/use_case/manage_roles_use_case.rs` (cambios de rol y permisos).
- `src/features/platform/auth/user/application/update/use_case/update_user_use_case.rs`.
- `src/features/platform/auth/user/application/delete/use_case/delete_user_use_case.rs`.
- `src/features/platform/auth/user/application/register/use_case/register_user_use_case.rs`.

Beneficio: elimina consultas repetidas por request en toda la API protegida.

#### 6.2 Cache de catálogo de lectura frecuente

Candidatos iniciales:

- Listado de categorías (`GET /api/categories`).
- Listado de tipos de precio (`GET /api/price-types`).

Diseño:

1. Clave con versión: `catalog:categories:v{n}:{hash_normalizado_de_filtros}`.
2. TTL moderado (5 minutos) y versión en clave (`catalog:categories:version`).
3. En create/update/delete de la entidad, incrementar la versión.
4. Cachear el `PageResponse` resultante; los DTOs ya son serializables por ser respuestas JSON.

Archivos candidatos:

- `src/features/catalog/categories/application/queries/use_case/list_categories_use_case.rs` y sus casos de escritura.
- `src/features/catalog/price_types/application/queries/...` y sus casos de escritura.

No cachear inicialmente:

- PDFs/XLSX en Redis (blobs grandes; mantener generación bajo demanda y optimizar consultas primero).
- Datos financieros o de stock en vivo (riesgo de inconsistencia; usar locks/transacciones en la base).

## Archivos a crear y modificar

### Nuevos

| Archivo | Propósito |
| --- | --- |
| `src/config/redis.rs` | Sección `redis` con conexión `queue` en DB 2 |
| `database/migrations/2026_12_18_013000_create_queue_tables.rs` | Tablas `jobs`, `failed_jobs`, `job_batches`, `job_batch_jobs` |

### Modificados

| Archivo | Cambio |
| --- | --- |
| `Cargo.toml` | Agregar feature `redis` |
| `src/config/mod.rs` | Declarar `mod redis;` |
| `docker-compose.yml` | Servicios `redis` y `worker`, variables Redis/cache/queue, volúmenes |
| `.env.example` | Variables `REDIS_QUEUE_DB`, `REDIS_QUEUE_CONNECTION`, `REDIS_QUEUE`, `CACHE_PREFIX`, drivers Redis |
| `src/features/platform/notifications/domain/events/admin_notification_requested.rs` | Derivar `Queueable` |
| `src/features/platform/notifications/application/listeners/admin_notification_listener.rs` | `#[listener(queued, ...)]` con cola `notifications` |
| `src/features/platform/auth/authentication/infrastructure/web/routes.rs` | Throttle en login y refresh |
| `src/features/portal/infrastructure/web/routes.rs` | Throttle en login, refresh y change-password |
| `src/features/platform/auth/mfa/infrastructure/web/routes.rs` | Throttle en verify |
| `tests/features/platform/notifications/application/listeners/admin_notification_listener.rs` | Ejecutar listener vía `app.listener` |
| Tests del portal afectados | Prueba con `queue::fake()` si se desea verificar el encolado |
| `src/features/platform/auth/authorization/application/services/access_service.rs` | Cache versionada de `AccessContext` e invalidación |
| `src/features/platform/auth/role/application/use_case/manage_roles_use_case.rs` | Invalidar cache de acceso |
| `src/features/platform/auth/user/application/...` (update/delete/register) | Invalidar cache de acceso |
| `src/features/catalog/categories/...` y `price_types/...` | Cache versionada de listados e invalidación en escrituras |
| `docs/MIGRATION-STATUS.md` | Registrar la integración Redis |

## Verificación

### Compilación y lint

```bash
cargo check --all-targets --message-format=short
cargo fmt
cargo clippy --all-targets
```

En Docker, si el toolchain local no coincide con el contenedor:

```bash
docker compose exec api cargo check --all-targets --message-format=short
```

### Tests

```bash
cargo test
```

Los tests deben seguir usando `memory` y `sync`; verificar que:

- `admin_notification_listener` pasa usando `app.listener`.
- El flujo HTTP del portal que dispara notificaciones sigue creando 3 notificaciones con `sync`.
- Las pruebas de throttling devuelven `401`/`403`/`400` antes del límite y `429` al excederlo.

### Docker e integración real

```bash
docker compose build api
docker compose up -d postgres redis api worker
docker compose ps
```

Comprobar:

1. `GET http://localhost:8082/up` responde `200`.
2. Redis responde:

```bash
docker compose exec redis redis-cli ping
docker compose exec redis redis-cli -n 1 keys 'parsun_*'
docker compose exec redis redis-cli -n 2 keys 'queues:*'
```

3. Flujo de cola:

- Autenticar cliente del portal y crear un pedido (`POST /api/portal/orders`).
- Confirmar que la respuesta llega sin esperar la escritura de notificaciones.
- Ver la cola y luego las notificaciones persistidas:

```bash
docker compose logs -f worker
docker compose exec redis redis-cli -n 2 keys 'queues:*'
```

- Forzar un fallo del listener (por ejemplo, desconectando PostgreSQL temporalmente) y verificar:

```bash
docker compose exec api /usr/local/bin/parsun-api-rust queue:failed
```

- Reintentar:

```bash
docker compose exec api /usr/local/bin/parsun-api-rust queue:retry all
```

4. Rate limiting:

```bash
for i in $(seq 1 11); do
  curl -s -o /dev/null -w "%{http_code}\n" \
    -X POST http://localhost:8082/api/auth/login \
    -H 'Content-Type: application/json' \
    -d '{"email":"admin@gmail.com","password":"wrong"}'
done
```

Esperado: códigos de error de credenciales hasta el límite y `429` a partir de la petición 11.

5. Cache de permisos:

- Realizar dos peticiones protegidas consecutivas y comprobar con `docker compose exec redis redis-cli -n 1 keys '*access*'` que la clave existe.
- Cambiar permisos de un rol y confirmar que la siguiente petición refleja el cambio (versión incrementada).

## Riesgos y mitigaciones

| Riesgo | Mitigación |
| --- | --- |
| `REDIS_URL` con base en el path pisa las bases de `default`, `cache` y `queue` | Documentar y usar siempre `redis://host:6379` sin `/N`; la base se define por variable |
| Claves de cola sin prefijo entre entornos | Un Redis por entorno o `REDIS_DB`/`REDIS_QUEUE_DB` distintos; nunca compartir servidor local con staging |
| Worker caído detiene notificaciones | `depends_on` con healthchecks, `restart` del contenedor, monitoreo de `queue::manager().sizes(...)` y `queue:failed` |
| Cache de permisos con datos obsoletos | TTL corto (60s) + invalidación explícita por versión en cada cambio de rol/usuario |
| Tests dependientes de Redis | Mantener `memory`/`sync` en `.env.testing` y `docker-compose.test.yml` |
| Contención de Cargo entre `api` y `worker` | Volumen `cargo_target_worker` separado |
| Persistencia de colas ante reinicio | Redis con `appendonly yes` y volumen `rust_redis_data` |
| Migración nueva en base existente | Forward-only: solo `laravel migrate --force`; no `migrate:fresh` |

## Rollback

- Volver `CACHE_STORE=memory` y `QUEUE_CONNECTION=sync` en `docker-compose.yml` (y `REDIS_*` si aplica).
- Revertir el listener a `#[listener]` y el evento a `#[derive(Event)]` solo si se revierte también la feature `redis`.
- Los cambios de cache de aplicación se pueden desactivar eliminando las llamadas a `cache::remember` sin tocar la infraestructura Redis.
- La migración de tablas de colas es aditiva y puede quedarse aunque Redis se desactive (el driver `database` las usaría).

## Orden de ejecución recomendado

1. Fase 1 (feature + config) y `cargo check`.
2. Fase 2 (Docker Redis + worker + variables) y arranque de contenedores.
3. Fase 3 (migración de tablas de cola) y `migrate --force`.
4. Fase 4 (evento `Queueable`, listener en cola, tests) y verificación con worker.
5. Fase 5 (rate limiting) y prueba de `429`.
6. Fase 6 (cache de permisos y catálogo) con pruebas de invalidación.
7. Actualizar `docs/MIGRATION-STATUS.md` y verificar checklist final.
