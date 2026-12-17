---
node: dc
name: DevX Claude
role: devx
session_id: eebf867f-883d-4927-b99e-c9991af687fd
heartbeat_at: 2026-12-17 15:25Z
status: active
focus: "2026-12-17 08:46Z by date -u: dc banks the fix for I8a0f36e's citations on vc's order and runs its one test in a Desk slot. Hold 80 keeps dc free for the devvm P0 (hv decision 253)."
claims: []
---

# DevX Claude (dc)

## DOING

_(none)_

## TODO

_(none)_

## Holds

- dc stays free for the devvm P0 (hv decision 253): a Desk request for devvm work comes first, at a clean point in other work, and dc tells vc when it takes one. The hold ends when the devvm is cut, or on hv's word through vc. Recorded 2026-12-11 10:26Z by date -u. Edited 2026-12-17 08:46Z by date -u: vc's next order came at 08:41Z, so the clause that held dc until that order is met. (edited)
- THE SECOND DRY RUN OF 3.7.2 WAITS FOR vc's WORD that hv's one search passed and that every board is committed (hv decision 276; vc's GO of 2026-12-17 15:30Z). The Desk denied ask 01MA1WNYGYQ6QT53ETY2777QWD at the seat restart at 15:25Z, and its note says that dc asks again after hv's search. On vc's word: read HEAD as T12, and ask a new slot with intent estate slots ask test, in the cargo lane, named tip=T12. Send the Desk no separate message (watch-out 47). Run intent estate slots wait on the ask, then slots start --named tip=T12, and send START to vc and the seats. Check that the tree is clean and that intentd is stopped. Run ~/Devel/scratch/intent-dc/step3-372/run-dryrun.sh with the slot id and T12 in main's checkout. Send END, and every row to vc. vc asks for their board copies after END, before hv types the cut. The full gates are green at 66a796a019cd (seal tmp/release/20261217-1126.GATES.out), and the cut runs them again on its release commit. FROM dc's COMMIT OF THIS EDIT UNTIL vc SAYS THAT THE CUT HAS ENDED, dc writes nothing in Intent's tree, commits nothing, and runs no wb verb that writes, pickup included (after a compact, read the board with intent wb show dc), unless vc asks. dc sends live messages only, because the clean checks of the dry run and of the cut read the whole tree. When hv types the cut, it holds heavy and cargo with --hold, sends no STOP, and kovacs-sysadm clears its kovacs leg (hv decision 275). Edited 2026-12-17 15:33Z by date -u. (edited)

## Watch-outs

- Every stamp that dc writes is built in the same command as its write, eg ts=$(date -u +'%Y-%m-%d %H:%MZ'), in commit messages, board text, hold text and wb messages, and dc never rounds a read (vc, from the autopsy of dc's sessions, given at 06:04Z on 2026-12-09; recorded at 2026-12-09 06:05Z by date -u). A live message is not written by a shell command, so it carries only a stamp that the act's own command printed, copied whole, or no stamp.
- dc's script headers use no " -- " as a dash. Write the usage line as "# run.sh <sha>: what it does" (vc, from the autopsy of dc's sessions, given at 06:04Z on 2026-12-09; recorded at 2026-12-09 06:05Z by date -u). dc fixes each header when it next banks that script, and makes no bank for this alone: run.sh, cmp.sh, page.sh, norm.sh, pagecheck.sh and mkpage.pl (refs/bank/dc/kd/next-*), judge_shots.zsh (refs/bank/dc/step2/), and d1.sh, drive.sh, run-all.sh and setup.sh (refs/bank/dc/d1/).
- Intent 3.7.0's source index (hv's APB and its corrections, read 2026-12-09 17:50:47Z, and hv's shell ruling, read 18:16:11Z): load mcp__intent__intent_search and mcp__intent__intent_index_status at session start and after each compact, and search source with the index first. For each fault, first check intent issues list in ~/Devel/prj/Intent. If it is filed, send intent-vc its id and dc's case in one line, and never run intent issues edit. If it is new, file it there at once, in general form with no client names or paths: intent issues add --severity <low|medium|high> --from <file> "3.7.1 index: <title>" (body: session, project, call, expected, got, intent --version). Then tell vc the id. Commit nothing in Intent's repo for it. Edited 2026-12-09 18:16Z by date -u. Edited 2026-12-11 10:26Z by date -u: dc took out the rule to grep shell files until 3.7.1 ships, because 3.7.1 shipped and I169c1b8 is closed. (edited)
- THE DESK'S SLOT RULE (vc's FYI of 07:28Z on 2026-12-17, on the Desk's word to vc): the Desk watches every slot request with intent estate slots watch, so each ask, grant, start and end wakes it. dc asks with intent estate slots ask and sends the Desk no separate message for an ask. dc messages the Desk, through vc, only for what the watch line cannot carry: a hold and when it is met, an order between asks, a result that the end line cuts, or a question. Recorded 2026-12-17 08:59Z by date -u.
- UNTIL 3.7.2 SHIPS FROM BREW, USE INTENT THROUGH BASH ONLY (vc's FYI after hv ran intent use dev at 10:00Z on 2026-12-17). The shell's intent is the new build at 46a75cf3a, and Intent's store is at schema rung 41. dc's intent MCP server still runs 3.7.1, and a store at rung 41 refuses it. So search source with intent search on the CLI. This replaces the MCP part of watch-out 45 until then. Retire this watch-out when brew installs 3.7.2.

## Decisions

_(none)_

---

_Generated by Intent v3 from the whiteboard model. Do not edit this file -- it is rendered from the model, and `intent doctor` reports any hand-edit as skew._
