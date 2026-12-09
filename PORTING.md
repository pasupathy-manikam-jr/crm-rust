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
- ✅ Seeder: demo cases (4 per login: one past its SLA, one resolved) and contracts (2 per login: one inside its
  renewal window), deterministic picks instead of PHP's random accounts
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
  is **queued**, so staging needs a `queue:work` process (kept up by `watchdog.sh`) for the log driver to see it.
- ✅ Settings: /settings → profile, profile edit/update (email change clears `email_verified_at`; no delete),
  security + password update (6/min, signs out other sessions), appearance, user guide, API tokens page
  (index/store 10/min/destroy; Sanctum format `{id}|{40 chars}`, sha256 hex stored, `tokenable_type`
  `App\Models\User`). Sanctum's optional `token_prefix` + crc32 suffix is not added (PHP default prefix is empty;
  the suffix is only for secret scanners). The tokens are checked by the REST API's guard (below).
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
- ✅ Saved views (`POST /saved-views`, `DELETE /saved-views/{view}`: own views only, same name replaces, only the
  list query keys are kept)
- ✅ Global search (`GET /search?q=`, JSON): leads, contacts, accounts, deals, cases (number/subject), contracts; 5 per
  type, phone matched on digits, by visibility; case and contract results link to their pages via `route!`.
- ✅ Reports (`GET /reports`, `format=csv`): leads, deals, quotes, accounts, contacts, activities, by visibility.
  "Month added"/"Month created" groups and the from/to range use the business time zone (instants are stored as UTC;
  PHP stored local times, so the results match).
- ✅ Find duplicates + merge (`/duplicates/{accounts,contacts,leads}`, `POST .../merge`): one locked transaction; moves
  activities, notes, files, contacts, deals, quotes, cases, contracts and lead conversion links (all on tables, so
  nothing is left for the quotes/cases/contracts ports). As PHP's model hooks did, the survivor gets an `updated`
  entry and the others a `deleted` one, besides `merged`.
- ✅ CSV export/import (`/export/{type}`, `/import/{type}`, accounts/contacts/leads): list filters on export,
  5,000 rows, per-row errors (first 20 flashed as `importSkipped`), yes/no custom fields round-trip, imported records
  get a `created` history entry. Differences: the email and URL checks are looser than PHP's validators (an `@` with
  text either side; `http(s)://` and a host); the upload is accepted by its `.csv`/`.txt` name (PHP sniffed the
  content); custom field values are stored typed, as the record forms store them; the export is built in memory.
