# A-18 review — test-coverage (r2)

`cargo test -q` passes (1337 unit tests, no failures). Live tests not run.

r1 findings:
- check_kv_script untested — fixed: src/engine/mod.rs `the_redis_gate_skips_comments_and_reads_binary_arguments` (comment+PING ok, `GET "\xff"` ok, comment+SET refused).
- is_comment untested — fixed: `a_comment_starts_with_the_first_non_blank_hash`.
- glob_escape untested — fixed: `glob_escape_escapes_the_metacharacters_and_keeps_other_bytes` (metachars plus 0xff).
- usage_of binary key — fixed: asserts `\xff` key escaped.
- unescape fallback — fixed: `text_that_is_not_an_escaped_name_stands_for_itself`.
- literal-backslash live case — left as is; low severity, covered by the offline round trip.

New code from the fix (`quote_escaped`, `view_command` taking tree-escaped names) is covered by `quote_escaped_does_not_escape_twice` and `view_command_reads_back_the_key_the_tree_showed`. No new defects.

VERDICT: accept
KANBAN-DONE A-18
