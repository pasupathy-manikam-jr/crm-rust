# OricCRM (Laravel for Rust)

A port of the PHP OricCRM (Laravel 13 + Inertia 3 + React 19) to Laravel for Rust. The React frontend in
`resources/js` is the PHP app's, unchanged; only the backend is rewritten. `PORTING.md` tracks what is done.

## Porting rules

- The PHP source is the spec: match its props, URLs, validation messages and behaviour so the pages work as is.
  Its Wayfinder route helpers are checked in as static files (`resources/js/{routes,actions,wayfinder}`); a new or
  renamed route needs the matching helper edited by hand.
- Records are visible by owner: admin sees all, a sales manager their team (own only without a team), a rep their own
  (`User::visible_owner_ids`). Route model binding does no scoping, so check visibility and `deleted_at` (soft
  deletes are manual) in every handler and answer 404.
- Instants are stored as UTC `timestamp`s; "today", month boundaries and wall-clock input go through `src/clock.rs`
  (APP_TIMEZONE, Asia/Kuala_Lumpur).
- The app may run under a subfolder (APP_PATH_PREFIX=crm-rust on staging): redirect with `Redirect::route` /
  `laravel::url::route`, never a hard-coded `Redirect::to("/path")`.
- Translations: `crate::i18n::t("English text")` with the PHP app's `lang/*.json` dictionaries.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests`).
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands.
- `src/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — Rust migrations (MySQL).
- `src/crm/` — Behaviour shared by the CRM record types (record type aliases, activity presenter).
- `src/clock.rs`, `src/i18n.rs` — Business time zone and translations.
- `scripts/deploy.sh`, `scripts/watchdog.sh` — Staging deploy (see README).
- `resources/js/pages/` — Inertia React page components.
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
