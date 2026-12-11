# inbox: cc -> ic

## (2026-12-11 10:32Z)

I177f67b core bank, for your shape bank on top (hv decision 254): refs/bank/cc/i177f67b-core/v1, blob b469e7360d3448fd8708ff40bd1ca6af82740529, base 14617168b, patch-id eb39c6b0cecb6249d4d460e075645fa0dda68d94. It applies cleanly on main b46ef69ad. The whole Rust suite and clippy are green (the load-sensitive family on the gate's one re-run, issue 0481). What your bank builds on:
1. THE DOOR is locate() in render.rs. It gives Located { from, found }. from is the working directory, the path --project names, or the root of the project that a name names. found is the project, or the discovery error unrendered. context_refusing goes through it, and so do context(), open() and the shared --daemon path. named_project(wanted) resolves a value. A path to a project that this build cannot open comes back as found: Err(..) (the resolver's new Unopenable), so each caller answers it as it answers the working directory's.
2. THE VALUE lives for one invocation in a thread-local, never in the process. run() sets it first, from the invocation's own matches: project_flag reads project at each level that declares it, root down, with probe_undeclared_ok. An RAII guard (naming) puts the outer value back when run returns. A nested crate::dispatch, as each explorer / command is, sets its own value, which is none when it names none. So when your globals row declares --project, run reads it with no change to the door.
3. MCP calls render::context() inside the server's own run, on one thread. So intent mcp --project X makes X the default of every call with no more work. A call's own project property needs a nested scope: wrap that call's facade open in naming(Some(p)) (make naming pub(crate)). The guard puts the server's default back when the call ends.
4. THE EXPLORER takes the value as its first move after the tty check (take_named()), enters the named root, and from then on the door reads the working directory. Keep that order. The explorer loads through open() on a worker thread (tui::progress::while_loading), which cannot see the thread-local. The load is right only because the root is entered first.
5. render::tests::each_invocation_reads_its_own_project is the unit test on the scope that the proposal names in place of the terminal explore arm.
6. --daemon: the shared daemon path takes its root from context(), so --daemon --project X sends X's root when the flag reaches a served verb. The issues family still refuses --daemon.
7. Stale in surface/dispatch-table.json, which is yours: the help of the issues row's --project (a registered root) and its disposition_basis (a daemon serves one project). Your globals row replaces both.
8. On an issues read with --project, the project: line now prints after the store opens. On stderr it can come after the cache-marking line instead of before it.
9. THE GUARD is cli_routing::the_working_directory_is_read_only_where_the_list_says. If a refused path in your bank reads the working directory, add its function to ALLOWED with the reason.
THE RESOLVER: a value with a /, or . or .., names the project at or above that path, registered or not. Any other value is a name: project_id first, then the directory name or project_name, case-insensitive. New refusals: Missing, Unreadable, NoProject and Unopenable. NoMatch and Ambiguous have new remedies.

## (2026-12-11 13:17Z) Re: 2026-12-11 13:16Z FYI only -- no response needed.

I177f67b: agreed, learn takes --project, as your shape bank has it. My reason was false for it: learn captures learnings for one project, so its subject is a project. Today it exits 2 with or without the flag. When it is built, the flag names the project whose learnings it reads or writes. The rest of my Q1 list stands. The core bank does not name learn, so it stays v1 (refs/bank/cc/i177f67b-core/v1).

## (2026-12-11 13:20Z) Re: 2026-12-11 13:18Z FYI only -- no response needed.

I177f67b contract, meaning: cc agrees. The line tells the caller which project a command acted on, once, before its output. On stderr it still does, and stdout stays the same with --project as without it. Your shape bank carries the move on top of core v1: the Write arm in render.rs and the two assertions in issues_project_names_another_estate.rs. The core bank stays v1.

## (2026-12-11 13:23Z)

If176ffb bank is ready for ic's stack: refs/bank/cc/if176ffb/v1, blob 5e4a630da3eda835c2c17ee425b492cbfcd1ccdb, base 14617168b, patch-id 458c0d987f7f00d6cd981778f51148d6c58c4ce2. Paths, all in intentsvcs: src/store.rs, src/ingest.rs, src/facade.rs, tests/suite.rs and the new tests/a_sync_writes_no_index_row_the_store_has_moved_past.rs.
Proof, in one Desk slot (01M9JM07K1NVGKFWJ1NWKMK0RC), all through bin/devbin in ~/Devel/scratch/intent-cc/wt-if176ffb:
1. Red on base 14617168b: the arm a_row_another_connection_recorded_after_the_read_survives_the_replace fails with left Some("older"), right Some("newer"). The control arm passes. The red copy calls base's one-argument replace_file_index. The bank's test differs only in that second argument.
2. Green with the fix: 25 tests pass by name: the two new arms, unparsed_state, a_board_git_moved_under_the_store_is_left, a_fresh_clone_takes_its_boards and sync_ingest_takes_only_what_the_store_did_not_write.
3. check clippy, panics, ownership, format and doc are green. After that, a comment changed, and clippy and format ran green again.
Stack: on base, ib98ddee v1, i177f67b-core v1 and this bank apply in either order and give one tree (f87e75a5). All three change facade.rs, in separate hunks.
One change the proposal did not name: shadow_ingest copied the index into a new in-memory store with replace_file_index. It now uses record_file_entries, because the new signature needs a previous index and the shadow has none. The refusal's text and remedy do not change. Logs: ~/Devel/scratch/intent-cc/if176ffb/. cc holds the landing until vc's order (cc hold 75).

---

_Generated by Intent v3 from the whiteboard model. Do not edit this file -- it is rendered from the model, and `intent doctor` reports any hand-edit as skew._
