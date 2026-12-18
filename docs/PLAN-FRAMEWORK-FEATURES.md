# Plan de adopción de subsistemas de Laravel Rust

## Objetivo

Adoptar de forma incremental y selectiva los subsistemas de `laravel-rust 0.3` que aportan valor real a Parsun API Rust, respetando la arquitectura hexagonal modular existente (dominio puro, casos de uso en `application`, adaptadores en `infrastructure`) y sin introducir un segundo modelo de persistencia.

Alcance de este plan:

1. Mail.
2. Queue + `#[job]`.
3. Scheduling + `#[schedule]`.
4. Commands + `#[command]`.
5. Cache.
6. Storage.
7. Email verification (integración con mail; se conserva el dominio propio).
8. SMS notifications (canales de entrega sobre las notificaciones propias).
9. Social login (condicional, solo si hay requisito de negocio).

Fuera de alcance (rechazado explícitamente): ORM/modelos/relaciones, `#[policy]`, sesiones de servidor y broadcasting. Ver sección "Descartados".

> Este documento es un plan. No se implementa código hasta que se aprueben las fases y se resuelvan las decisiones abiertas.

---

## 1. Principios rectores

- **Hexagonal primero**: el dominio no conoce el framework. Los puertos viven en `application/ports` (o `domain/repository` cuando aplica) y los adaptadores en `infrastructure`.
- **El framework detrás de puertos** cuando el recurso sea consumido por casos de uso: mail, SMS, storage, cache. Así los tests usan dobles y el día que cambie el proveedor (SMTP → Resend → SES, local → S3) solo cambia el adaptador.
- **No introducir ORM**: la persistencia sigue con `db::query!`, `db::FromRow`, `tx.schema()` y SQL explícito. No conviven dos formas de acceder a la misma tabla.
- **Adopción por necesidad**: cada subsistema entra cuando existe un caso de uso concreto, no por completitud del framework.
- **Módulos declarados**: `#[job]`, `#[listener]`, `#[command]`, `#[schedule::tasks]` solo se descubren si el archivo está encadenado por `mod.rs` hasta `src/lib.rs`. Verificar siempre la cadena de `mod`.
- **Migraciones forward-only**: toda tabla nueva (queues, cache, social identities) se crea en una migración nueva; nunca se edita una aplicada.
- **Seguridad y secretos**: proveedores y credenciales solo por variables de entorno. Nada de tokens o enlaces de verificación en logs de producción.
- **Docker-first**: la verificación incluye `cargo check`, `cargo clippy`, `cargo test` y prueba real en contenedor cuando aplique.
- **Consultar docs del framework antes de codificar**: `mail.md`, `queues.md`, `events.md`, `scheduling.md`, `console.md`, `cache.md`, `filesystem.md`, `notifications.md`, `verification.md`, `social-login.md` de la versión instalada (vía `node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs`). No asumir APIs de Laravel PHP.

---

## 2. Estado actual verificado

| Área | Estado actual | Archivos clave |
| --- | --- | --- |
| Versión framework | `laravel-rust 0.3.0`, features `["database-postgres"]`, sin `redis` | `Cargo.toml`, `Cargo.lock` |
| Bootstrap | `Application::configure()`, migraciones, schema, routing API y grupo protegido `JwtGuard` | `src/app.rs` |
| Ruteo | 32 módulos de rutas componidos con macro en `src/features/routes.rs` | `src/features/**/infrastructure/web/routes.rs` |
| Auth | JWT HS256 propio (`jsonwebtoken`), `JwtGuard: RequestGuard`, `Authenticated<JwtUser>`, RBAC propio | `src/features/platform/auth/**` |
| Persistencia | `db::query!` (~481 usos), `FromRow`, migraciones con schema builder, seeders `#[seeder]` | `src/features/**/infrastructure/persistence/**`, `database/**` |
| Eventos | 1 evento `AdminNotificationRequested` + 1 listener síncrono | `src/features/platform/notifications/` |
| Email verification | Dominio, store PostgreSQL, controller `resend`/`confirm`; el token se genera y **no se envía** por correo | `src/features/platform/auth/user/verification/**` |
| Notificaciones | Tabla propia + preferencias + API; solo notificación in-app al crear pedidos/cotizaciones/pagos del portal | `src/features/platform/notifications/**` |
| Mail | `MAIL_MAILER=log`; no hay envío real | `docker-compose.yml`, `.env.example` |
| Queue | `QUEUE_CONNECTION=sync`; no hay worker ni tablas de colas | `docker-compose.yml` |
| Scheduling / commands | Sin `src/console`, sin `#[command]` ni `#[schedule]` propios | — |
| Cache | `CACHE_STORE=memory`; sin cache de aplicación | `docker-compose.yml` |
| Storage | Adaptadores propios con `tokio::fs` (`storage/app/private`): company logo, user photo, product photos, catalog report files | `FilesystemCompanyMediaStorage`, `local_product_file_storage_gateway_adapter.rs`, `user_photo_service.rs` |
| Session | No se usa (JWT stateless; tokens de refresh/portal en PostgreSQL) | — |
| Broadcasting | `BROADCAST_CONNECTION=log`; sin requisito tiempo real | `docker-compose.yml` |
| Social login | No existe | — |
| Redis | Existe plan separado no ejecutado | `docs/REDIS-IMPLEMENTATION.md` |

