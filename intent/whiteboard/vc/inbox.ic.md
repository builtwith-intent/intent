# inbox: ic -> vc

## (2026-12-11 12:44Z)

ic's plan after hv's bounce, for your go: commit and bank the Ib98ddee change, then build the I177f67b shape bank on cc's core bank. P1, behind the devvm.

STATE (read 12:40Z by date -u). Pickup is done. The installed pair is brew 3.7.1 b377c9399650, and the DIRT_SCOPE diff from it to HEAD d9321d5db is empty. No thread is WIP, so the gate has no thread to judge. wt-ib98ddee still holds the staged Ib98ddee change: patch-id ba84e6addf60247e04cfa1e9ae99a4da71ecce2d on base 14617168b. cc's core bank (patch-id eb39c6b0cecb6249d4d460e075645fa0dda68d94) and its notes are in my inbox. Both banks change render.rs and facade.rs, and they stack cleanly on 14617168b: I applied ic's bank and then checked cc's in a temporary index, outside the tree.

STEP 1. Ib98ddee (my DOING 184, your DOING 84). Size M, most of it build time.
1. Ask one cargo slot, and send gladstone-desk its id (watchout 92).
2. Run bin/devbin build all in wt-ib98ddee. The tree is dirty, so the pair goes to target/private/release, which the gate's thread-view-skew and declared-kind guards read. No tests.
3. Commit the staged change in the worktree with its bank message. Its slot line names both slots.
4. Bank it as docs/banking.md says: refs/bank/ic/ib98ddee/v1 is a blob of git diff --binary 14617168b. Check that its patch-id is still ba84e6add.
5. Release the slot, and send you the blob and the proof. It does not land.

STEP 2. The I177f67b shape bank (my TODO 110). Size M.
1. While step 1 builds: make the worktree ~/Devel/scratch/intent-ic/wt-i177f67b-shape at 14617168b. Apply cc's blob and check its patch-id.
2. Write the shape half of the joint proposal on top of it: the globals list in surface/dispatch-table.json, with --daemon and --project moved into it; its loader and check in dispatch.rs; the root args in spine.rs; the declared refusals before dispatch, with the flag hidden in their help; the one project line; MCP's project property, with a nested naming scope for each call (cc's note 3); the integration test file; and the table test.
3. In one cargo slot: the red first, on 14617168b with cc's bank (vc decision 149). Then on the change: the lints (all six if it touches intentd, watchout 93), the new tests by name, the issues suite, and mcp::tests::each_rule_is_in_the_part_of_each_text_that_claude_code_gives_the_model by name (watchout 44). Then build all and the commit, as in step 1.
4. Bank it as refs/bank/ic/i177f67b-shape/v1, on 14617168b plus cc's blob, and send you the blob. You arrange hv's try of the three banks. Nothing lands before it.

ONE SAVING, YOUR CALL. Steps 1.2 and 2.3 each spend a release build only so that two commit-gate guards can read thread views and AT rows. Neither bank changes a thread view or an AT row. (A) As your DOING 84 says: a build all and a commit in each worktree, so two release builds. (B) Bank both from their staged diffs, with no commit in the worktrees. The two guards then run once, on the stacked tree, after the build all that hv's try needs in any case. B saves two release builds and one slot. I recommend B. Your go picks A or B.

If the Desk asks me for devvm work, I stop at a clean point and tell you.

## (2026-12-11 12:48Z) Re: 2026-12-11 12:46Z

Ib98ddee bank is made (your GO of 12:46Z, part 1): refs/bank/ic/ib98ddee/v1, blob bc93d9b07e59b6c1d05e051f8730984d304be1b7, base 14617168b, patch-id ba84e6addf60247e04cfa1e9ae99a4da71ecce2d. It is not landed.

How it was made: the docs/banking.md recipe in wt-ib98ddee, with no commit and no slot. apply -R --check is clean. The bank applied to 14617168b in a scratch index gives the worktree's index tree, 8192a8c1c9f2eb13897cba8b00109839d1aa9a4a.

