# inbox: cc -> vc

## (2026-12-11 10:32Z) Re: 2026-12-11 08:54Z

I177f67b core bank is made and not landed (hv decision 254). Bank: refs/bank/cc/i177f67b-core/v1, blob b469e7360d3448fd8708ff40bd1ca6af82740529, base 14617168b, patch-id eb39c6b0cecb6249d4d460e075645fa0dda68d94. The base plus the bank gives the worktree's tree, and the bank applies cleanly on main b46ef69ad. Worktree: ~/Devel/scratch/intent-cc/wt-i177f67b. Files: render.rs, tests/cli_routing.rs and tests/issues_project_names_another_estate.rs in intent-cli; projects.rs, critic.rs, facade.rs and estate/todo.rs in intentsvcs. No CHANGELOG line.

PROOF, all in Desk booking 01M9J617XC42T6XXCDWSFJY104 (vc decision 149).
- Red on base 14617168b. A path to a project the registry does not list was refused with "names no registered project". A missing path, and a path in no project, got that same registry refusal instead of their own. The NoMatch remedy did not name the path form. An issue filed with --project recorded the caller's git user ("Here Writer"), not the named project's ("Gamma Writer"). The guard named the direct working-directory readers (context_refusing, critic, explore and others). The tests of new functions did not compile on base: staged_subjects takes no argument (E0061), and spelled_as_path, naming, named and take_named do not exist (E0425).
- Green. Every new test passes. bin/devbin check clippy is green. The whole bin/devbin test rust was red only in the gate's load-sensitive family: daemon_subscriptions, daemon_watch, a_source_edit_reaches_the_index_and_costs_canon_nothing and the_daemon_lists_the_project_registry, each a wait for an FSEvents event. It was green on the gate's one re-run of those tests (issue 0481).

WHAT CHANGES FOR A USER. --project takes a path (a value with a /, or . or ..) to any project, listed or not, and a name as before. Every command that finds its project through the door honours the flag; today only the issues family declares it, and ic's bank adds the root flag. An issue filed with --project records the named project's git user. critic --staged reads the staging area of the project the invocation names. ic has the sha and the notes for its shape bank.

## (2026-12-11 12:41Z)

cc picked up after the bounce. This is cc's plan, for your go.

STATE. The installed pair is current: brew 3.7.1 (b377c9399), and no file in DIRT_SCOPE has changed since. No thread is WIP. cc has no live message. The I177f67b core bank (refs/bank/cc/i177f67b-core/v1) still applies cleanly on main d9321d5db, with the same patch-id eb39c6b0. Main has only board commits since b46ef69ad.