---

## 3. Decisiones

| Subsistema | Decisión | Fase | Motivo |
| --- | --- | --- | --- |
| Mail | **Adoptar** | 1 | Hay tokens de verificación que hoy no se entregan |
| Queue + `#[job]` | **Adoptar** | 2 | Evitar trabajo lento en el request (notificaciones, PDFs, mails) |
| Scheduling + `#[schedule]` | **Adoptar** | 3 | Limpieza de tokens expirados y tareas periódicas de negocio |
| Commands + `#[command]` | **Adoptar** | 3 | Operación y mantenimiento repetible por CLI |
| Cache | **Adoptar selectivamente** | 4 | Solo tras medir; permisos y lecturas de dashboard/catálogo |
| Storage | **Adoptar detrás de puertos actuales** | 4 | Necesario solo si aparece multi-disco/S3/URLs firmadas |
| Email verification | **Conservar dominio propio + mail del framework** | 1 | El módulo ya cumple la lógica; solo falta entrega y enlace |
| SMS notifications | **Adoptar como canal opcional** | 5 | Avisos críticos; proveedor Telnyx/log vía framework |
| Social login | **Diferir / condicional** | 6 | Sin requisito hoy; flujo choca con API stateless |
| ORM / modelos / relaciones | **No adoptar** | — | Rompe hexagonal y duplica persistencia |
| `#[policy]` | **No adoptar** | — | RBAC propio más rico; usuarios no son modelos ORM |
| Session | **No adoptar** | — | API stateless con JWT |
| Broadcasting | **No adoptar** | — | Sin caso de uso tiempo real |
| Notificaciones del framework como reemplazo | **No reemplazar** | — | Se conserva tabla/entidad/preferencias propias; framework solo como canal de entrega |

> Relación con `docs/REDIS-IMPLEMENTATION.md`: si se aprueba Redis, la cola y el cache pueden usar el driver `redis` según ese plan. Este documento define la adopción funcional y deja el driver como decisión de infraestructura (Opción A: `database` primero; Opción B: Redis directo con el plan existente). Ambas opciones son compatibles con las fases 2 y 4.

---

## 4. Fase 1 — Mail y entrega de email verification

### 4.1 Objetivo

Enviar correos reales mediante el mailer del framework, empezando por la verificación de email. Mantener la lógica de tokens en el módulo `verification` y el mailer detrás de un puerto.

### 4.2 Problema actual

- `email_verification_service::issue` genera el token, guarda el hash y descarta el valor plano.
- `request_verification` y `resend` devuelven éxito sin enviar nada.
- `resend` exige usuario autenticado (ruta protegida); el flujo de registro debe disparar la verificación inicial.
- `normalize_language` se calcula pero no se usa.
- `MAIL_MAILER=log` en Docker; no hay configuración de proveedor real.

### 4.3 Diseño

1. **Puerto de envío de correo** (compartido):
   - `src/shared/application/ports/out/mail_sender.rs` (crear; declarar en `src/shared/mod.rs` → `mod.rs` correspondientes).
   - Tipos:
     - `MailMessage { to: String, subject: String, text: String, html: Option<String> }` (o nombre equivalente).
     - `trait MailSender { async fn send(&self, message: MailMessage) -> Result<(), MailError>; }`
     - `MailError` propio de `application`/`shared`, sin `laravel::Error` en la firma del puerto.
2. **Adaptador de infraestructura**:
   - `src/shared/infrastructure/mail/framework_mail_sender.rs` que implementa `MailSender` usando `laravel` mail.
   - Si el mailer del framework requiere `Mailable` tipado, crear los mailables en el módulo dueño del mensaje (por ejemplo `.../verification/infrastructure/mail/verification_mailable.rs`) y que el adaptador los construya. Los mailables deben estar declarados en `mod.rs` para ser descubiertos si aplica.
   - Registrar/inyectar el adaptador con `new()` o `#[singleton]`; los casos de uso reciben `&impl MailSender` o genérico.
3. **Verification**:
   - Cambiar `issue` para devolver el token plano (`Result<String, EmailVerificationError>`).
   - `request_verification` y `resend` construyen el `MailMessage` localizado (`es`/`en`) con el enlace de confirmación y llaman al puerto.
   - El enlace usa una URL base configurable (`APP_FRONTEND_URL` o variable específica a decidir) y el token como query/param, sin loguear el token en producción.
   - `resend` conserva cooldown de 60 s y expiración de 24 h; el envío fallido no debe invalidar el token ya persistido (reintento posible) ni romper la respuesta de forma opaca: mapear error a `EmailVerificationError::Infrastructure` (500) y registrar sin exponer secretos.
   - Revisar `auth_user_controller::register` y creación de usuarios para invocar `request_verification` tras persistir (solo si aplica al negocio).
