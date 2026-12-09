# Porting checklist

Source: `pasupathy-manikam-jr/crm` (PHP). Spec = the PHP controllers, models, requests and tests; the React pages are
reused as is. ✅ done and tested · 🟡 partly done · ⬜ to do.

## Blocked

- **Staging proxy.** Apache on the staging box answers `403 Forbidden` to any `.htaccess` `RewriteRule ... [P]`
  (checked 2026-12-09 with a listener on 127.0.0.1:8202 that answered locally; plain rewrites and `RequestHeader`
  work). Needs a server-side fix (e.g. allow proxying to 127.0.0.1:8202 for this vhost/path in WHM's Apache
  include, or a ProxyPass for `/crm-rust`). Until then nothing is deployed. The `.htaccess` is in place.
- **Linger is off** for the staging account, so the server is kept up by cron (`@reboot` + a per-minute watchdog)
  instead of a systemd user service.

## Foundation

- ✅ Laravel for Rust 0.3 skeleton, MySQL, migrations for every PHP table (spatie roles → `users.role`)
- ✅ Subfolder support: APP_PATH_PREFIX nests the routes, SESSION_PATH, asset URLs in the root view
- ✅ Locale: user → cookie → Accept-Language; `lang/ms.json`, `lang/zh_CN.json`; `POST /locale`
- ✅ Shared props (name, locale(s), translations once-prop, currency, savedViews, customFields, auth.can,
  dueActivities, breachedCases, sidebarOpen)
- ✅ Seeder: demo logins (Zx123456), team, stages, products, sample accounts/contacts/deals/leads/activities/notes
- ⬜ Seeder: demo cases and contracts (with those modules)
- ⬜ Validation messages in ms / zh_CN (the framework's messages are English)

## Auth and settings

- ✅ Login (5/min throttle per email+IP, remember me, demo logins), logout, welcome page
- ✅ Two-factor (Fortify, confirm + confirmPassword): enable/confirm/disable, QR code, secret key, recovery codes
  (+ regenerate), login challenge (code or recovery code, 5/min per challenged user), Fortify's
  `ensureStateIsValid` on the security page. Secrets/codes stored as Fortify stores them (serialized + encrypted).
- ✅ Confirm password (3 h timeout), confirmed-password-status, `require_password` on /settings/security and the
  2FA endpoints (423 for JSON)
- ✅ Forgot / reset password on the framework's `Passwords` (cache-stored tokens, 60 min, built-in
  `ResetPasswordEmail`). Differences from PHP: an unknown email gets the same "We have emailed your password reset
  link." answer (PHP shows "We can't find a user…"), and a repeat request within 60 s is silently skipped. The mail
  is **queued**, so staging needs a `queue:work` process (not in `watchdog.sh` yet) for the log driver to see it.
- ✅ Settings: /settings → profile, profile edit/update (email change clears `email_verified_at`; no delete),
  security + password update (6/min, signs out other sessions), appearance, user guide, API tokens page
  (index/store 10/min/destroy; Sanctum format `{id}|{40 chars}`, sha256 hex stored, `tokenable_type`
  `App\Models\User`). Sanctum's optional `token_prefix` + crc32 suffix is not added (PHP default prefix is empty;
  the suffix is only for secret scanners). The API guard itself is still ⬜ (REST API below).
- ⬜ Fortify's own reset-link / 2FA status strings aren't in `lang/*.json` yet (shown in English)

## CRM

- ✅ Dashboard (pipeline, weighted, won this month, win rate, new leads, my due tasks, closing soon; by visibility)
- ⬜ Leads (list/filters/sort/custom fields, create, show with tabs, update, delete) + convert
- ⬜ Deals (+ stage move / board), accounts, contacts
- ⬜ Activities (list, calendar, reschedule, done), notes, attachments, history, emails
- ⬜ Saved views, search, CSV import/export, duplicates + merge, reports
- ⬜ Custom fields, products, users, teams, holidays, web forms (+ public submit)
- ⬜ Quotes (+ items, status, approvals)
- ⬜ Support cases with SLA (business hours, holidays) + `cases:escalate` every 15 min
- ⬜ Contracts (+ renew) + `contracts:remind` daily 07:10
- ⬜ Workflow rules
- ⬜ REST API v1 (tokens with read/write abilities) + webhooks (queued, signed)
- ⬜ Mailboxes, inbox, email-to-case (`mail:sync`); staging uses the log mail driver (the PHP staging .env has
  MAIL_MAILER=log too)

## Deploy

- ✅ CI (fmt, clippy, tests on MySQL, frontend types/lint/build), Release workflow (zigbuild glibc 2.28 bundle)
- ✅ `scripts/deploy.sh` (releases/<sha>, `current`, rollback), `scripts/watchdog.sh`
- ⬜ First deploy — blocked on the proxy above