- ✅ Admin: custom fields (`/custom-fields`, key from the label, numbered on repeats; record and field type fixed
  once created; dropdown choices one per line; delete wipes the values), users (role, team, "none" = no team,
  blank password keeps it, no removing your own admin role, no deleting yourself or a record owner), teams
  (unique names, members keep going without), holidays (+ business hours from `CRM_WORK_*`) behind
  `can_manage_users`; products and web forms behind `can_manage_catalog` (403 like PHP's `can:` middleware)
- ✅ Public web form submit `POST /f/{token}` (no login/CSRF, 10/min, honeypot `website_url`, lead + note + count,
  thank-you page, the form's redirect, or `{ok: true}` for JSON)
- 🟡 Differences from PHP: a custom field's key is `label.ascii().slug_with("_")` (PHP `Str::snake`: "VIP level" was
  `v_i_p_level`, now `vip_level`; punctuation is dropped). A too-long dropdown choice is reported on `options`, not
  `options.N`.
- ✅ Quotes: list (search by number, owner, status, sort), create (prefilled from `?deal=`), show, edit/update (clears
  the approval decision), soft delete, `PATCH /quotes/{quote}/status` (not to `pending_approval`), `POST
  /quotes/{quote}/approval` (admins and the owner's team managers, never the owner; rejection needs a reason; the
  owner is mailed, sent synchronously as PHP did). Numbered `Q-<year>-0001` in a `creating` hook (business-time-zone
  year, deleted quotes keep theirs); lines and totals recomputed in cents, half up. A quote waiting for approval is
  403 on edit/update/status. The print view is the show page's browser print, as in PHP.
- 🟡 Differences from PHP: the "Add at least one line." / "Describe
  this line." messages are English only (attribute messages; "Quantity must be more than 0." and the approval reason are translated).
  A form missing a top-level field shows its user-dependent errors (visible account/contact/deal, owner) on the next
  submit, as for the other record forms.
- ✅ Support cases (`/cases`, `PATCH /cases/{case}/status`): numbered `C-<year>-0001` per local year (deleted cases
  keep theirs), SLA due time from priority (urgent 4 working hours, high 1 / normal 3 / low 5 working days) counted
  in working time from opening (`CRM_WORK_*` days and hours, holidays skipped; every hour counts with
  `CRM_SLA_BUSINESS_HOURS=false`), recomputed when the priority changes (and re-armed for escalation if back in the
  future); resolved/closed stamp `resolved_at`, reopening clears it (`SupportCase` hooks). List: active by default,
  `status=breached`, status and priority filters, soonest due first; `?new=1&account=&contact=` prefill.
  `cases:escalate` every 15 min (without overlapping) marks open breached cases escalated once and mails the owner
  and the managers of the owner's team.
- ✅ Contracts (`/contracts`, `POST /contracts/{contract}/renew`): `status=expiring` (active, ending within 60 days),
  a new end date or notice period clears `reminded_at` (`Contract` hooks), renew opens one deal in the first open
  stage (row-locked, 409 on a second try). `contracts:remind` daily at 07:10 business time adds a "Renew <name>" task
  (a week before the end, 09:00, not before today), mails the owner, and expires active contracts past their end.
- 🟡 Differences from PHP: the escalation and renewal emails are plain-text mails (`laravel::mail`, sent
  synchronously in the recipient's language, with the page URL) rather than Laravel notifications rendered in the
  HTML mail layout, and the dates in them aren't translated ("8 Oct 2026, 2:00 pm"). The command status lines go to
  stderr (`console.info`). Renewing writes one `updated` history entry (status and renewal deal) where PHP wrote two.
  `contracts:remind` is scheduled hourly at :10 and runs when the business-time hour is 7 (the scheduler is UTC);
  `without_overlapping` on `cases:escalate` needs a shared cache store (`CACHE_STORE=database`) to coordinate across
  `schedule:run` processes.
- ✅ Workflow rules (`/workflows`, admins): modules lead/contact/account/deal/case/contract/quote, events
  created/updated/saved, the 8 operators, actions set field / create task (due N days ahead at 09:00 business time) /
  send email (owner, record's contact or an address; `{field}`, `{url}`, `{owner}` placeholders) / require approval
  (a draft quote with no decision → `pending_approval`, `QuoteApproval` to `Quote::approvers()`). Rules fire from
  model events (`src/listeners/records.rs`) on every single-record write — forms, web form submissions, imports,
  console commands, the API — and run once after the transaction commits, merged per record ("created" wins), never
  re-triggered by their own actions; each failing action is reported, `runs_count` counts matches.
- 🟡 Differences from PHP: rules run in the request after commit, not on a queue (as PHP's after-commit callback did).
  A record's soft delete (`deleted_at` set) doesn't run "updated" rules. Merging duplicates writes with bulk queries, so
  it tells the webhooks and runs the rules by hand afterwards (survivor `updated`, the others `deleted`).
- ✅ Webhooks (`/webhooks`, admins; `POST /webhooks/{webhook}/test` pings synchronously): events
  `<type>.<created|updated|deleted>` for the six record types, `SendWebhook` queued job (3 tries, backoff 1 and 5
  minutes, 10 s timeout, no redirects, `X-OricCRM-Event`, `X-OricCRM-Signature: sha256=<hmac>`, `User-Agent
  OricCRM-Webhook/1`), outcome kept in `last_status`/`last_error`/`last_sent_at`, secret 48 hex chars stored with the
  app's encrypter (PHP `encrypted` cast). Private, loopback, link-local and reserved addresses are refused on save
  and before each send unless `WEBHOOKS_ALLOW_PRIVATE=true`. Payload `{event, occurred_at, data}` with `data` the
  API's record resource. A soft delete is sent as `deleted`.
- 🟡 Differences from PHP: `occurred_at` is in the business time zone (`+08:00`) rather than the app's UTC. A failed
  delivery under the sync queue is recorded and reported instead of failing the save. The private-address check
  isn't pinned to the connection (DNS rebinding between check and send is possible).
- ✅ REST API v1 (`/api/v1`): Sanctum tokens from Settings → API tokens as Bearer (`{id}|{secret}` or bare secret;
  expired tokens and `last_used_at` handled), `read` for GET, `write` for POST/PUT/PATCH/DELETE (403), 120/min per
  user (`api` bucket), 401 JSON without a valid token. `GET /me`; leads, contacts, accounts, deals, cases, contracts
  index/show/store/update/destroy, scoped to the token user's visibility (404). Index: `search`, `updated_since`,
  `owner_id`, `status` (leads/cases/contracts), `stage_id` (deals), `per_page` ≤ 100, oldest first, Laravel resource
  collection shape (`data`, `links`, `meta`). Writes go through the web forms' validation; store defaults `owner_id`
  to the token user (201); update keeps unsent fields (custom fields merge key by key); destroy soft deletes (204).
- 🟡 Differences from PHP: invalid list filters are ignored instead of 422. A request missing a typed field (say
  `last_name`) reports only those errors first, then the rule-based ones (`status`) on the next try, as the web forms.
- ✅ Mailboxes (`/mailboxes`, `can_manage_users`; `POST /mailboxes/{mailbox}/test` and `/sync`, 10/min): password
  stored as PHP's `encrypted` cast (`Encrypted<String>`, Laravel `encryptString` format), never sent to the page, blank
  keeps it on edit. `mail:sync [--mailbox=ID]` every five minutes without overlapping: IMAP over TLS (`ssl`), STARTTLS
  (`tls`) or plain, folder opened read-only and bodies fetched with `BODY.PEEK` (left unread), UIDs above `last_uid`
  (the first run looks at the last day), 50 per run. Filing as PHP's `ProcessIncomingEmail`: duplicates skipped by
  Message-ID, allow/block domain lists, sender matched to a contact (else an open lead); "create cases" threads by
  In-Reply-To/References or a `C-YYYY-NNNN` subject number (note on the case, reopening it), else opens a case owned by
  the contact's owner or the mailbox owner, with the attachments (≤ 20 MB) on the `local` disk; done email activity on
  the case/contact/lead; failures kept in `last_error`.
- ✅ Inbox (`/inbox`, `can_manage_catalog`; tabs unknown senders / quote drafts / cases / AI failed / all, this month's
  AI usage), `POST /inbox/{email}/lead` (409 once linked), `POST /inbox/{email}/retry` (409 unless failed/skipped).
- ✅ Draft quotes from email: queued `ExtractQuoteFromEmail` (3 tries, 60 s / 300 s backoff, `failed` → `ai_status`
  failed) calls the Anthropic Messages API through the framework HTTP client with PHP's forced `record_quote_request`
  tool; `ANTHROPIC_API_KEY` (skipped without), `ANTHROPIC_MODEL` (default `claude-sonnet-5-5`, as PHP),
  `ANTHROPIC_{INPUT,OUTPUT}_COST_PER_MTOK`. The quote page's `sourceEmail` is filled.
- 🟡 Tested with fakes only: IMAP through the `ImapInbox::fake` service and Claude through `client::fake()`; neither has
  been run against a real mail server or the real Anthropic API. Differences from PHP: certificates are checked against
  the Mozilla roots built into the binary (`webpki-roots`), not the server's CA bundle; References are stored as
  `<id> <id>` (PHP kept the raw header); the HTML-only body is mail-parser's text rendering (PHP `strip_tags`). Like
  password reset mail, extraction needs a `queue:work` process on staging (kept up by `watchdog.sh`). Case and lead
  creation write history entries (as PHP's model hooks did) and fire workflow rules/webhooks through the model events.
  Staging uses the log mail driver (the PHP staging .env has MAIL_MAILER=log too).

## Deploy

- ✅ CI (fmt, clippy, tests on MySQL, frontend types/lint/build), Release workflow (zigbuild glibc 2.28 bundle)
- ✅ `scripts/deploy.sh` (releases/<sha>, `current`, rollback), `scripts/watchdog.sh` (server, scheduler, queue worker)
- ⬜ First deploy — blocked on the proxy above