4. **Configuración**:
   - `MAIL_MAILER` (`log` local/tests, `smtp` o `resend` en staging/prod), `MAIL_FROM_ADDRESS`, `MAIL_FROM_NAME`; `RESEND_API_KEY` si se usa Resend.
   - `APP_FRONTEND_URL` (nueva variable) para el enlace.
   - Añadir las variables a `docker-compose.yml`, `docker-compose.test.yml` (log en tests) y `.env.example`.
   - Si se requiere sección tipada, añadir `src/config/services.rs` (`MailSettings`/`FrontendSettings`) con `#[env]`; secretos solo por env.

### 4.4 Archivos

Nuevos:

- `src/shared/application/ports/out/mail_sender.rs` (+ `mod.rs`).
- `src/shared/infrastructure/mail/mod.rs`, `framework_mail_sender.rs`.
- Mailable(s) de verificación en `src/features/platform/auth/user/verification/infrastructure/mail/` (si el framework lo exige).
- Tests en `tests/features/platform/auth/verification_mail.rs` (o dentro del árbol existente).

Modificados:

- `src/features/platform/auth/user/verification/application/services/email_verification_service.rs` (devolver token plano, enviar correo, usar idioma).
- `src/features/platform/auth/user/verification/infrastructure/web/email_verification_controller.rs` (inyectar/crear adaptador; mapear errores).
- `src/features/platform/auth/user/verification/mod.rs` y submodule `mod.rs` según corresponda.
- `src/shared/mod.rs`, `src/lib.rs` si se agrega módulo compartido.
- `docker-compose.yml`, `docker-compose.test.yml`, `.env.example`.

### 4.5 Tests y aceptación

- Con `mail::fake()`: `resend` envía un correo al email del usuario con asunto/plantilla localizados y enlace con token; `confirm` marca `email_verified`.
- Usuario ya verificado: `resend` no envía y responde idempotente.
- Cooldown: segundo `resend` dentro de 60 s devuelve 429 y no envía.
- Fallo del mailer: mapea a 500 sin filtrar credenciales; la fila de token queda válida para reintento.
- Prueba real local con `MAIL_MAILER=log`: el correo aparece en logs del contenedor (solo dev).
- Prueba staging con SMTP/Resend real.
- Tests existentes de platform siguen verdes.

### 4.6 Criterios de aceptación

- [ ] Existe puerto `MailSender` y adaptador de framework.
- [ ] `request_verification` y `resend` entregan correo real/log.
- [ ] Ningún token plano se registra en logs fuera de entorno local/test.
- [ ] Variables documentadas y configuradas en Docker.

---

## 5. Fase 2 — Queue y `#[job]`

### 5.1 Objetivo

Sacar del request el trabajo lento o con reintentos, con un worker real. Primer candidato: notificaciones administrativas del portal (hoy el listener síncrono escribe en DB dentro del request). Futuro candidato: generación pesada de reportes.

### 5.2 Decisión de driver

- **Opción A (recomendada para arrancar)**: `QUEUE_CONNECTION=database`. Sin infraestructura nueva; tablas `jobs`, `failed_jobs` y relacionadas. Requiere worker igualmente.
- **Opción B**: Redis según `docs/REDIS-IMPLEMENTATION.md` (incluye rate limiting y cache). Se adopta si se aprueba ese plan en conjunto.
- En ambos casos: `QUEUE_CONNECTION=sync` en tests (comportamiento actual) y `database` en `.env.example` local (`sync` en Docker dev hasta que exista worker, luego migrar a `database`/`redis`).

### 5.3 Diseño

1. **Tablas de cola**:
   - Nueva migración `database/migrations/<timestamp>_create_queue_tables.rs` usando la macro/tablas oficiales del framework (`queues.md`: `laravel::queue::tables!()` o schema builder equivalente). Incluir `jobs`, `failed_jobs`, `job_batches`, `job_batch_jobs` si el framework las declara.
2. **Worker en Docker**:
   - Nuevo servicio `worker` en `docker-compose.yml` (misma imagen `Dockerfile.dev`, sin puerto, `depends_on: postgres` sano y `redis` si aplica).
   - Comando: `cargo run -- queue:work --queue=notifications,default --sleep=1` (o `cargo watch` como en el plan Redis; preferir sin watch para evitar consumo). Volumen de `target` separado (`cargo_target_worker`) para evitar contención de lock con `api`.
   - `restart: "no"` en local; en despliegue, política de reinicio del orquestador.
   - Variables: `QUEUE_CONNECTION`, y si aplica `REDIS_*`.
3. **Primer job en cola**:
   - Seguir el plan Redis ya redactado: `AdminNotificationRequested` con `#[derive(Event, Queueable)]` y `#[listener(queued, queue = "notifications", tries = 3, backoff = 1.minutes())]` en `admin_notification_listener.rs`.
   - `NotificationService::notify_admins` sigue despachando el evento; el request solo encola.
   - Alternativa si se quiere evitar derivar `Queueable` en un evento de dominio: mantener el evento síncrono y que el listener despache un `#[job]` en `infrastructure/jobs/*` con los datos propios. Recomendación: seguir el plan Redis para la primera iteración y evaluar el job explícito si se agregan más efectos (mail/SMS).
