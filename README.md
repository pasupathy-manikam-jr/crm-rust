# OricCRM — Laravel for Rust

A port of [OricCRM](https://github.com/pasupathy-manikam-jr/crm) (Laravel 13, Inertia 3, React 19) to
[Laravel for Rust](https://laravel.com/rust). The React frontend is the original; the backend is rewritten in Rust.
Progress is tracked in [PORTING.md](PORTING.md).

## Run locally

Needs Rust, Node 24 and MySQL 8.

```bash
cp .env.example .env            # set DATABASE_URL, then:
cargo run -- key:generate
cargo run -- migrate
cargo run -- db:seed            # demo logins below, stages, products, sample records
npm ci && npm run build         # or `npm run dev` for Vite + the server with reload
cargo run -- serve              # http://localhost:8202
```

Demo logins (password `Zx123456`): `admin@example.com`, `manager@example.com`, `rep@example.com`.
Set `DEMO_LOGINS=true` to offer them on the sign-in page (never on a live server).

Checks (what CI runs): `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`
(needs a MySQL user that may create databases), `npm run types:check`, `npm run check`, `npm run build`.

## Staging

Target: `https://ui.staging.oriclabdev.com/crm-rust`, app on `127.0.0.1:8202` on the staging box, served from
`~/crm-rust/current`. Nothing is built on the server: the Release workflow builds the glibc 2.28 binary and the
assets (with `APP_PATH_PREFIX=crm-rust`) into an artifact.

- Deploy: `scripts/deploy.sh` (default `origin/main`) — downloads the artifact on the server into
  `releases/<sha>`, runs migrations, points `current` at it and restarts the server.
- Roll back: `scripts/deploy.sh <older-sha>` (the last 3 releases stay on the server).
- Process: linger is off for the account, so there is no systemd user service; cron runs `~/crm-rust/watchdog.sh`
  `@reboot` and every minute, keeping three processes up: `serve`, `schedule:work` (cases:escalate, contracts:remind,
  mail:sync) and `queue:work` (webhooks, AI quote drafting). Logs in `storage/logs/{server,scheduler,queue}.log`.
- Apache: `~/ui.staging.oriclabdev.com/public/crm-rust/.htaccess` proxies the path to the app with a `[P]` rule.
  **This host currently answers 403 to `.htaccess` `[P]` rules**, so the proxy needs a server-side change first
  (see PORTING.md, "Blocked").
