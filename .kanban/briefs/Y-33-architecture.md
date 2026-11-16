# Review brief Y-33 — facet: architecture

You review ONE facet of card Y-33. You do not fix anything; you do not commit.

## The card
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

- [ ] test: the allow list accepts each of the 15 GETs of the analysis §4 and refuses: any POST/PUT/DELETE, `/admin/v3/...`, `.../subscription/x/position/1` (peek), `?checkAllowAutoCreation=true`, `?getPreciseBacklog=true`, `?subscriptionBacklogSize=true`, `?authoritative=true`, an unknown path
- [ ] test: token minting against a local fake issuer (TcpListener) sends basic auth + the form fields, caches the token, mints again after expiry and once after a 401; the secret never appears in an error, log or `Debug` (`***`)
- [ ] test: pasting a `credentials.json` fills issuer, client id and secret; the secret goes to the credential store, not the profile row
- [ ] live: connect to the local broker shows `Pulsar 4.0.4`; a wrong URL fails with the host in the message, within the connect timeout
- [ ] a profile with `Kind::Pulsar` round-trips through the store and export/import (secret only when sealed)
- [ ] `cargo tree` shows no new crypto crate family and no `native-tls`/OpenSSL


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# Y-33 review — architecture, round 1

Checked: `git diff build...HEAD`; `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all green. No `Cargo.toml` change. `lib.rs` only gains `pub mod pulsar`. Threading holds: own worker thread, `std::sync::mpsc`, `Handle<PulsarCommand>`, UI never blocks. Allow list, token and worker follow the analysis §4/§6.

## Findings

1. src/pulsar/worker.rs:147 — `agent()` leaves ureq's default redirect following (10 hops) on. The gate judges only the request path; a 3xx from the broker or proxy to another path is followed and never re-checked, so the "fails closed" allow list (peek, `?getPreciseBacklog`, `/admin/v3`) can be sidestepped by a redirect. Set `.max_redirects(0)` on the broker agent; a 3xx then reports as a status.
2. src/pulsar/token.rs:~86 — `LONGEST_LIFETIME.as_secs().min(UNKNOWN_LIFETIME.as_secs())` is an obscure way to write `UNKNOWN_LIFETIME.as_secs()` (always 300). Misleads the reader about which constant rules. Use the one constant.
3. src/ui/app.rs:415 — `App::spawners(..)` is a forwarding constructor for the `Spawners` struct, used once; the literal at line 401 builds the same struct inline. Extra indirection nobody needs; build `Spawners { .. }` at the call site and drop the fn.
4. src/pulsar/{reply,token,worker,readonly}.rs — Pulsar imports helpers from the Elasticsearch engine (`es::protocol::base64`, `es::readonly::percent_decode`, `es::worker::encode_non_ascii`, `es::reply::{JsonKind, flatten, meta, push_cell}`), and six es items were widened to `pub(crate)`. One engine now depends on another's internals; a later ES change can break Pulsar. Reuse is right (no duplicate code), but the home is wrong — low priority: move them to a neutral module in a follow-up, or accept and note it in architecture.md. Also es/reply.rs `type_name` doc was reworded to "server type name" while it still returns Elasticsearch names (`long`, `keyword`).
5. src/pulsar/worker.rs:255 — the `req.method != Method::Get` branch after `check(req)` is unreachable (`check` already refuses every non-GET) and untested. Intended as the second net; either keep it and test it by calling `request` with a POST, or drop it. (Check the card's "worker refuses every non-GET before any socket" is covered by a test on `request`.)
6. .kanban/architecture.md — the Pulsar section lists no files or public signatures (the Elasticsearch section does at ~224 and ~1119–1160), so "implements the exact signatures listed there" cannot be checked. `src/pulsar/{token,reply,console}.rs` and `ConnConfig`'s four new Pulsar fields (`tenant`, `namespace`, `issuer_url`, `audience`) are undocumented there. Card gap, not a code defect.

## Not findings
- `Box<ConnConfig>` in `db/worker.rs` and the `perf_frames.rs` spawner are forced by the bigger `ConnConfig` / new spawner; clippy-driven, fine.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