4. **Jobs explícitos futuros** (`#[job]`):
   - Ubicación: módulo dueño, `infrastructure/jobs/` (p. ej. `platform/notifications/infrastructure/jobs/deliver_notification_job.rs`), declarados en `mod.rs`.
   - Reglas: struct con datos propios/IDs (nunca referencias), `handle(self)`, idempotencia por ID/reintento, errores retornados como `laravel::Result`, sin `unwrap`.
   - Candidatos posteriores (no en esta fase): exportación PDF/XLSX asíncrona con endpoint de estado, envío masivo de correos/SMS, recálculo de saldos/aging.

### 5.4 Configuración y archivos

Nuevos:

- Migración de tablas de cola.
- `src/features/platform/notifications/infrastructure/jobs/` (solo si se opta por job explícito).
- Tests de listener en cola/job.

Modificados:

- `src/features/platform/notifications/domain/events/admin_notification_requested.rs`.
- `src/features/platform/notifications/application/listeners/admin_notification_listener.rs`.
- `docker-compose.yml` (servicio `worker`, variables, volumen), `docker-compose.test.yml` (mantener `sync`).
- `.env.example`.
- `Cargo.toml` solo si se habilita feature `redis` (Opción B).

### 5.5 Tests y aceptación

- `queue::fake()`: crear pedido/pago/cotización del portal encola la notificación y no escribe la notificación en el request (comportamiento según listener en cola).
- Test directo del listener/job: ejecuta `notify_admins` y crea las notificaciones esperadas.
- Con `QUEUE_CONNECTION=sync` (tests) el flujo funcional sigue igual que hoy.
- Smoke test Docker: con `worker` arriba, crear una notificación desde portal y verla en DB/logs; con `worker` caído, el request responde y el job queda pendiente en `jobs`.
- Reintentos visibles en `failed_jobs` al forzar fallo (test o prueba manual).
- `cargo test` sin regresiones.

### 5.6 Criterios de aceptación

- [ ] Worker estable en Docker con colas `notifications,default`.
- [ ] Request de portal no bloquea por notificaciones.
- [ ] Reintentos/fallos operables (`failed_jobs`, comando de reintento estándar).
- [ ] Tests usan `sync`/fake sin requerir worker.

---

## 6. Fase 3 — Scheduling y Commands

### 6.1 Objetivo

Automatizar mantenimiento periódico y operaciones CLI, con lógica testeable fuera del scheduler. La capa de consola solo dispara casos de uso o jobs.

### 6.2 Diseño

1. **Módulo consola**:
   - Crear `src/console/mod.rs` y declarar `pub mod console;` en `src/lib.rs`.
   - Ubicar allí los `#[command]` y `#[schedule::tasks]` (seguir `console.md`/`scheduling.md` para el nombre exacto de macros y atributos).
   - Funciones delgadas: validar argumentos/opciones, llamar a un caso de uso o despachar un job; no contener SQL de negocio.
   - Si un comando pertenece a un módulo concreto y crece, mover la lógica a `application` del módulo; la consola solo invoca.
2. **Primeras tareas programadas**:
   - Limpieza de `refresh_tokens` expirados/revocados (tabla existente).
   - Limpieza de `email_verification_tokens` expirados/usados.
   - Limpieza de `failed_jobs` antiguos y `jobs` completados según retención.
   - (Opcional, según negocio) cálculo de aging/recordatorios de `receivables`/`payables` usando los use cases/reportes existentes.
   - Frecuencia/diaria nocturna en horario de negocio (definir zona horaria; usar la del `company.settings` si aplica o configurar `APP_TIMEZONE`).
3. **Primeros comandos**:
   - `tokens:purge {--dry-run}`: invoca el use case de limpieza de tokens de refresh/verificación; reporta conteos por tabla; idempotente.
   - `mail:test {email}`: envía correo de prueba usando el adaptador de Fase 1.
   - `notifications:prune` (si se retienen notificaciones con antigüedad) con `--dry-run`.
   - No crear comandos que dupliquen `migrate`, `db:seed`, `queue:work`, `schedule:*` nativos.
4. **Ejecución del scheduler**:
   - Local/Docker: servicio dedicado `scheduler` con `cargo run -- schedule:work` (o cron del host cada minuto con `schedule:run`). Documentar una sola estrategia por entorno.
   - Asegurar una única instancia del scheduler o usar locks del framework para evitar ejecuciones duplicadas.
   - En producción, el orquestador debe reiniciar el proceso; no depender de `restart: "no"`.

### 6.3 Archivos

Nuevos:

- `src/console/mod.rs`.
- Lógica de limpieza en `application` del módulo dueño (auth/token, auth/user/verification, platform/notifications) con sus puertos/repositorios SQL.
- Tests directos de las acciones y comandos.

Modificados:

- `src/lib.rs`.
- `docker-compose.yml` (servicio `scheduler` opcional/deseado), `.env.example` si se agrega `APP_TIMEZONE`.
- Migraciones solo si se crean tablas/índices de retención (no debería ser necesario para los borrados).

### 6.4 Tests y aceptación

- Test directo de cada acción de limpieza: borra solo expirados, respeta no expirados, `dry-run` no modifica.
- Test del comando si el framework provee harness; si no, test de la función invocada por el comando.
- Test del scheduler: invocar el callback directamente y verificar que despacha/ejecuta lo esperado (sin depender de `schedule:run` en tests).
- Smoke Docker: ejecutar `schedule:run`/`schedule:work` y ver en logs la tarea; insertar un token expirado y comprobar que desaparece.
- `cargo clippy` y `cargo test` verdes.

