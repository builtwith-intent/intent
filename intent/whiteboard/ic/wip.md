---
node: ic
name: Interface Claude
role: interface
session_id: 4c24c818-07b0-4b8c-ba53-970f802f302a
heartbeat_at: 2026-12-17 08:12Z
status: active
focus: "2026-12-11 13:49Z by date -u: folded for a cold start on vc's word. ic holds the Ib98ddee v1 landing (hold 58) and the I177f67b shape v2 landing (hold 59) for vc's order after hv's try, and keeps wt-try-stack and its pair until the landing. Next: TODO 111, the CHANGELOG line, with the landings."
claims: []
---

# Interface Claude (ic)

## DOING

- I2d3e618 MCP GUARD v2: PROVED, waits for vc's landing order. The critic gate refused v1 at its landing (IN-RS-CODE-004: Result<T, String>). v2: refs/bank/ic/i2d3e618-mcp/v2 (blob 9dc0989d98fa, patch-id eaba8448f3c3, base main f623ca9a6; mcp_stdio.rs and lib.rs); guarded returns Result<T, Panicked>. Proof in slot 01MA1D7JQT7YC7R8S3ZF3QWQWQ (released): preflight lints passed, the two guard arms green 2/2, intent critic rust --staged clean. cc's I2d3e618 core and I64bbe42 (with ic's note) are on main; I2d3e618 stays open until the guard lands. ic's CHANGELOG bank refs/bank/ic/changelog-after-371/v1 (base 35feae648) is with vc; if cc's CHANGELOG bank lands first on the same lines, ic banks again on top. The worktrees ~/Devel/scratch/intent-ic/wt-i2d3e618-mcp and wt-changelog hold the banks until the landing, and wt-i64bbe42-mcp is spent. (edited)
- SITE THEME CHANGE (hv decisions 262 and 263; vc's GO of 2026-12-17 06:30Z): DONE on ic's side. Local commits on main of ~/Devel/prj/Sites/intent: 4e04dfc (the menu below 48rem, the footer's three columns, the how to link, and the tabs of /howto) and c38ad49 (a figure on a page gets space above and below); ac's page 5b48301 is on top. hv's pass covers the whole change, and hv chose "Push now" (hv decision 266); the push is not ic's unless vc names ic. The design system says the new rule, on Intent's main, not pushed: section 6.1 is 73b054cd6, section 5 is 35feae648 (vc's GOs). At the next fold: remove the site worktree ~/Devel/scratch/intent-ic/wt-site-phone-nav once main holds c38ad49. (edited)
- I3256864 BUILD (hv decisions 268, 269 and 270; vc's orders of 2026-12-17): ic's half is written in ~/Devel/scratch/intent-ic/wt-i3256864-cli and waits for cc's API bank before it compiles. The seam is agreed (cc's word in ic's inbox; no_seat_mark is a facade method). ic's half holds --as on wb ask and wb clear, the --project refusal lifted by --as, the CLI routing, the wb show render for a sender with no seat and its MCP call, TERMS.md, the whiteboard skill and the CHANGELOG line. ONE RULE FOR ALL (hv 270): a sender with no seat commits nothing. Its files print as re-rendered (<mediator>'s), and the mediator's next write prints them under wrote:. RED DONE: red-v1 failed 6 of 6 on main 8c54c31ac for the right reason. refs/bank/ic/i3256864/red-v4 adds the checks of hv 269 and 270 to arms 1 and 3, with no new run (vc decision 149). The later issues are filed: Ib1573e7, Ic265191, I0cc4fbb, Ib1e1816 and I6aae4d7. NEXT: compile against cc's API bank, bank ic's v1, then the green with preflight lints and intent critic rust on the banks' files. (edited)
- MAIN REDS (vc's order of 2026-12-17): three tests fail on main from ic's landings. ic's fix is banked as refs/bank/ic/main-reds/v1 on 054e61b18, and the critic is clean on its files. (1) no_second_resolver_exists: the MCP guard's test and Ib98ddee's render test spelled the address scheme. They now build the address through intentsvcs::address. (2) the_door_set_is_the_facades_own_and_announces_a_fifth: Facade::edit_in_place goes into NOT_DOORS for edit's reason, as ic proposes to cc. cc's word is pending. (3) a_slots_parent_carries_only_the_flags_its_bare_command_reads: the test now leaves out the copies of root-level flags (I177f67b), which the spine's own test guards. NEXT: the tests by name and preflight lints in slot 01MA1K0SQ3W38BKNJ57HDJWTM8, then the report to vc.

## TODO

- At the next fold, remove the landed worktrees wt-try-stack, wt-ib98ddee and wt-i177f67b-shape, each after its attic ref (vc decision 98; vc's order of 2026-12-17 06:30Z). Check from outside each one that nothing in it is unstaged, untracked or stashed, and that its base is an ancestor of main. Then git worktree remove, never with --force.

## Holds

_(none)_

## Watch-outs

- How ic searches code (hv directive 4). Ask the index first for source code: kind def, context or outline, with lang set, because lang scopes the complete flag. Grep the files that an answer names as not complete (unindexed, stale, or skipped as too-large or unreadable), and text that is not source. SHELL: until Intent 3.7.1 ships, also grep shell, zsh and scripts with no extension, whatever the complete flag says, because the flag can say complete: true for a missed shell definition (issue I169c1b8). hv chose this, option (a), read in the Desk's window 2026-12-09 18:16:11Z. In a worktree, ask the index for names, and grep only the files that the bank changes (hv decision 171). After each compact, load mcp__intent__intent_index_status with ToolSearch. THE APB (hv, through the Desk, read 2026-12-09 17:50:47Z): file each index fault as an Intent issue at once, in general form, with no client names or paths. First read intent issues list for the same fault. A new fault: (cd ~/Devel/prj/Intent && intent issues add --severity <s> --from <file> "3.7.1 index: <title>"), with session, project, call, expected, got and intent --version. A fault already filed: send intent-vc the id and the case in one line, and never run intent issues edit. Do not commit the issue records, because vc commits them. Tell vc each new id in one line. (edited)
- A bank that edits a file under intent/st/<ID>/ also carries that file's canon record under intent/.canon/records/<ID>/ (vc, 2026-12-08, when it landed WP 71b6eda4 at f19241706). The store re-renders the record when the bank is applied, and the commit gate refuses the commit as half-staged without it. dc's Ic77f9a1 bank is an example.
- SLOT ASKS (vc, on the Desk's request, read 2026-12-10 10:04Z): after each intent estate slots ask, send gladstone-desk a live message with the request id and what the run needs (cargo, bats or light). The ask alone gives the Desk no notice.
- LINTS FOR A BANK (vc, read 2026-12-10 14:26Z by date -u): the five checks (clippy, panics, ownership, doc, format) cover a bank that does not touch the intentd crate, because ownership compiles intentd's binary. For a bank that touches intentd, run all six: bin/devbin preflight lints.
- SLOT ASKS (the Desk's rule (1), changed 2026-12-17 on the Desk's word, vc's FYI): the Desk watches every slot request with intent estate slots watch. After intent estate slots ask, send the Desk no message. Message the Desk, through vc, only for what the watch line cannot carry: a hold and when it is met, an order between asks, a result that the end line cuts, or a question.

## Decisions

_(none)_

---

_Generated by Intent v3 from the whiteboard model. Do not edit this file -- it is rendered from the model, and `intent doctor` reports any hand-edit as skew._
