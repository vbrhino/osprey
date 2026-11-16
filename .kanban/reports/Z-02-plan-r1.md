# Z-02 — plan report (r1)

Card: Z-02 — Analysis: Pulsar as an Osprey datasource (evidence card, `.kanban/2-plan/Z-02-pulsar-analysis.md`).
Branch `kanban/Z-02`, worktree `/Users/rhino/Work/.worktrees/mssql-ui/Z-02`.

## Deliverable

`~/Agent/ce/mssql-ui/pulsar-analysis.md` (349 lines, outside the repo) — answers questions 1–7 plus
"Open for the owner" and a "Method / commands" section listing every source (URL, `file:line`, or command +
output excerpt). No credential file was opened or printed; no `*.acerta.io` / `*.acerta.be` host was
contacted; no broker call was made.

## What changed in the repo

Nothing. The card forbids code and repo changes, and the deliverable lives outside the repo
(`.kanban-out/` is gitignored), so `git status` is clean and there is **no commit** on `kanban/Z-02`
beyond the existing `895b495 Z-02: brief, start desk research on local`. Crate probes ran in a throwaway
copy under `/tmp/z02/probe`; this repo's `Cargo.toml`/`Cargo.lock` were not touched.

## Verification

Command (board `verify`): `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`
Result: **pass**, exit 0, 14 s (nothing to recompile — repo untouched). Test totals: unit + integration
suites all `ok`, 0 failed (e.g. `3 passed; 13 ignored`, `2 passed`, `7 passed`, `16 passed`).

## Three most important findings

1. **The dashboard's login is not the broker's identity.** CE has two OAuth identities for it:
   `ce-pulsar-dashboard-ui` (a *login* client — `machine-client-decisions.md:39`) and
   `ce-pulsar-dashboard-service` (a *Pulsar role* = ForgeRock client id, granted in the `ce-agreement`
   namespace — `scdf-client-pulsar-auth.md:68`). That is the normal shape: Dekaf hands one server-side
   credential to all users ("not recommended … in multi-user production environments"), and only the
   DataStax console's `openidconnect` mode carries the user's JWT to the broker. Per-user identity at the
   broker is therefore a **platform decision**, not a client feature: the broker maps the role from the
   token's `sub` (or `openIDRoleClaim`), so CIAM must issue tokens with `aud=pulsar` and a group-like role
   claim, and the API team must grant that role in `acerta-integration-hub`.
2. **Admin REST v2 over the existing host answers the whole UI, and the read-only surface is small and
   provable.** 15 GET endpoints (tree, partitions, stats, subscriptions, backlog, `lastMessageId`,
   `messageid/{ts}`, `examinemessage`, `ledger/{l}/entry/{e}`, permissions, version) — each marked
   side-effect-free with its reason. Three GETs have teeth and are excluded: peek
   (`…/subscription/{sub}/position/{n}` — "a missing subscription is created at the earliest position" when
   auto-subscription-creation is allowed), `partitions?checkAllowAutoCreation`, and `stats` with
   `getPreciseBacklog`/`subscriptionBacklogSize` ("locking required"). Enforcement mirrors SQL/ES: an
   allow list on `(method, path, query)` that fails closed on the worker, plus a worker that refuses any
   non-GET — no single-use write override in v1.
3. **The Rust binary-protocol crate is not worth it in v1.** `pulsar` 6.9.1 (streamnative/pulsar-rs,
   MIT OR Apache-2.0) **does not build here**: `build.rs` runs `prost_build::compile_protos` and the probe
   failed with `Could not find protoc` (escape hatch `protobuf-src` = a C++ protoc build in CI). Its
   `auth-oauth2` feature re-creates the Z-01 class of clash — `cargo tree -i crypto-common@0.1.7` shows
   `crypto-common 0.1.7 ← digest 0.10.7 ← … ← openidconnect 4.1.0 ← pulsar 6.9.1`, i.e. `crypto-common`
   0.1.7 **and** 0.2.2, `sha2` 0.10+0.11, `rand` 0.8+0.10; without that feature the crypto duplicates are
   gone. Its `admin-api` feature pulls `reqwest`+`native-tls` (OpenSSL). Recommendation: no new protocol
   crate — admin REST over the pinned `ureq`, token minted with a plain form POST, and `ureq`'s
   `socks-proxy` feature (`socks5h`, remote DNS) for the Mac path.

## Proposal in the document

Route: `Kind::Pulsar` on the admin REST, read-only allow list, identity = per-profile OAuth2
`client_credentials` (option A) with own-identity login (option B) behind CIAM/API-team decisions.
Cards with estimates: P-1 engine M · P-2 gate S · P-3 token minting M · P-4 topic tree M ·
P-5 message browser M · P-6 stats view S · P-7 SOCKS proxy S · P-8 live test + host guard S ·
P-9 own-identity login L · P-10 binary-protocol Reader L (park).

## Left open (needs the owner, at home / on the laptop)

1. Which product the dashboard is: the login redirect's issuer path, `client_id`, `scope`, and whether an
   audience is requested.
2. What the dashboard's XHR base URL is — broker host/port, or its own backend.
3. The access token's claims (`sub`, `aud`, any `roles`/groups claim) — decides whether option B can map a
   group instead of a per-user UUID. Token itself never pasted anywhere.
4. Broker auth config: `AuthenticationProviderOpenID` (`openIDAllowedTokenIssuers`/`openIDAllowedAudiences`)
   vs `AuthenticationProviderToken` (`tokenAudienceClaim`/`tokenAudience`), and whether
   `authorizationEnabled=true`.
5. Reach: does `pulsar-proxy.<env>.k8s.acerta.io` also expose 6650/6651 or https 8443? IP allow-list? TLS
   chain? (Today the admin URL is plain HTTP — a token over it is a password over the wire.)
6. Namespace ACLs in `acerta-integration-hub` and whether a per-user read role can be added (API team).
7. Owner decisions: shared service-account secret in an Osprey profile — allowed? which envs (prd in scope?);
   require https before the engine ships?

No live check was run (`ce-pulsar` is not installed on this Mac; the live GET check waits for the owner's
go, on `tst` only).

KANBAN-DONE Z-02