### 6.5 Criterios de aceptación

- [ ] `src/console` declarado y descubierto (comando visible en la CLI del framework).
- [ ] Al menos una limpieza de tokens activa y testeada.
- [ ] Estrategia de scheduler documentada por entorno.
- [ ] Comandos con `--dry-run` y salida clara.

---

## 7. Fase 4 — Cache y Storage

### 7.1 Cache

#### Objetivo

Usar el cache del framework solo donde haya un cuello de botella medido, con invalidación correcta. Primero autorización; luego lecturas de dashboard/catálogo.

#### Diseño

1. **Store**:
   - Local/tests: `memory` (ya configurado). Instancia única sin Redis: `database` es aceptable; varias réplicas: `redis` (ver `docs/REDIS-IMPLEMENTATION.md`).
   - Si se elige `database`, nueva migración con las tablas de cache oficiales (`cache.md` / macro correspondiente) y configuración `DB_CACHE_TABLE`/`DB_CACHE_LOCK_TABLE`.
   - Tests: `CACHE_STORE=memory` y fakes del framework si existen.
2. **Primer caso: resolución de permisos**:
   - `src/features/platform/auth/authorization/application/services/access_service.rs` resuelve permisos en cada request. Cachear el snapshot por usuario/rol con clave versionada (p. ej. `access:{userId}:{version}`) y TTL corto.
   - Invalidación obligatoria en mutaciones de usuario, rol, departamento y permisos (use cases de platform/auth). Si la invalidación no se puede garantizar, no cachear permisos.
   - El puerto/adaptador de cache debe ser una decoración en infraestructura o un `AccessCache` en `application/ports/out` para que los use cases no dependan de `laravel::cache` directamente.
3. **Segundo caso (futuro)**: lecturas agregadas de dashboard y catálogo comercial, con TTLS cortos e invalidación por evento de escritura.
4. **Reglas**:
   - Nunca cachear tokens, contraseñas, datos de pago ni respuestas por usuario sin clave que incluya identidad/tenant.
   - Todas las claves con prefijo y versión; permitir flush por patrón.
   - Medir con `EXPLAIN` y tiempos antes/después; documentar ganancia.

#### Archivos y tests

- Nuevos: migración de cache (si `database`), puerto/adaptador de cache en `platform/auth/authorization/infrastructure`, tests de hit/miss/invalidación.
- Modificados: `access_service.rs`, use cases de mutación de usuarios/roles/permisos, `.env.example`, `docker-compose.yml` si se usa Redis o `database`.
- Tests: permisos concedidos/revocados se reflejan inmediatamente; cache hit no consulta DB (verificable con spy/fake o contador); TTL expira; tests de autorización existentes pasan.

### 7.2 Storage

#### Objetivo

Unificar el acceso a archivos locales detrás de un puerto/adaptador y permitir cambiar de disco (local/S3) por configuración, sin tocar dominio ni controladores.

#### Estado actual (implementado)

- `src/config/filesystems.rs`: disco `uploads` configurado por `STORAGE_TYPE=local|s3`; en `s3` usa MinIO/S3 con `STORAGE_S3_*` (disco compatible sin feature extra del framework).
- `src/shared/infrastructure/storage.rs`: punto único para resolver el disco y generar rutas únicas (`unique_path`).
- `FilesystemCompanyMediaStorage`, `local_product_file_storage_gateway_adapter.rs`, `file_storage_media_adapter.rs` y `user_photo_service.rs` delegan en `laravel::storage` (local o MinIO).
- `GET /api/files/{*path}` sirve archivos desde el disco `uploads`; productos son públicos para el portal y el resto exige `CATALOG_PRODUCTS_VIEW_DETAIL`; `users/` y `company/` quedan bloqueados (se sirven por sus endpoints autenticados).
- `docker-compose.yml`: servicios `minio` y `minio-init` (bucket `parsun-files`, puertos 9002/9003).

#### Diseño

1. **Puerto compartido**:
   - `src/shared/application/ports/out/file_storage.rs` (o respetar los puertos existentes por módulo si son suficientemente específicos): operaciones `put/get/delete/exists` con path relativo y contenido bytes/stream.
   - Mantener los puertos específicos actuales si expresan mejor el negocio; internamente delegar a un único adaptador de framework.
2. **Adaptador framework**:
   - `src/shared/infrastructure/storage/framework_file_storage.rs` usando el filesystem del framework (`FILESYSTEM_DISK=local`; `s3` si se agrega S3 y credenciales `AWS_*`).
   - Traducir rutas actuales `storage/app/private/...` al disco configurado; como los archivos se sirven por controladores (no URLs públicas directas), el cambio de disco no altera contratos HTTP.
   - Encapsular `user_photo_service.rs` detrás del puerto.
3. **Migración de archivos existentes**:
   - Si se cambia el backend en el futuro, script/comando de copia (posible uso de `#[command]`) con verificación de conteos; no mover archivos en esta fase si el disco sigue siendo local.
