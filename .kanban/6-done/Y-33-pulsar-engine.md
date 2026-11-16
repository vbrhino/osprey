---
id: Y-33
title: Pulsar engine: profile, token, worker, read-only gate
type: build
complexity: hard
depends_on: [Y-32]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a CE developer, I want a Pulsar profile that connects to a broker's admin REST with a service account, strictly read-only, so that Osprey can browse Pulsar next to my databases.

## Scope

- `Kind::Pulsar` (display `Pulsar`, glyph `icons::BROADCAST` U+E0F2, default port 8080) and every site the compiler lists
- profile: admin URL (`http://host:port` or https), optional tenant/namespace filter, auth `None` or `Service account` (issuer URL, client id, client secret in the credential store, audience default `pulsar`); paste a `credentials.json` to fill them
- token: `POST <issuer>/access_token` (form, basic auth, `grant_type=client_credentials`, `audience`) with ureq; kept in memory until 60 s before `expires_in`, then minted again; a 401 from the broker mints once more, then reports
- `pulsar::worker` thread, `pulsar::protocol`, `pulsar::readonly`: an allow list of (GET, path pattern, allowed query keys) that fails closed; the worker refuses every non-GET before any socket
- connect banner `Pulsar <version>` from `/admin/v2/brokers/version`

## Out of scope

- topic tree, message browser, stats view (Y-34..Y-36)
- own-identity login
- binary protocol / `pulsar` crate
- SOCKS proxy

## Acceptance criteria

- [x] test: the allow list accepts each of the 15 GETs of the analysis §4 and refuses: any POST/PUT/DELETE, `/admin/v3/...`, `.../subscription/x/position/1` (peek), `?checkAllowAutoCreation=true`, `?getPreciseBacklog=true`, `?subscriptionBacklogSize=true`, `?authoritative=true`, an unknown path
- [x] test: token minting against a local fake issuer (TcpListener) sends basic auth + the form fields, caches the token, mints again after expiry and once after a 401; the secret never appears in an error, log or `Debug` (`***`)
- [x] test: pasting a `credentials.json` fills issuer, client id and secret; the secret goes to the credential store, not the profile row
- [x] live: connect to the local broker shows `Pulsar 4.0.4`; a wrong URL fails with the host in the message, within the connect timeout
- [x] a profile with `Kind::Pulsar` round-trips through the store and export/import (secret only when sealed)
- [x] `cargo tree` shows no new crypto crate family and no `native-tls`/OpenSSL

## Artifacts

- brief (= plan): `.kanban/briefs/Y-33.md`
- design: `.kanban/architecture.md` (section "Object tree views")
- renders: https://claude.ai/artifact/4yBTFVL3HsyTzoZ9pgxFoX
- reports: `.kanban/reports/Y-33-*.md`

## Log

- 2026-11-16 `1-requirement` — owner 2026-11-16: "service account route dan maar voor pulsar" after Z-02 (`~/Agent/ce/mssql-ui/pulsar-analysis.md`: admin REST v2 over ureq, OAuth2 client_credentials, allow list).
- 2026-11-16 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-16 `3-review-plan` — accept.
- 2026-11-16 23:03 kanban-flow: implement on local
- 2026-11-16 23:53 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-17 00:00 overseer: functional accept — functional accept: Kind::Pulsar profile (URL, scope, service account, credentials.json paste, secret in the credential store), token minted with basic auth, cached, re-minted after expiry and once after a 401, secret shown as *** in Debug and never in errors; worker sends GET only after the allow list (peek, auto-creation, precise backlog, authoritative refused); live 7 green against the local broker; no native-tls/OpenSSL; 1790 unit green. → 6-done
