# Review brief Y-33 — facet: code-guidelines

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

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