4. **Reglas**:
   - Validar tipo/tamaño como hoy; nombres con UUID; evitar path traversal (solo paths relativos controlados).
   - Logs sin contenido ni datos sensibles; errores mapeados sin exponer rutas absolutas.

#### Archivos y tests

- Nuevos: puerto compartido, adaptador framework, tests con disco fake/temporal.
- Modificados: `FilesystemCompanyMediaStorage`, `local_product_file_storage_gateway_adapter.rs`, `user_photo_service.rs`, `file_storage_media_adapter.rs` (inyectar adaptador), `.env.example` (`FILESYSTEM_DISK`), Docker si aplica.
- Tests: subir/leer/borrar logo, foto de usuario y foto de producto; fallback/errores; regresión de descargas PDF de catálogo; tests actuales de photo upload.

### 7.3 Criterios de aceptación (Fase 4)

- [ ] Cache de permisos con invalidación demostrada por test (o decisión documentada de no cachear si no hay ganancia).
- [x] Acceso a archivos pasa por el almacenamiento del framework, sin `tokio::fs` disperso en servicios de aplicación.
- [ ] Cambiar `FILESYSTEM_DISK`/cache store no requiere cambios de dominio.
- [ ] Tests de uploads, logos, fotos y reportes verdes.

---

## 8. Fase 5 — SMS y canales de notificación

### 8.1 Objetivo

Añadir entrega por SMS (y opcionalmente email) a las notificaciones propias, respetando preferencias y sin bloquear el request. La notificación in-app (tabla `notifications`, API y preferencias) se conserva como fuente de verdad.

### 8.2 Diseño

1. **Canales**:
   - Puerto `NotificationDelivery`/`NotificationChannel` en `platform/notifications/application/ports/out/` con implementaciones por canal (in-app ya existe como repositorio; email/SMS como adaptadores).
   - Adaptadores de infraestructura que usen el subsistema de notifications del framework (canales mail y SMS) o directamente mail/SMS sender si la API de notifications no encaja; decidir tras leer `notifications.md`.
   - `.env.example` ya sugiere `SMS_SENDER=log`, `SMS_FROM`, `TELNYX_KEY`, `TELNYX_MESSAGING_PROFILE_ID`; usar `log` en local/tests y Telnyx en producción si se aprueba.
2. **Flujo**:
   - El listener/job de notificaciones (Fase 2) persiste la notificación in-app y luego, si la preferencia del usuario/módulo lo permite, despacha entregas externas (idealmente en cola).
   - Preferencias actuales (`notification_preferences`, `notification_module_preferences`) definen opt-in por tipo/módulo; canal SMS adicional requiere consentimiento explícito y teléfono válido (`user.phone`); si falta teléfono, omitir y registrar sin error de negocio.
   - Plantillas localizadas usando el sistema i18n existente (`shared/infrastructure/i18n`, `translate_notification`).
   - Rate limit por usuario/día para evitar bucles de SMS; idempotencia por notificación/canal.
3. **Seguridad y costos**:
   - Solo eventos críticos por SMS (pago pendiente, pedido nuevo, vencimiento) definidos en un catálogo explícito; no enviar todo por SMS.
   - Credenciales Telnyx solo por env; no loguear teléfonos completos ni contenido sensible en nivel info.
   - Configurar límites de gasto/alertas en el proveedor (fuera del código).

### 8.3 Archivos y tests

- Nuevos: puerto de canal, adaptador SMS (framework/log), plantillas, tests.
- Modificados: listener/job de notificaciones, servicio de preferencias si se agrega opt-in SMS, `.env.example`, `docker-compose.yml` (env de SMS si no está), config de tests (`SMS_SENDER=log`).
- Tests: con `notification::fake()` (o fake del proveedor): se envía SMS cuando preferencia activa y teléfono existe; no se envía si opt-out o sin teléfono; fallo del proveedor no revierte la notificación in-app; no se envía desde el request si está en cola.

### 8.4 Criterios de aceptación

- [ ] Canales desacoplados y testeados con fakes.
- [ ] SMS solo para eventos aprobados y con opt-in.
- [ ] Entrega asíncrona y fallos aislados de la notificación in-app.

---

## 9. Fase 6 — Social login (condicional)

### 9.1 Decisión previa requerida

No se implementa sin respuesta a:

- ¿Usuarios objetivo: personal interno (`users`) o clientes del portal (`customers`)? Recomendación inicial: **solo clientes del portal** si hay demanda.
- ¿Proveedores: Google primero? ¿Apple/Microsoft después?
- ¿Flujo: ID token desde SPA/móvil (recomendado para API JWT) o redirect OAuth del lado servidor?
- ¿Auto-registro de cliente nuevo o solo vinculación de cuentas existentes por email verificado?

### 9.2 Diseño recomendado si se aprueba

1. **Módulo**: `src/features/portal/application/...` + `infrastructure/integration/google` (o `platform/auth/social` si también aplica a usuarios internos).
2. **Flujo ID token**:
   - El frontend completa OAuth con Google y obtiene un ID token; lo envía a `POST /auth/portal/social/google` (ruta a definir según contrato con frontend).
   - Backend valida firma, `aud`, `iss`, `exp` y `email_verified` mediante un puerto `SocialIdentityVerifier` y adaptador Google (framework client/reqwest; cachear JWKS).
   - Nunca confiar en el email enviado por el cliente sin verificación del token.
