---
id: Z-02
title: Analysis - Pulsar as an Osprey datasource (access, auth, API, read-only)
type: evidence
complexity: standard
depends_on: []
---

## Story

As a CE developer, I want to browse Pulsar topics, subscriptions, backlogs and messages in Osprey next to SQL Server, Redis and Elasticsearch, so that I stop switching to the Pulsar dashboard. First find out how Osprey can reach it, as whom, and through which API, safely read-only.

## Scope

Answer, with evidence, in one document `~/Agent/ce/mssql-ui/pulsar-analysis.md` (outside the repo):

1. **Identity.** How does `pulsar-dashboard-<env>.tst.ce.acerta.io` authenticate a person (OIDC/Entra login, dashboard-side service account)? Is there a path for the owner's own identity (OAuth2 authorization code / device code against the same issuer) instead of a shared service account? Is a shared service-account credential acceptable in a tool that may go public: owner and client decision, with the options laid out.
2. **Reach.** From the WSL laptop over the VPN: which host and port (the admin REST via `pulsar-proxy.<env>.k8s.acerta.io`, the binary protocol `pulsar+ssl://…:6651`?), TLS chain, any IP allow-list. From the Mac: through the acerta-local tunnel or not at all.
3. **API.** Admin REST v2 (`/admin/v2/persistent/<tenant>/<ns>/…`: topics, partitions, stats, subscriptions, `examinemessage`, peek) versus the binary protocol (Rust `pulsar` crate: Reader API, non-durable, no ack). What each can show, its cost on the broker, and its side effects.
4. **Read-only guarantee.** List every call Osprey would make. It must never produce, create a durable subscription, skip, reset, unload or delete. Explain how the app enforces that itself (the same principle as SQL read-only), not relying on the account's rights.
5. **Rust libraries.** Maturity, licence, OAuth2 `client_credentials` support, TLS (rustls, aws-lc-rs already in the build), binary size, and any clash with the pinned crates (lesson from Z-01: the sspi/crypto-common clash).
6. **Fit in Osprey.** `Kind::Pulsar`: tree (tenant → namespace → topic → partitions/subscriptions with backlog), a message browser tab (latest N, from a time, grep on payload, JSON pretty-print), a stats view. What the existing engine seam (`src/engine/`) needs. Glyph for the kind icon.
7. **Proposal.** Recommended route, open decisions for the owner, and the build cards it would take (titles + one-line scope each).

## Out of scope

- Any code in the repo.
- Any write call to a broker.
- Probing a broker without the owner present: desk research first; a live read-only check (`ce-pulsar tst …`, GET only) only after the owner says go, on `tst` only.

## Acceptance criteria

- [ ] the document answers 1–7, each claim with its source: doc URL, file path, or the read-only command and its output; secrets never printed
- [ ] the identity options name who must approve what (owner, Acerta security/platform team)
- [ ] the read-only call list is complete and each call is marked side-effect-free with its reason
- [ ] a recommendation with an estimate (S/M/L) per proposed card

## Artifacts

- prior art: hub `kb show --skill ce-pulsar` (`~/.local/bin/ce-pulsar`: admin REST, OAuth2 client_credentials from the service-account secret `<service>-ce-pulsar-calendar-service`, tenant/namespace `acerta/ce-calendar`, GET only, VPN)
- result: `~/Agent/ce/mssql-ui/pulsar-analysis.md`

## Log

- 2026-11-16 `1-requirement` — owner 2026-11-16: "Pulsar ... https://pulsar-dashboard-systst.tst.ce.acerta.io/topics .. via die manier ga jij er niet aan kunnen. Dit loopt via Service Accounts - analyze taakje op het bord." Evidence card.
- 2026-11-16 overseer: owner adds "het Pulsar Dashboard loopt via end user accounts, dus onze eigen logins"; live look at the dashboard later from home. `2-plan`: brief `.kanban/briefs/Z-02.md`, desk research on the local tier.
- 2026-11-16 local worker (863 s): `~/Agent/ce/mssql-ui/pulsar-analysis.md`. Overseer spot-checked the hub sources (service-accounts.md, machine-client-decisions.md, pulsar-oauth-credentials.md: match). `3-review-plan` — desk part accepted; waits for the owner's live look at the dashboard (section "Open for the owner") before the P-cards are written.
- 2026-11-16 owner: "service account route dan maar voor pulsar". Decision recorded; build cards Y-33..Y-36 written (engine+token+gate, tree, message browser, stats). Own-identity login and the binary protocol stay out. Which service account (an own read-only client from CIAM/API team, or an existing one) is the owner's to arrange; the engine takes any credentials.json. → `6-done`.
