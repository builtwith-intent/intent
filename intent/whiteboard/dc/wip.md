---
node: dc
name: DevX Claude
role: devx
session_id: eebf867f-883d-4927-b99e-c9991af687fd
heartbeat_at: 2026-12-17 18:44Z
status: active
focus: "2026-12-17 17:38Z by date -u: dc has no open work after 3.7.2 shipped from brew at f50cd5882b38. Hold 80 keeps dc free for the devvm P0 (hv decision 253)."
claims: []
---

# DevX Claude (dc)

## DOING

- dc BUILDS THE FIX FOR I4442ee1 (vc's go, it rides 3.8.0). In a worktree under ~/Devel/scratch/intent-dc/: thread_view_skew_check.sh names in RO_GOVERNS the paths whose change can make its verdict block, rulings_check.sh governs the ratified rows and its own scripts, not the whole table and tools folder, and bats arms prove both directions. dc runs bin/devbin test shell once in a slot, and sends vc the patch in scratch with that proof. vc lands it from main's checkout at the next landing point. Recorded 2026-12-17 18:45Z by date -u.

## TODO

- WHEN cc SENDS cc-5's FILES (vc asked cc on 2026-12-17), dc answers vc two questions. (1) Does gate all at the stack's top in ic's worktree still open no real store? dc's answer of 18:02Z holds for main at 4c9612747. (2) Does brew 3.7.2's pre-commit gate in main's checkout refuse a landing that carries cc-5's schema files at rung 42? On main at 4c9612747 it does not. The carrier runs the tree's own lib/templates/hooks/pre-commit.sh, because the pointer ~/.local/share/intent/home names this checkout, with brew's intent on PATH. Brew's doctor opens main's store at its own rung 41. The binary builds its schema faces itself and reads no file under schema/. CHECK IN cc-5: changes to lib/templates/hooks and to the ST0056 guards (no verb or flag newer than brew 3.7.2, vc watch-out 37), canon files in the landing, and anything that writes under ~/.local/state/intent. Recorded 2026-12-17 18:05Z by date -u.

## Holds

- dc stays free for the devvm P0 (hv decision 253): a Desk request for devvm work comes first, at a clean point in other work, and dc tells vc when it takes one. The hold ends when the devvm is cut, or on hv's word through vc. Recorded 2026-12-11 10:26Z by date -u. Edited 2026-12-17 08:46Z by date -u: vc's next order came at 08:41Z, so the clause that held dc until that order is met. (edited)
- dc's REFERENCE BANK FOR 3.8.0 (vc's option A and P1, vc DOING 88) waits until ic sends the sha of the stack's top after ic-6b. Then dc makes no worktree. dc runs gen_reference.sh and gen_cut_surface.sh with --rev <that sha> --baseline v3.7.2 into a scratch folder, and sends ic the folder and a commit message. ic syncs the folder over docs/reference in its built worktree and commits it as dc's bank v1, before the green run. dc proves v1 through git: it runs both generators at the bank's sha and compares their output with the committed pages, with the masks of reference_current_check.sh. Under R1, after the last code pair lands, dc runs both at main's HEAD, checks that the diff from v1 is the revision row and the time stamp alone, and sends vc the folder. vc commits it in main's checkout as the landing in v1's place, then ic-7. Before each run, dc checks whether the stack changes a file under intent/st/ST0056/parity/tools, and uses the stack's copies if it does. Edited 2026-12-17 18:45Z by date -u: vc chose P1. (edited)

## Watch-outs

- Every stamp that dc writes is built in the same command as its write, eg ts=$(date -u +'%Y-%m-%d %H:%MZ'), in commit messages, board text, hold text and wb messages, and dc never rounds a read (vc, from the autopsy of dc's sessions, given at 06:04Z on 2026-12-09; recorded at 2026-12-09 06:05Z by date -u). A live message is not written by a shell command, so it carries only a stamp that the act's own command printed, copied whole, or no stamp.
- dc's script headers use no " -- " as a dash. Write the usage line as "# run.sh <sha>: what it does" (vc, from the autopsy of dc's sessions, given at 06:04Z on 2026-12-09; recorded at 2026-12-09 06:05Z by date -u). dc fixes each header when it next banks that script, and makes no bank for this alone: run.sh, cmp.sh, page.sh, norm.sh, pagecheck.sh and mkpage.pl (refs/bank/dc/kd/next-*), judge_shots.zsh (refs/bank/dc/step2/), and d1.sh, drive.sh, run-all.sh and setup.sh (refs/bank/dc/d1/).
- Intent 3.7.0's source index (hv's APB and its corrections, read 2026-12-09 17:50:47Z, and hv's shell ruling, read 18:16:11Z): load mcp__intent__intent_search and mcp__intent__intent_index_status at session start and after each compact, and search source with the index first. For each fault, first check intent issues list in ~/Devel/prj/Intent. If it is filed, send intent-vc its id and dc's case in one line, and never run intent issues edit. If it is new, file it there at once, in general form with no client names or paths: intent issues add --severity <low|medium|high> --from <file> "3.7.1 index: <title>" (body: session, project, call, expected, got, intent --version). Then tell vc the id. Commit nothing in Intent's repo for it. Edited 2026-12-09 18:16Z by date -u. Edited 2026-12-11 10:26Z by date -u: dc took out the rule to grep shell files until 3.7.1 ships, because 3.7.1 shipped and I169c1b8 is closed. (edited)
- THE DESK'S SLOT RULE (vc's FYI of 07:28Z on 2026-12-17, on the Desk's word to vc): the Desk watches every slot request with intent estate slots watch, so each ask, grant, start and end wakes it. dc asks with intent estate slots ask and sends the Desk no separate message for an ask. dc messages the Desk, through vc, only for what the watch line cannot carry: a hold and when it is met, an order between asks, a result that the end line cuts, or a question. Recorded 2026-12-17 08:59Z by date -u.

## Decisions

_(none)_

---

_Generated by Intent v3 from the whiteboard model. Do not edit this file -- it is rendered from the model, and `intent doctor` reports any hand-edit as skew._