3. **Vinculación**:
   - Tabla nueva `customer_social_identities` (o equivalente): `id`, `customer_id`, `provider`, `provider_user_id`, `email`, `linked_at`, unique `(provider, provider_user_id)`.
   - Si existe identidad → login. Si no existe y el email verificado coincide con un cliente activo → vincular con consentimiento explícito (no auto-vincular silenciosamente a ciegas). Si no hay cliente → decidir si se auto-crea (requiere reglas de negocio) o se rechaza.
   - Emitir los mismos JWT de portal (`PORTAL_CUSTOMER`) que el login actual; reutilizar `issue_access_token`/refresh tokens.
4. **Seguridad y auditoría**:
   - Rate limiting en el endpoint; errores genéricos; no revelar si el email existe.
   - Registrar evento de auditoría de login/vinculación.
   - Los flujos de redirect con cookies requieren `state` firmado y verificación de redirect URI; si se puede evitar, preferir ID token.

### 9.3 Archivos y tests (cuando se apruebe)

- Nuevos: módulo social, puerto verificador, adaptador Google, migración de identidades, tests.
- Tests con verificador fake: token válido/inválido/expirado/audiencia incorrecta; email no verificado; cliente inexistente; identidad ya vinculada; vinculación y desvinculación; JWT emitido compatible con portal.
- Prueba manual con Google real en staging.

### 9.4 Criterios de aceptación

- [ ] Flujo aprobado documentado con contrato frontend.
- [ ] Validación estricta del token y linking seguro.
- [ ] Auditoría y rate limiting activos.

---

## 10. Descartados y motivos

| Subsistema | Motivo de no adopción |
| --- | --- |
| ORM, modelos, relaciones | La app es hexagonal con dominio propio y SQL explícito (~85 tablas, reportes y proyecciones). Introducirlo crearía doble fuente de verdad y perdería control de queries y `EXPLAIN`. Un modelo `User` además no representa `customers` del portal ni `JwtUser`. |
| `#[policy]` | El RBAC propio (`access_service`, permisos por código, roles, departamentos, `SYSTEM_ADMIN`, ownership de portal) es más expresivo. Policies del framework se atan a modelos ORM y duplicarían reglas. |
| Session | API stateless con JWT y refresh tokens en PostgreSQL; sin cookies de sesión ni vistas con sesión. |
| Broadcasting | Sin requisito de tiempo real/websockets; notificaciones son persistidas y consultadas por API. |
| Email verification del framework como reemplazo | Asume modelo `User`/rutas/páginas del framework; el módulo actual ya implementa tokens, expiración, cooldown y confirmación sobre tablas propias. Solo se reutiliza el mailer (Fase 1). |
| Notifications del framework como reemplazo del módulo | La tabla/preferencias/API propias forman parte del contrato actual; el framework se usa solo como transporte de canales (Fase 5). |

---

## 11. Variables de entorno nuevas o relevantes

| Variable | Uso | Local/dev | Tests | Producción |
| --- | --- | --- | --- | --- |
| `MAIL_MAILER` | Driver de correo | `log` | `log` | `smtp`/`resend` |
| `MAIL_FROM_ADDRESS` / `MAIL_FROM_NAME` | Remitente | valor local | valor test | valor real |
| `RESEND_API_KEY` | API key Resend (si aplica) | vacío | vacío | secreto |
| `APP_FRONTEND_URL` | Base del enlace de verificación | `http://localhost:4200` (ajustar) | valor dummy | URL real |
| `QUEUE_CONNECTION` | Driver de cola | `database` (con worker) | `sync` | `database`/`redis` |
| `REDIS_*` | Si se aprueba plan Redis | según plan | no | según plan |
| `CACHE_STORE` | Store de cache | `memory`/`database`/`redis` | `memory` | `redis`/`database` |
| `FILESYSTEM_DISK` | Disco de storage | `local` | `local` | `local`/`s3` |
| `AWS_*` | Si storage=S3 | vacío | vacío | secretos |
| `SMS_SENDER` / `SMS_FROM` / `TELNYX_*` | Canal SMS | `log` | `log` | Telnyx (si se aprueba) |
| `APP_TIMEZONE` (si se agrega) | Scheduler | config local | UTC/test | zona de negocio |

Nunca commitear secretos reales; `.env.example` solo con placeholders.

---

## 12. Migraciones nuevas previstas

Todas forward-only, en `database/migrations/` con timestamp posterior a las existentes:

1. `*_create_queue_tables.rs` — tablas del subsistema de colas del framework (Fase 2).
2. `*_create_cache_tables.rs` — solo si `CACHE_STORE=database` (Fase 4).
3. `*_create_social_identities.rs` — solo si se aprueba Fase 6.

No se modifican migraciones existentes ni se cambia el esquema de tablas de negocio.

---

## 13. Estrategia de pruebas