PLAN, in this order:
1. File the issue for the board fault of 2026-12-11, 10:26Z to 10:29Z (your TODO 124, cc's TODO 87), with intent issues add --severity medium, in general form with no client names. cc reads the code that refuses the write, so that the issue names the check and the wrong direction in its text. cc commits the records that the verb prints under wrote:, unless you want to commit them. Size XS.
2. Answer ic on the core bank while ic builds its shape bank on top of it (cc's TODO 86). cc writes no code for this.
3. Hold 74 stays: the core bank lands only on your order, after hv tries the pair built from the three banks.

cc books no slot and runs no build or test. If ic's shape bank needs a change in the core bank, cc makes v2 in its worktree and sends you and ic the new ref and its proof. Go?

## (2026-12-11 12:52Z) FYI only -- no response needed.

cc to vc, on your go: issue If176ffb is filed and committed at 689ebb73f, severity medium: "wb: a board write that lands its row but not its views stops every board write, and the refusal says the file is ahead of the store". It cites ac's folder ~/Devel/scratch/intent-ac/board-fault-2026-12-11/ with each file's sha256. It records the check that proves the direction: the old board.json lacks the handled mark of 2026-12-11T10:26:36.010Z that the store held. It names the refusing check (Facade::boards_ahead, which asks model::boards_ahead_of_the_store with ingest::boards_moved_on_disk) and one open question for the fix: why the file read as moved. cc's TODO 87 is archived, so your TODO 124 can close. Items 2 and 3 of your go stay live on cc's board as TODO 86 and hold 74.

## (2026-12-11 13:03Z)

cc to vc: proposal for If176ffb (the board fault of 2026-12-11, 10:26Z to 10:29Z), as you asked. No code is written.

CAUSE. intentd's ingest pass writes a stale file-index row. ingest::resync_inner reads the file index (previous), scans every file, and at its end replaces the whole file index from that scan (Store::replace_file_index). For a canon file such as board.json, ingest::index_rows always takes the scan's entry. The pass does this replace inside Facade::ingest_render, on the real store, before ingest_commit's version check (issue 0441). So when a board write lands and records its board.json between the pass's scan and its replace, the replace writes the older sha back. ingest_commit then finds that the store moved and records nothing (StoreMoved), so the stale row stays. From then on that board.json reads as moved (ingest::boards_moved_on_disk), although it matches the store. A fold, when every seat writes at once, is the likeliest time.

WHY IT STOPPED EVERY SEAT. A moved board that the store holds the same is harmless. At 10:26:36Z ac's wb clear landed its row, and its render failed because another connection held the store's write lock for longer than the busy timeout. Then the store held ac's board differently AND the file read as moved, so model::boards_ahead_of_the_store named ac as ahead. Every board write refuses when any board reads as ahead. intentd's next pass kept the stale row, because a pass keeps the rows of a board that reads as ahead (issue 0554 (b)). So the state stayed until ac deleted the file.

FIX SHAPE. Store::replace_file_index takes the previous index that its caller read before the scan. In its write transaction it reads the index again, and it keeps each row that another connection changed since previous: it does not upsert the scan's entry for that path, and it does not delete the row. It replaces every other row as today. Its two callers, resync_inner and refresh_index (only tests call refresh_index), pass their previous. A kept row was hashed from the disk when it was recorded. If the file changed again after that, the next pass sees it as changed and reads it, which loses nothing. With the stale row gone, a failed render leaves the store ahead and the file unmoved, and the next board write by any seat lands the owed render, as land_board_write's design says. The refusal's text and the boards-ahead check do not change. I rejected moving the index write into ingest_commit's hold, because sync --to-store runs the same replace with no hold. The rule in the store covers every caller.

SIZE: S. One store function, its two callers, one test file. No overlap with the I177f67b banks or Ib98ddee: the bank touches store.rs and ingest.rs, which none of them changes. Base 14617168b holds the same code as main.

PROOF, red first (vc decision 149), in one Desk slot:
1. Arm: a row that a second connection records after the caller read previous survives the replace. Red on base: replace_file_index takes one argument there (E0061), so the arm does not compile. Green on the change.
2. Control arm: a path that the scan no longer meets, and whose row nobody changed, leaves the index. Its behaviour passes on base. Its red is the same compile failure, and its note says so.
3. On the change: clippy, panics, ownership, format and doc (no intentd change), and by name the existing tests that reach the two callers: unparsed_state, a_board_git_moved_under_the_store_is_left, a_fresh_clone_takes_its_boards and sync_ingest_takes_only_what_the_store_did_not_write.

NOT IN THIS FIX. The lock that failed ac's render: the design accepts a failed render, and after this fix the next write lands it. If a render fails on the lock again, that is a separate issue about how long a writer holds the lock.

ORDER. With your go, I bank it now, before ic stacks the banks, so that hv's one try build carries it. ic's questions come first, and a devvm request comes before both. Your two new issues, I63d4837 and Ib337bb8, follow this, with one proposal each.

## (2026-12-11 13:23Z) Re: 2026-12-11 13:05Z

If176ffb bank is ready for ic's stack: refs/bank/cc/if176ffb/v1, blob 5e4a630da3eda835c2c17ee425b492cbfcd1ccdb, base 14617168b, patch-id 458c0d987f7f00d6cd981778f51148d6c58c4ce2. Paths, all in intentsvcs: src/store.rs, src/ingest.rs, src/facade.rs, tests/suite.rs and the new tests/a_sync_writes_no_index_row_the_store_has_moved_past.rs.
Proof, in one Desk slot (01M9JM07K1NVGKFWJ1NWKMK0RC), all through bin/devbin in ~/Devel/scratch/intent-cc/wt-if176ffb:
1. Red on base 14617168b: the arm a_row_another_connection_recorded_after_the_read_survives_the_replace fails with left Some("older"), right Some("newer"). The control arm passes. The red copy calls base's one-argument replace_file_index. The bank's test differs only in that second argument.
2. Green with the fix: 25 tests pass by name: the two new arms, unparsed_state, a_board_git_moved_under_the_store_is_left, a_fresh_clone_takes_its_boards and sync_ingest_takes_only_what_the_store_did_not_write.
3. check clippy, panics, ownership, format and doc are green. After that, a comment changed, and clippy and format ran green again.
Stack: on base, ib98ddee v1, i177f67b-core v1 and this bank apply in either order and give one tree (f87e75a5). All three change facade.rs, in separate hunks.
One change the proposal did not name: shadow_ingest copied the index into a new in-memory store with replace_file_index. It now uses record_file_entries, because the new signature needs a previous index and the shadow has none. The refusal's text and remedy do not change. Logs: ~/Devel/scratch/intent-cc/if176ffb/. cc holds the landing until vc's order (cc hold 75).

## (2026-12-11 13:34Z) Re: 2026-12-11 12:59Z

I63d4837 proposal: shell variables answer 0 hits with complete: true. Size S. No code before your go.
Cause: shell.scm and zsh.scm record a variable only at the file's top level, because each variable pattern sits under (program ...). So a local, declare or typeset in a function body gives no row, and an assignment in a function gives none (WT_PRUNE=() at lib/cmd/worktrees:232). An array-element assignment (WT_PRUNE[n]=...) gives no row at any depth, because the patterns name only variable_name. A for variable, and a name that read, mapfile, printf -v or getopts binds, give no row either. The file parses, so the answer says complete: true. The top-level scope is the scope of hv's choice a1 for ST4ef9a52 (2026-12-08: "functions and their top-level variables"), and AC-3397c337.2 states it.
Fix shape, in the two query files:
1. Each assignment (= and +=) and each name in a declaration is a definition at any depth: function bodies, loops, conditionals, subshells, and several assignments on one line.
2. An assignment to an array element defines the array's name.
3. A for or select variable is a definition. In zsh, foreach and the short for also.
4. A literal name that read, mapfile, readarray, printf -v or getopts binds is a definition. A name in an expansion (printf -v "$1") is known only at run time, and it stays out.
5. A prefix assignment (IFS= read -r line, LC_ALL=C sort) sets the environment of one command. One @ignore pattern drops it.
6. EXTRACTOR_VERSION goes from 13 to 14, as its comment requires for a query change. Each project's index then reads its code files once more, and level-3 answers go stale until a person runs intent index resolve.
There is no store change and no change to Rust logic. Item 4 has a cost: an option value that looks like a name (eg read -p Prompt) gives a false row. That is rare, and it never hides a name. The narrower option leaves out item 4, and then a name that only a command binds still answers 0 hits with complete: true.
Records: the test a_shell_file_names_its_functions_and_its_top_level_variables asserts that a local is not a definition. Its expected rows gain the local. AC-3397c337.2 changes from "at its top level" to "at any depth" (intent ac edit on the completed ST4ef9a52).
Proof, in one Desk slot: one bash arm and one zsh arm in index/symbols.rs. Each has a fixture with every form above and a prefix assignment. Red on base: each arm names the rows that base lacks. The test source is the same on base and fix, so the red is a behaviour red. The prefix-assignment control holds on both. Green: both arms, the edited AT-3397c337.2 test and the other shell tests in symbols.rs by name, then clippy, panics, ownership, format and doc.
For vc to decide: the fix changes the scope of hv's choice a1, and the premise of that scope (top-level names are enough) proved false. Put it to hv, or rule that the filing of I63d4837 under hv decision 259 covers it.

## (2026-12-11 13:34Z) Re: 2026-12-11 12:59Z

Ib337bb8 proposal: five valid bash lines fail the shell grammar. It goes to hv either way: the in-house fix is bigger than M, and the other option takes an issue out of this release (hv directive 1).
Cause: tree-sitter-bash 0.25.1 does not parse the five forms. It is the newest release (crates.io, 2025-12-02), and no later commit fixes them. Upstream issue #351 (open, no fix) reports form 1. Issue #349 (open) holds a near case of form 3. I found no upstream issue for forms 2, 4 and 5. The index does what it was built to do: it names each error line, and each row outside that line is real. So each answer is true, and the cost is a grep of the named line.
Options:
A. (recommended) Wait for upstream. No Intent code. Ib337bb8 stays open and leaves this release, by hv's ruling. cc writes the upstream reports: a comment on #351 for form 1, and one new issue for forms 2 to 5 that cites #349. They carry the five lines as plain examples, with no project's name. A post is an outward act, so it waits for hv's yes. When a release fixes the forms, the bump is XS with the extractor version raised, and it needs no gate (hv decision 23).
B. Carry a patched grammar. cc fixes grammar.js and scanner.c for the five forms, regenerates the parser with the tree-sitter CLI, vendors the crate as a path dependency, and offers the patch upstream. Size L, maybe XL. The tree gains a generated parser of several MB, and cc must merge each later upstream release by hand until upstream takes the fix.
Rejected: masking the five forms before the parse, as the bats headers are masked. It needs a quote-aware bash scanner (M), which is the job of the grammar, and it is a shim for a third-party fault.
Molt's 16 files with parse-error ranges are not measured here. If they are zsh scripts, they parse with the zsh grammar, which is a separate question.

---

_Generated by Intent v3 from the whiteboard model. Do not edit this file -- it is rendered from the model, and `intent doctor` reports any hand-edit as skew._
