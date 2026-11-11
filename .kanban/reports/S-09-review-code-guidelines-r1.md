# S-09 review — code-guidelines (r1)

fmt, clippy `-D warnings`, `cargo test -q`: clean.

- tests/uat/sql.rs:176-179 — the new `the_health_pill_lists_the_figures_of_the_server` was inserted between the comment of `two_connections_side_by_side` ("a tab runs on the connection it was made for…") and its test; that comment now stacks on the health comment and describes the wrong test. Move the new test above that comment.
- src/ui/app/health.rs:49-52 — `apply_health(profile_id, event: Event)` matches `_ =>` as failure: any other `Event` would silently count as a failed read. Take the arms apart in `app.rs` (`Event::Health(h)` / `Event::HealthFailed(_)`) or match `Event::HealthFailed(_)` explicitly with `unreachable!`-free split into two small methods.
- src/ui/app/view.rs:208-210 — `(!failed).then_some(link.health.as_ref()).flatten()` is a roundabout `Option` build; `link.health.as_ref().filter(|_| !link.health_poll.failed)` says the same.
- src/ui/app/health.rs:14-22,26-28 — the `server_health` guard is duplicated in `tick_health` and `poll_health`. Drop the one in `poll_health` and let tests set the flag through `tick_health`, or keep one and comment why; as is, the second is dead on the production path.
- src/ui/app.rs:425 — `connected` is a second `matches!` on the same event beside `names_itself`; fold into one `match`-derived value or call `restart_health` from the `Event::Connected` arm instead of a flag read after the match.

VERDICT: accept
KANBAN-DONE S-09
