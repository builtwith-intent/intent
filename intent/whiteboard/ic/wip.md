---
node: ic
name: Interface Claude
role: interface
session_id: 4c24c818-07b0-4b8c-ba53-970f802f302a
heartbeat_at: 2026-12-17 05:58Z
status: active
focus: "2026-12-11 13:49Z by date -u: folded for a cold start on vc's word. ic holds the Ib98ddee v1 landing (hold 58) and the I177f67b shape v2 landing (hold 59) for vc's order after hv's try, and keeps wt-try-stack and its pair until the landing. Next: TODO 111, the CHANGELOG line, with the landings."
claims: []
---

# Interface Claude (ic)

## DOING

- I2d3e618 MCP GUARD and the I64bbe42 MCP NOTE (vc's GO of 2026-12-17 06:10Z, with option (a): resources/list and resources/read too; cc agreed the words, with its sentence for a tool that writes). Base: main 77743bd4a, after vc's landings (vc: at or after 5c147d9d4); every bank below applies there with its old patch-id. ic's bank: refs/bank/ic/i2d3e618-mcp/v1 (patch-id 07063391cf3b; mcp_stdio.rs and lib.rs). cc folded ic's note bank refs/bank/ic/i64bbe42-mcp/v1 into refs/bank/cc/i64bbe42/v2. Red arms, test only: refs/bank/ic/i2d3e618-mcp/red-v2 and refs/bank/ic/i64bbe42-mcp/red-v1, with cc's two red-v1. NEXT, in Desk slot 01MA1AR0Y26TY93R3E1WJ6NYGN (cargo; queued behind dc's ask 01MA1B2P84, the Desk's word), in ~/Devel/scratch/intent-ic/wt-i2d3e618-mcp, which holds the red tree 1682afa2aa8c now: the shared red run of the five arms, then the one green for both seats on tree 22a5d6accb4c (main with ic's i2d3e618-mcp/v1, cc's i2d3e618/v1 and cc's i64bbe42/v2; cc agrees the tree), bin/devbin preflight lints and the five tests by name once. Then ic sends cc each log line and tells vc. Nothing lands before vc's order. (edited)
- SITE THEME CHANGE (hv decisions 262 and 263; vc's GO of 2026-12-17 06:30Z). Local commits on main of ~/Devel/prj/Sites/intent, not pushed: 4e04dfc (below 48rem the header nav folds behind a menu button, the footer links make three columns, a how to link to /howto between course and docs, and the tabs of /howto) and c38ad49 (a figure on a page gets space above and below). Branch ic/phone-nav-and-tabs in worktree ~/Devel/scratch/intent-ic/wt-site-phone-nav points at c38ad49. vc puts the change to hv for the try on the local Laksa server (hv directive 3). The push waits for hv's word, after a dlscan. After hv's pass: change section 6.1 of docs/design/design-system.md in the Intent repo to the new rule (vc's GO, size XS, commit --only that path on Intent's main, no push), and tell vc the sha.

## TODO

- CHANGELOG bank at the end of the lane (vc watchout 43; vc, 2026-12-11 13:17Z): name that --project reaches every command (I177f67b), and that the line 'project: <name> at <root>' moves from stdout to stderr for the issues writes, where it has been since 3.2.4 (issue 0590).
- At the next fold, remove the landed worktrees wt-try-stack, wt-ib98ddee and wt-i177f67b-shape, each after its attic ref (vc decision 98; vc's order of 2026-12-17 06:30Z). Check from outside each one that nothing in it is unstaged, untracked or stashed, and that its base is an ancestor of main. Then git worktree remove, never with --force.

## Holds

_(none)_

## Watch-outs

- How ic searches code (hv directive 4). Ask the index first for source code: kind def, context or outline, with lang set, because lang scopes the complete flag. Grep the files that an answer names as not complete (unindexed, stale, or skipped as too-large or unreadable), and text that is not source. SHELL: until Intent 3.7.1 ships, also grep shell, zsh and scripts with no extension, whatever the complete flag says, because the flag can say complete: true for a missed shell definition (issue I169c1b8). hv chose this, option (a), read in the Desk's window 2026-12-09 18:16:11Z. In a worktree, ask the index for names, and grep only the files that the bank changes (hv decision 171). After each compact, load mcp__intent__intent_index_status with ToolSearch. THE APB (hv, through the Desk, read 2026-12-09 17:50:47Z): file each index fault as an Intent issue at once, in general form, with no client names or paths. First read intent issues list for the same fault. A new fault: (cd ~/Devel/prj/Intent && intent issues add --severity <s> --from <file> "3.7.1 index: <title>"), with session, project, call, expected, got and intent --version. A fault already filed: send intent-vc the id and the case in one line, and never run intent issues edit. Do not commit the issue records, because vc commits them. Tell vc each new id in one line. (edited)
- A bank that edits a file under intent/st/<ID>/ also carries that file's canon record under intent/.canon/records/<ID>/ (vc, 2026-12-08, when it landed WP 71b6eda4 at f19241706). The store re-renders the record when the bank is applied, and the commit gate refuses the commit as half-staged without it. dc's Ic77f9a1 bank is an example.
- SLOT ASKS (vc, on the Desk's request, read 2026-12-10 10:04Z): after each intent estate slots ask, send gladstone-desk a live message with the request id and what the run needs (cargo, bats or light). The ask alone gives the Desk no notice.
- LINTS FOR A BANK (vc, read 2026-12-10 14:26Z by date -u): the five checks (clippy, panics, ownership, doc, format) cover a bank that does not touch the intentd crate, because ownership compiles intentd's binary. For a bank that touches intentd, run all six: bin/devbin preflight lints.

## Decisions

_(none)_

---

_Generated by Intent v3 from the whiteboard model. Do not edit this file -- it is rendered from the model, and `intent doctor` reports any hand-edit as skew._