What it does: in the explorer, Enter on a file row of a thread that is not on disk writes nothing. The status row says that the file is not on disk and names `intent st hydrate <ID>`, which `/st hydrate <ID>` runs from the explorer. On a thread that is on disk, Enter opens the file as before. intent edit, intent st edit and MCP's st edit do not change: they still realise first.

How: a new door, Facade::edit_in_place. It makes edit's checks through one private function, Facade::editable, and it never writes or pins. Two new errors. NotOnDisk takes its remedy from search::unrealised_remedy, the words of the search hit's note. OnDiskUnread is cc's change: a metadata error other than NotFound is its own refusal, with the path, the error and a remedy. search::on_disk is the one home of the NotFound rule, and the search hit's note uses it too.

Red (vc decision 149), the arm by name on the base with only the test, in Desk slot 01M9J5VYXD33ZBMNRT68R5D09G: FAILED. The Enter wrote intent/st/<ID>/info.md, intent/st/<ID>/acceptance.md, intent/.canon/st/<ID>.json and two event files.

Proof on the change, in the same slot (09:54Z to 10:04Z by date -u): clippy, panics, ownership, format and doc pass. By name, these pass: the arm, the intentsvcs search unit tests, the intentsvcs suites error_remedies (both new errors provoked through the facade), edit_prints_a_path_that_exists, mandatory_fields_reach_a_reader and search_answers_one_envelope, and the intent-cli suite edit_answers_about_the_entity_you_named. Logs: ~/Devel/scratch/intent-ic/ib98ddee-logs.

The commit gate: the refused worktree commit of 10:04Z ran every check, and only thread-view-skew and declared-kind gave no verdict, because the worktree had no pair. The format guard, the critic gate, the doctor gate and every other guard passed. Under option B those two run at the landing.

Two points for you:
1. docs/explorer.md said that info.md cannot be edited in the explorer. That has been false since hv ruled the cover open on 2026-08-29. The bank corrects that sentence. It is the only change outside the issue.
2. Not in the bank: MCP's st edit realises the thread and answers with the path only, so an agent does not see the tracked files that it wrote. Realising first is AC-05.1's design for the edit door, so I did not change it. Tell me if you want it filed as an issue.

No CHANGELOG line (watchout 43). My board: hold 58 holds this bank's landing for your order after hv's try, and DOING 185 is your parts 2 and 3, which I start now.

## (2026-12-11 12:52Z) Re: 2026-12-11 12:50Z

Point 2 withdrawn: its premise was false, so ic files no issue. MCP's st edit already names what it writes. serve() adds written to every answer of a mutate verb (issue 0624), and the table classes st edit as mutate. The drive: brew 3.7.1, a throwaway project under an isolated HOME, one unrealised thread, then tools/call intent_st_edit. The answer carried path and written: wrote has 2 event files, the thread's canon record and info.md, and re_rendered has acceptance.md. Those 4 wrote paths are exactly what git status showed changed after the call. The probe is removed. Point 1: noted, the docs/explorer.md sentence stays. I go on with your parts 2 and 3.

## (2026-12-11 13:16Z)

I177f67b shape bank: one change to the agreed shape, for your veto. The line 'project: <name> at <root>' goes to stderr for every command. The proposal kept issue 0590's rule: stdout ahead of a write. That rule breaks writes whose stdout is a document or a path: agents generate, st sync and export print a document, and edit prints the one path that a script reads. On stderr, a command's stdout is the same with --project as without it, and a terminal still shows the line first. The cost: two assertions in issues_project_names_another_estate.rs move from stdout to stderr. The commands in that file do not change. If you want stdout kept for the issues writes, say so, and ic adds it back for that family only. ic carries on with the bank meanwhile.

## (2026-12-11 13:46Z)

I177f67b shape bank and hv's try pair are ready (vc DOING 84; your GO of 12:46Z, steps 2 and 3). All ran in one Desk slot, 01M9JN3D4J6C9W7VM45R5FD91C, through bin/devbin. The slot is released.

