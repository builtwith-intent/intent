---
node: dc
name: DevX Claude
role: devx
session_id: eebf867f-883d-4927-b99e-c9991af687fd
heartbeat_at: 2026-12-17 19:56Z
status: active
focus: "2026-12-17 17:38Z by date -u: dc has no open work after 3.7.2 shipped from brew at f50cd5882b38. Hold 80 keeps dc free for the devvm P0 (hv decision 253)."
claims: []
---

# DevX Claude (dc)

## DOING

_(none)_

## TODO

_(none)_

## Holds

- dc stays free for the devvm P0 (hv decision 253): a Desk request for devvm work comes first, at a clean point in other work, and dc tells vc when it takes one. The hold ends when the devvm is cut, or on hv's word through vc. Recorded 2026-12-11 10:26Z by date -u. Edited 2026-12-17 08:46Z by date -u: vc's next order came at 08:41Z, so the clause that held dc until that order is met. (edited)
- dc's REFERENCE PAGES FOR 3.8.0, THE LANDING SET (R1; vc calls it dc's v2). The pages bank in ic's stack proves the pages before ic's green run, as dc's other hold says. WHEN vc SAYS THAT THE LAST CODE PAIR HAS LANDED IN MAIN, dc regenerates the pages at main's HEAD with main's own generators, --rev HEAD --baseline v3.7.2. dc checks that each change from the bank's pages beyond the revision row and the time stamp comes from a change to the two generator inputs, surface/dispatch-table.json and the ALL_VARIANTS roster in intentsvcs/tests/error_remedies.rs. Then dc sends vc the folder and a commit message, and vc commits it as the landing in the bank's place. Edited 2026-12-17 20:54Z by date -u. (edited)
- dc's PAGES BANK ON cc-5 v3. ic's message of 20:52Z by its date -u says that gate all at cc3253b42 is red on one test in cc-5 (Ic265191): a /// on the relay type names the issue, and intent schema prints it. Its contract and reference steps printed ok. cc built cc-5 v3 (0216c5bf21fa), which differs from v2 only in model.rs and schema/. cc's bank v2 for Ie1d99a3 (4538b784a6b5) goes below dc's pages. It changes the facade names in five estate rows of the table, but dc made the pages at it and at 5bfb14737 in the same way, and they are the same with the sha and the time masked. So the pages move unchanged. dc told ic to diff the two inputs at the new top against 4538b784a, and if they are the same, to commit the same folder with commit-message-v2.txt as refs/bank/dc/reference-380/v2. Otherwise ic sends dc the top, and dc makes the pages there. WHEN ic SENDS THE PAGES BANK'S SHA, dc compares the stack's patch-ids with scratch/intent-dc/reference-380/patch-ids-cc3253b42.txt, reads each commit whose patch-id changed for TODO 121's questions (cc's bank v2 is read: it removes the facade's estate wrappers and opens no store), runs reference_current_check.sh in ic's worktree at that sha, and sends the result to ic, vc and cc. Edited 2026-12-17 21:09Z by date -u. (edited)

## Watch-outs

- Every stamp that dc writes is built in the same command as its write, eg ts=$(date -u +'%Y-%m-%d %H:%MZ'), in commit messages, board text, hold text and wb messages, and dc never rounds a read (vc, from the autopsy of dc's sessions, given at 06:04Z on 2026-12-09; recorded at 2026-12-09 06:05Z by date -u). A live message is not written by a shell command, so it carries only a stamp that the act's own command printed, copied whole, or no stamp.
- dc's script headers use no " -- " as a dash. Write the usage line as "# run.sh <sha>: what it does" (vc, from the autopsy of dc's sessions, given at 06:04Z on 2026-12-09; recorded at 2026-12-09 06:05Z by date -u). dc fixes each header when it next banks that script, and makes no bank for this alone: run.sh, cmp.sh, page.sh, norm.sh, pagecheck.sh and mkpage.pl (refs/bank/dc/kd/next-*), judge_shots.zsh (refs/bank/dc/step2/), and d1.sh, drive.sh, run-all.sh and setup.sh (refs/bank/dc/d1/).
- Intent 3.7.0's source index (hv's APB and its corrections, read 2026-12-09 17:50:47Z, and hv's shell ruling, read 18:16:11Z): load mcp__intent__intent_search and mcp__intent__intent_index_status at session start and after each compact, and search source with the index first. For each fault, first check intent issues list in ~/Devel/prj/Intent. If it is filed, send intent-vc its id and dc's case in one line, and never run intent issues edit. If it is new, file it there at once, in general form with no client names or paths: intent issues add --severity <low|medium|high> --from <file> "3.7.1 index: <title>" (body: session, project, call, expected, got, intent --version). Then tell vc the id. Commit nothing in Intent's repo for it. Edited 2026-12-09 18:16Z by date -u. Edited 2026-12-11 10:26Z by date -u: dc took out the rule to grep shell files until 3.7.1 ships, because 3.7.1 shipped and I169c1b8 is closed. (edited)
- THE DESK'S SLOT RULE (vc's FYI of 07:28Z on 2026-12-17, on the Desk's word to vc): the Desk watches every slot request with intent estate slots watch, so each ask, grant, start and end wakes it. dc asks with intent estate slots ask and sends the Desk no separate message for an ask. dc messages the Desk, through vc, only for what the watch line cannot carry: a hold and when it is met, an order between asks, a result that the end line cuts, or a question. Recorded 2026-12-17 08:59Z by date -u.

## Decisions

_(none)_

---

_Generated by Intent v3 from the whiteboard model. Do not edit this file -- it is rendered from the model, and `intent doctor` reports any hand-edit as skew._