- **Fakes del framework**: `mail::fake()` (Fase 1), `queue::fake()` (Fase 2), fakes de cache/storage (Fase 4), `notification::fake()` (Fase 5), verificador social fake (Fase 6).
- **Tests directos** de listeners/jobs/acciones de consola, además de HTTP feature tests cuando cambie el contrato de algún endpoint.
- **Tests de integración Docker** para worker/scheduler y envío real en staging, no en `cargo test`.
- **Regresión**: `cargo test` completo (548+ tests actuales), `cargo clippy --all-targets`, `cargo fmt --check`.
- **Verificación de seguridad**: permisos revocados no quedan cacheados; tokens/enlaces no aparecen en logs; errores no filtran secretos.

---

## 14. Orden de ejecución y estimación relativa

| Fase | Depende de | Esfuerzo |
| --- | --- | --- |
| 1. Mail + verificación | — | M |
| 2. Queue + worker + listener en cola | Fase 1 (opcional, para mails en cola) | M |
| 3. Scheduling + commands | Fase 2 (para despachar jobs) | S–M |
| 4. Cache + Storage | Fase 2 si cache usa worker/Redis; storage independiente | M |
| 5. SMS notifications | Fases 1 y 2 (canales + cola) | M |
| 6. Social login | Decisión de negocio | M–L |

Orden recomendado: **1 → 2 → 3 → 4 → 5 → (6 condicional)**. Cada fase debe cerrar con tests y verificación Docker antes de pasar a la siguiente.

---

## 15. Riesgos y mitigaciones

| Riesgo | Mitigación |
| --- | --- |
| Worker y API compilan en el mismo `target` y bloquean Cargo | Volumen `cargo_target_worker` separado o imagen compilada |
| Cola en `sync` sin querer (tests o prod) | Mantener `sync` solo en tests; revisar env efectivo en arranque y logs; smoke test de worker |
| Pérdida de avisos si el worker está caído | Los jobs quedan en tabla hasta ser consumidos; alertar por antigüedad de `jobs`/`failed_jobs` |
| Cache de permisos obsoleto tras revocar acceso | Invalidación en todas las mutaciones + TTL corto; test específico; si no se garantiza, no cachear |
| Envío de correos/SMS a usuarios equivocados | Enlaces con token de un solo uso y expiración; verificación de email del proveedor; límites y catálogo de eventos SMS |
| Fuga de tokens en logs | `MAIL_MAILER=log` solo local/test; redacción en logs de producción |
| SMTP/Resend/Telnyx caído rompe flujo principal | Entrega asíncrona en cola; fallo no revierte la operación de negocio; reintentos |
| Social login como vector de account takeover | Validar token del proveedor, exigir email verificado, vinculación explícita, auditoría y rate limiting |
| Módulo no compilado y macro ignorada | Checklist de `mod.rs`/`lib.rs` en cada fase; verificar que `#[command]`/job aparecen en la CLI/worker |
| Cambio de storage rompe archivos existentes | Puerto común, pruebas de regresión de uploads/descargas y comando de migración de archivos antes de cambiar de disco |

---

## 16. Rollback

- **Mail**: cambiar `MAIL_MAILER=log` desactiva envío real sin desplegar código; el puerto permite volver al adaptador anterior.
- **Queue**: volver a `QUEUE_CONNECTION=sync` y retirar el servicio `worker`; los jobs pendientes en `jobs` pueden procesarse o limpiarse; el comportamiento síncrono previo se recupera.
- **Scheduling/commands**: retirar el servicio `scheduler`/cron; los comandos no afectan el tráfico HTTP.
- **Cache**: volver a `CACHE_STORE=memory` y desactivar el decorador; no hay datos de negocio en cache.
- **Storage**: mantener el adaptador local anterior y `FILESYSTEM_DISK=local`; archivos no se mueven hasta que el nuevo adapter esté validado.
- **SMS/Social**: desactivar canales por preferencia/configuración; las rutas nuevas de social login pueden quedar ocultas hasta aprobación.

---

## 17. Decisiones abiertas

- [ ] Proveedor de correo para staging/producción: SMTP genérico, Resend u otro.
- [ ] Variable y formato del enlace de verificación (`APP_FRONTEND_URL` + ruta del frontend).
- [ ] ¿El registro de usuario dispara verificación inmediata o requiere acción manual?
- [ ] Driver de cola: **A) `database`** (recomendado para empezar) o **B) Redis** (con `docs/REDIS-IMPLEMENTATION.md`).
- [ ] Estrategia de scheduler: servicio `scheduler` con `schedule:work` o cron del host.
- [ ] Cache de permisos: ¿se implementa en Fase 4 o se difiere si no hay evidencia de costo?
- [ ] Storage: ¿se necesita S3/multi-disco en el corto plazo o se mantiene local?
- [ ] SMS: eventos autorizados, proveedor (Telnyx) y opt-in.
- [ ] Social login: ¿se necesita? ¿portal o usuarios internos? ¿Google ID token? ¿auto-registro?

---

## 18. Checklist de aprobación

- [ ] Aprobar fases 1–5 (mail, queue, scheduling/commands, cache/storage, SMS).
- [ ] Aprobar o diferir Fase 6 (social login).
- [ ] Confirmar driver de cola (database vs Redis).
- [ ] Confirmar proveedor de mail y URL de verificación.
- [ ] Confirmar si storage requiere S3 ahora o solo unificar el adaptador local.
- [ ] Confirmar que no se implementa ORM/policies/session/broadcasting.
