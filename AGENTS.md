# Laravel for Rust Application

This is a full-stack Laravel for Rust application with an Inertia + React + TypeScript + Tailwind frontend.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, central route registration, and middleware.
- `src/features/` — Business modules grouped by feature (`analytics`, `catalog`, `finance`, `inventory`, `partners`, `platform`, `portal`, `procurement`, `sales`).
- `src/features/<module>/**/infrastructure/web/routes.rs` — Module-local route definitions; there is no root `src/routes/`.
- `src/features/<module>/**/infrastructure/web/` — Controllers and HTTP adapters.
- `src/features/<module>/**/application/` — Use cases, DTOs, mappers, ports, and module-local listeners.
- `src/features/<module>/**/domain/` — Domain entities, value objects, repository traits, domain services, and module-local events.
- Credit/debit notes and invoice returns are child entities of the `invoices` aggregate; purchase returns are child entities of the `purchases` aggregate. Their HTTP routes are nested under `/invoices/{invoiceId}/...` and `/purchases/{purchaseId}/...`.
- `src/config/` — Global CORS, database, and typed environment settings.
- `src/events/`, `src/listeners/`, `src/models/` — Not used at root; events and listeners belong to their owning business module (for example `src/features/platform/notifications/`).
- `database/migrations/` — Forward-only Rust migrations; `database/seeders/` — Native seeders.
- `src/shared/infrastructure/report/` — Shared PDF/XLSX renderers, branding, and report messages.
- `.opencode/agent/` — Project agents (`master-rust-architecture`, `master-documentation`, `master-security`).
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- **Controllers must contain no logic**: they are thin HTTP adapters that extract transport inputs, call one application use case/service, map errors, and return the response. Business rules, SQL, calculations, multipart/file parsing, storage and orchestration belong in `application/` use cases/services; transport-only helpers go in `infrastructure/web/*_controller_helpers.rs`, never inside `*_controller.rs`.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.
