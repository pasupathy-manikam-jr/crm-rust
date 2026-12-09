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
  (lead sources/statuses use the PHP enum values)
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
- ✅ Accounts, contacts, leads: list (search, owner, sort, `cf_*` filters, `custom:<key>` sort), create (duplicate
  warning toast), show with tabs, update, soft delete (an account's contacts keep going without it); lead convert
  (new/existing account, contact, optional deal, one locked transaction, twice → error toast)
- ✅ Deals: board (closed > 90 days drop off) and list, create/show/update/delete, `PATCH /deals/{deal}/stage`;
  probability and `closed_at` follow the stage in `Deal` model hooks
- ✅ Activities: My tasks tabs + counts, calendar (whole weeks, Monday first), log/edit/delete, done toggle,
  reschedule (keeps the time, 09:00 if none); notes (author or admin deletes); attachments (`local` disk,
  `attachments/<type>`, pdf/office/images/txt/zip ≤ 10 MB, download only while the record is visible; uploader or
  admin deletes, file removed too); history tab; `POST /emails` (30/min, from the user's name, reply-to the user,
  logged as a done email activity)
- ✅ Audit log written by the handlers (`created`/`updated`/`deleted`, `{field: [old, new]}`, `custom:<key>`)
- ✅ Custom field values on records: validated per field, stored typed, kept when the field is deactivated
- 🟡 Differences from PHP: a form's rules that depend on the user (owner, visible account/contact/record, custom
  fields) run only once its own fields decode, so a form missing a required field shows those errors first and
  the rest on the next submit (the pickers only offer valid choices). Audit is written by the handlers, not model
  events, so bulk updates (an account's contacts losing their account on delete) are not logged, as in PHP. The
  reschedule toast's date ("7 Oct") isn't translated. Activity CRUD isn't audit-logged (PHP didn't either).
- ⬜ Saved views, search, CSV import/export, duplicates + merge, reports
- ⬜ Custom field admin page, products, users, teams, holidays, web forms (+ public submit)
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
