# R-19 review — code-guidelines (r1)

fmt, clippy -D warnings, cargo test: clean.

- src/ui/tabs.rs (test `open_index_reuses_the_index_tab_of_its_connection_only`) — the new test and its comment were inserted between the existing comment "A key tab reused across connections…" and `open_key_reuses_the_key_tab_of_its_connection_only`; that comment now sits above the index comment and detaches from the key test — misleading doc, two stacked comment blocks. Move the new test above that comment (or after the key test).
- src/ui/app/panels.rs `open_index_tab` — `self.tabs.active().editor.text.clone()` then `run(script)`; fine, but `open_key_tab` uses `set_text` for the script. Taste only; no action.

VERDICT: accept

KANBAN-DONE R-19
