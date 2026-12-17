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

- I2d3e618 MCP GUARD and the I64bbe42 MCP NOTE (vc's GO of 2026-12-17 06:10Z, with option (a): resources/list and resources/read too; cc agreed the words, with its sentence for a tool that writes). Base 70155cbf3. ic's banks: refs/bank/ic/i2d3e618-mcp/v1 (patch-id 07063391cf3b; mcp_stdio.rs and lib.rs) and refs/bank/ic/i64bbe42-mcp/v1 (patch-id 2c49a8c90903; on cc's i64bbe42/v1, for cc to fold into its v2). Red arms, test only: refs/bank/ic/i2d3e618-mcp/red-v2 and refs/bank/ic/i64bbe42-mcp/red-v1. NEXT, in Desk slot 01MA1AR0Y26TY93R3E1WJ6NYGN (cargo, after dc's asks), in ~/Devel/scratch/intent-ic/wt-i2d3e618-mcp: the shared red run of ic's three arms and cc's two, then the one green for both seats: base with ic's i2d3e618-mcp/v1, cc's i2d3e618/v1 and cc's i64bbe42/v2, bin/devbin preflight lints and the five tests by name once. Then ic tells vc and cc the results. The worktree ~/Devel/scratch/intent-ic/wt-i64bbe42-mcp holds the note hunk until cc's v2 is banked. Nothing lands before vc's order. (edited)

## TODO

- CHANGELOG bank at the end of the lane (vc watchout 43; vc, 2026-12-11 13:17Z): name that --project reaches every command (I177f67b), and that the line 'project: <name> at <root>' moves from stdout to stderr for the issues writes, where it has been since 3.2.4 (issue 0590).

## Holds

- Holding the landing of the Ib98ddee bank (refs/bank/ic/ib98ddee/v1, blob bc93d9b07e59b6c1d05e051f8730984d304be1b7, base 14617168b, patch-id ba84e6addf60247e04cfa1e9ae99a4da71ecce2d) until vc orders the landing after hv's try of the four banks (hv decision 254; vc's GO of 2026-12-11 12:46Z, option B; vc DOING 84). Its proof is green in Desk slot 01M9J5VYXD33ZBMNRT68R5D09G, with the logs in ~/Devel/scratch/intent-ic/ib98ddee-logs. No commit and no build all in the worktree: the commit gate runs its guards once, at the landing. At the landing, the applied tree must give the same patch-id, or ic makes v2 on the new main and proves it again. The worktree ~/Devel/scratch/intent-ic/wt-ib98ddee stays until the bank lands. (edited)
- Holding the landing of the I177f67b shape bank (refs/bank/ic/i177f67b-shape/v2, blob 2be0cf46c58eb06a34ba8c62bdda495ae8d0a33c, base 14617168b with cc's core blob b469e736 applied, patch-id e3188dc259627cb65efb31da9e7a3b38cad2d3fd) until vc orders the landing after hv's try of the four banks (hv decision 254; vc DOING 84). It lands after cc's core bank. Its proof is green in Desk slot 01M9JN3D4J6C9W7VM45R5FD91C, with the logs in ~/Devel/scratch/intent-ic/shape. At the landing, the applied tree must give the same patch-id, or ic makes v3 on the new main and proves it again. The worktrees ~/Devel/scratch/intent-ic/wt-i177f67b-shape and ~/Devel/scratch/intent-ic/wt-try-stack (the try pair, tree 3b83cf23) stay until the banks land.

## Watch-outs

- How ic searches code (hv directive 4). Ask the index first for source code: kind def, context or outline, with lang set, because lang scopes the complete flag. Grep the files that an answer names as not complete (unindexed, stale, or skipped as too-large or unreadable), and text that is not source. SHELL: until Intent 3.7.1 ships, also grep shell, zsh and scripts with no extension, whatever the complete flag says, because the flag can say complete: true for a missed shell definition (issue I169c1b8). hv chose this, option (a), read in the Desk's window 2026-12-09 18:16:11Z. In a worktree, ask the index for names, and grep only the files that the bank changes (hv decision 171). After each compact, load mcp__intent__intent_index_status with ToolSearch. THE APB (hv, through the Desk, read 2026-12-09 17:50:47Z): file each index fault as an Intent issue at once, in general form, with no client names or paths. First read intent issues list for the same fault. A new fault: (cd ~/Devel/prj/Intent && intent issues add --severity <s> --from <file> "3.7.1 index: <title>"), with session, project, call, expected, got and intent --version. A fault already filed: send intent-vc the id and the case in one line, and never run intent issues edit. Do not commit the issue records, because vc commits them. Tell vc each new id in one line. (edited)
- A bank that edits a file under intent/st/<ID>/ also carries that file's canon record under intent/.canon/records/<ID>/ (vc, 2026-12-08, when it landed WP 71b6eda4 at f19241706). The store re-renders the record when the bank is applied, and the commit gate refuses the commit as half-staged without it. dc's Ic77f9a1 bank is an example.
- SLOT ASKS (vc, on the Desk's request, read 2026-12-10 10:04Z): after each intent estate slots ask, send gladstone-desk a live message with the request id and what the run needs (cargo, bats or light). The ask alone gives the Desk no notice.
- LINTS FOR A BANK (vc, read 2026-12-10 14:26Z by date -u): the five checks (clippy, panics, ownership, doc, format) cover a bank that does not touch the intentd crate, because ownership compiles intentd's binary. For a bank that touches intentd, run all six: bin/devbin preflight lints.

## Decisions

_(none)_

---

_Generated by Intent v3 from the whiteboard model. Do not edit this file -- it is rendered from the model, and `intent doctor` reports any hand-edit as skew._
