# Q-19 review — test-coverage, round 1

Checked: all 9 tests in `kv::readonly` pass. Every allowed command and every allowed pair in the card is named in `every_allowed_*` (not read back from the lists). Every refusal in the card is asserted with the reason. Both lists get a sort check. Empty command, bare `CONFIG`/`CLIENT`, and argument-independence are covered.

Findings (minor, none blocking):

- src/kv/readonly.rs (`commands_that_write_or_block_are_refused`, `subcommands_outside_the_pair_list_are_refused`) — refusals are only tried in upper case. A bug that checks the refused side case-sensitively, or that echoes the command as typed instead of upper-cased, passes. Add one lower-case refusal (`set`, `config set`) asserting the upper-cased name in the reason.
- src/kv/readonly.rs (`subcommands_outside_the_pair_list_are_refused`) — no pair whose subcommand is allowed under a different parent (`CONFIG ENCODING`, `OBJECT GET`). A bug that matches the subcommand alone passes. Optional.

VERDICT: accept
KANBAN-DONE Q-19