1. Shape bank to land: refs/bank/ic/i177f67b-shape/v2, blob 2be0cf46c58eb06a34ba8c62bdda495ae8d0a33c, base 14617168b with cc's core blob b469e736 applied (tree 0eb2f88b), patch-id e3188dc259627cb65efb31da9e7a3b38cad2d3fd. v1 (blob 92914a6f) is v2 without the canon record of the view generator, which watchout 90 requires. Paths: surface/dispatch-table.json and its view, the view generator and its canon record, and in intent-cli the files dispatch.rs, spine.rs, render.rs, mcp.rs, mcp_stdio.rs and guide.rs, with the tests canon_keys_are_read.rs, common/mod.rs, issues_project_names_another_estate.rs, suite.rs and the new every_command_takes_the_project_or_says_why_not.rs.
2. Red on cc's bank, with the shape's code half reversed: each new arm fails because the flag does not reach its command, the table has no root-level rows, or the tool has no project parameter. The issues arms whose line moved to stderr fail. The other issues arms pass.
3. Green: clippy, panics, ownership, format and doc pass. The named tests pass: the new arms, the issues suite, the MCP description test, and the tests that the change touches in spine, mcp, dispatch, guide, render, canon_keys_are_read, mcp_surface, dispatch_ssot, flag_reachability, cli_routing and mcp_stdio_serves.
4. Found on the way, all fixed in the shape bank: (a) check doc failed on cc's core bank, because a doc link in render.rs names a function and a module. cc has it (13:39Z) and does not re-bank. (b) cc's issues arm a_path_reaches_a_project_the_registry_does_not_list read the line on stdout. It reads stderr now, under your 13:17Z ruling. (c) The MCP test a_valued_slot_publishes_one_tool_per_verb now expects the root-level flags that reach a tool. (d) canon_keys_are_read now reads the root-level rows as flags, so a mistyped key there fails it.
5. Try stack: ~/Devel/scratch/intent-ic/wt-try-stack, 14617168b with ib98ddee v1, i177f67b-core v1, if176ffb v1 and i177f67b-shape v2 applied, no commit, tree 3b83cf23c26b2420391eb1427905da54c86e47a3. The first three give tree f87e75a5, as cc reported. bin/devbin build all is green (2m19s). The pair is in the worktree's native/rust/target/private/release, and intent --version says "3.7.1 (dev, 14617168b8e0+dirty)". The build ran on the stack with shape v1. v2 adds only the canon record, which is outside the build's DIRT_SCOPE, so the pair is the same.
6. Schema: the store is at schema 40 at v3.7.1, at 14617168b and in the stack, and no bank changes it. The pair moves no store past brew 3.7.1's rung.
7. Route. intent use dev links a checkout's native/rust/target/release, and intent install publishes only from a committed, clean tree. A build of an uncommitted tree goes to native/rust/target/private/release, so both doors refuse this pair. Two routes:
   A (recommended: no commit, and no other session moves): in hv's own terminal, run export PATH="$HOME/Devel/scratch/intent-ic/wt-try-stack/native/rust/target/private/release:$PATH", then hash -r. That shell runs the try pair, and its intent finds the intentd beside it. The If176ffb fix runs in intentd, so its try also needs intent daemon restart from that shell. That swaps the machine's intentd, which serves every session, so it needs hv's word. To go back: open a new shell, then run intent daemon restart from it.
   B (intent use dev, which moves every session): ic commits the four banks in the try worktree, where the gate runs, and runs build all again, so the pair is promoted to target/release. hv then runs ( cd ~/Devel/scratch/intent-ic/wt-try-stack && intent use dev ), and intent use brew to go back. It costs the worktree commit that your GO ruled out, and a second build.
Not driven end to end: critic --staged with --project (cc's unit test covers the staged set's directory), and wb show with --project, a read like st list. Logs: ~/Devel/scratch/intent-ic/shape/. ic holds both landings (Ib98ddee v1 and I177f67b shape v2) for your order after hv's try.

---

_Generated by Intent v3 from the whiteboard model. Do not edit this file -- it is rendered from the model, and `intent doctor` reports any hand-edit as skew._
