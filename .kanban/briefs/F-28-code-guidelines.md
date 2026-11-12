# Review brief F-28 — facet: code-guidelines

You review ONE facet of card F-28. You do not fix anything; you do not commit.

## The card
## Story

As an Elasticsearch user, I want an index's settings, mapping, aliases and size in one view, so that I understand an index without five requests.

## Scope

- index tab → Details: settings (shards, replicas, refresh), mapping as field table (type, analyzer, index, doc_values, dotted multi-fields), aliases with filters, docs and store size

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] nested and multi-fields show with dotted paths (fixture)
- [ ] sizes human-readable
- [ ] works on a read-only profile; live test on 19200


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# F-28 review — code-guidelines r1

`cargo fmt --check`, `clippy --all-targets -D warnings` and `cargo test -q` pass. No `#[allow]`, no dead code.

- src/ui/app/index_details.rs:90-91 — `load_index_details` reaches into the store's private-by-intent fields (`by_index`, `next_id`) from a second `impl App` block — put an `ask(profile_id, index) -> Option<(u64, String)>` on `IndexDetailsStore` so the map and id counter stay behind one API.
- src/ui/app/index_details.rs:44,52 — `get` / `retry_failed` allocate `index.to_owned()` for the tuple key; `get` runs every frame via `show_index_details` — per-frame `String` allocation. Nested `HashMap<i64, HashMap<String, _>>` (as `key_kinds` does) allows `&str` lookup.
- src/es/details.rs:195 — test comment says "refresh falling back to a blank", the code falls back to `1s (default)`; comment lies.
- src/es/details.rs:134-136 — `path.clone()` then `format!("{path}.")` : push `path` last (`rows.push(vec![path, ..])` after computing `nested`) to drop one clone. Minor.
- Outside this facet (for the functional reviewer): `flag("doc_values")` defaults to `"true"` (details.rs:132), but `text` fields have no doc_values by default — table over-reports.

VERDICT: accept


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
