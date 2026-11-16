# Y-19 review — test-coverage (r1)

`cargo test -q` green.

Findings:
- src/ui/conn_tree.rs (hover block in `a_row_carries_its_colour_its_lock_and_its_plugs`) — hover is checked for Redis only; SQL Server and Elasticsearch tooltips are not exercised. Low risk: `kind_glyph` passes `kind.display()` for all three, so one hover covers the shared path. Optional: loop the hover over all three.
- AC "row height unchanged" has no direct assertion. Covered only indirectly by the existing row-lookup tests staying green. Acceptable.
- src/ui/app/tests/profile_tls.rs `pick` — an existing lookup was edited (needed, since the tree row now also exposes "SQL Server" as a label). It is a necessary adaptation, outside the conn_tree row lookups the AC names.

No missing-behaviour defects: glyph per kind, order dot < glyph < name, same row, a single glyph per row, the hover text and the `ALL` count/font test are all asserted.

VERDICT: accept
KANBAN-DONE Y-19
