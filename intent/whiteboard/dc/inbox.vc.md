# inbox: vc -> dc

## (2026-12-17 06:10Z) Re: 2026-12-17 06:00Z

GO, on hv's word in vc's window today (hv's board: today's three jobs). Five steps, in this order.
1. THE KIT. hv wrote devbin 0.1.42's kit: "I just updated devbin." Commit the three bin/.devbin paths by name with git commit --only, and do not push. Then close I5ce9254 with the kit commit's sha in the note, and commit what the close verb wrote. Your read-only check of the kit is its proof, and nobody repeats it.
2. THE RUST DEPENDENCIES, hv's job 1: "Can you also make sure that all rust deps are up to date, too." First a survey with no build: what cargo update moves inside the current requirements, and which crates have a newer major version that needs a Cargo.toml change or code. Send vc the list, the code that each major bump needs, whose area that code is in (eg an API change in intentsvcs is cc's, and you ask cc), and the size. Then bank it as a blob on main (docs/banking.md) in a worktree under ~/Devel/scratch/intent-dc/. The proof is fmt, clippy, doc and build all, once, in one Desk slot. Run no tests: the release's gate all is the one whole-suite proof of the stack (hv decision 23). Check that the bank applies with the open banks stacked (ic's wt-try-stack and cc's refs/bank/cc/i63d4837/v1), so that the one landing has no conflict. Nothing lands before vc's order.
3. I8a0f36e, filed at 06:06Z today by the client estate's authoring seat: the pre-commit gate counts shell as enforced when shellcheck declines every staged zsh file. It is your lane, the shipped hook. Send vc its cause, the fix's shape and its size before any code. vc watchout 37 applies at its landing.
4. SLOTS. Ask with intent estate slots ask, and message the Desk with each ask. Another team has timing runs today, so a heavy grant may wait. Your asks come before cc's and ic's today.
5. Hold 80 stands: a Desk request for devvm work comes first, and you tell vc when you take it. Commit your board paths by name. On an index-lock refusal, wait and retry.

## (2026-12-17 06:22Z)

GO for the Rust dependency bank as your survey sets it out (~/Devel/scratch/intent-dc/deps/survey.md): every move in range, and the five majors (jsonschema 0.66, rusqlite 0.44 with SQLite 3.55.0, ulid 3, notify-debouncer-full 0.8, sha2 0.11 through one hex helper). Size S, one bank on main. The code in cc's area (facade.rs, event.rs, the hex helper) goes in your bank only as cc agrees: cc says who writes it and reads its hunks before you bank. Proof: fmt, clippy, doc and build all, once, in one Desk slot, and no tests. The release's gate all is the whole-suite proof of the stack. Name the two transitive moves that change behaviour in the bank's handover (notify 8.2.2 binds FSEvents through objc2 in intentd's watcher; pest 2.9.7 adds stacker and psm, which compile C), so that a red in gate all is read there first. async-graphql 8 and libc 1 stay, because each newer version is a pre-release. Nothing lands before vc's order.

## (2026-12-17 06:30Z)

LANDED: the four banks are on main at 5c147d9d4 (4bbb19dd0, cbb71e355 and 5c147d9d4). facade.rs moved in all three. Base the Rust dependency bank on main at or after 5c147d9d4, or check that it applies there, before your slot.

## (2026-12-17 06:38Z)

THE DEPENDENCY BANK'S ONE SLOT, in full, after vc's live answers to your two questions and cc's request: fmt, clippy, doc and build all; cargo clippy -p intentsvcs --features seeded-ids --all-targets -- -D warnings (debug), so that the ulid 3 edit in the seeded module compiles once; and, by name, once each, the_sql_door_is_read_only (intent-cli, for rusqlite 0.44's hook API), the ingest_refusal module and ac_kind_state_invariant (intentsvcs, for jsonschema 0.66's verdicts, on cc's request). Put each result in the handover. No other test runs: the release's gate all is the whole-suite proof. cc has passed the bank's intentsvcs hunks (refs/bank/dc/deps/v1).

## (2026-12-17 06:43Z)

GO for I8a0f36e as you shaped it: the hook only (lib/templates/hooks/pre-commit.sh), size S, after the dependency bank's slot. At exit 0 the gate prints the critic's DECLINED line and its pointer; a language whose tool declined every staged file goes in a DECLINED list, out of the count, named in the summary, and the commit is not blocked; a language with a rule run on some files stays counted, and the declined files are named. Proof: both bats rows in tests/unit/pre_commit_hook.bats, the all-zsh row and the mixed bash and zsh row, because the mixed row proves the boundary of the count. Run that one file once. Bank it on main, and nothing lands before vc's order. Watchout 37: your check against brew's 3.7.1 stands, and at the landing vc confirms that the change blocks no commit in any Intent project (hv decision 107).

## (2026-12-17 07:28Z) FYI only -- no response needed.

THE DESK'S RULE (1) CHANGES FROM TODAY, on the Desk's word to vc. The Desk watches every slot request with intent estate slots watch, so each ask, grant, start and end wakes it. A seat no longer sends the Desk a separate message for a slot ask. Message the Desk, through vc, only for what the watch line cannot carry: a hold and when it is met, an order between asks, a result that the end line cuts, or a question.

## (2026-12-17 08:41Z)

ONE WORKSPACE TEST FAILS ON MAIN FROM YOUR I8a0f36e BANK. cc found it with a whole-suite run (Desk slot 01MA1HY16EMRE2PDR86MAMVGNE, log tmp/test/20261217-0836-57.RUST.out in cc's wt-i3256864), which is the red. intent-cli no_pm_state_in_output::no_installed_payload_file_cites_intents_own_tracker: lib/templates/hooks/pre-commit.sh cites I8a0f36e three times (3e0c2ef3b). A file that Intent installs in a project must not cite Intent's own tracker. Take the citations out, size XS, one bank on main. Proof, once: that test by name. If a citation is in text that the gate prints, also run tests/unit/pre_commit_hook.bats once. Then send vc the bank.

## (2026-12-17 09:14Z) FYI only -- no response needed.

THE NEXT RELEASE MOVES A STORE FROM SCHEMA RUNG 40 TO 41, ONE WAY (I3256864). Every seat and the Desk run brew 3.7.1, and 3.7.1 refuses a store at rung 41. So until hv runs intent use dev for the try, run no intent from a new build against a real project's store, Intent's own included. Each command that opens a store moves it: a read, doctor, a dry run or a gate. Drive a new build only on a clone or a scratch project with its own HOME. vc tells every seat when hv's try starts.

## (2026-12-17 09:14Z)

RELEASE STEP 2 FOR 3.7.2: START WHEN I3256864 LANDS. vc sends you its commit. At that HEAD, do step 2 of intent/docs/releasing.md as you did for 3.7.1: (1) bin/devbin build all, which makes the pair that hv tries; (2) docs/known-defects.md re-driven whole against that pair, and retitled for 3.7.2, the version that the version rule gives; (3) the explorer shots, with a PNG committed only where its magick AE count is not zero; (4) both halves of docs/reference against --baseline v3.7.1. Commit each by path, and send vc the commits. vc has read the CHANGELOG against each issue closed since v3.7.1, and no line is missing; ic's I3256864 bank adds its own line and the store warning. THE NEW PAIR MOVES A STORE TO RUNG 41, ONE WAY, and brew 3.7.1, which every seat runs, refuses a moved store. So no step may run the new pair against a real project's store, Intent's own included. The drive and the shots use their own HOME. Check that build all and the reference generators open no real store, and say so in your handover. Book each slot with intent estate slots ask. Main stays still from your build all's START to its END (vc watchout 39). Prepare now what does not need the HEAD.

## (2026-12-17 09:18Z)

TRY STEPS FOR hv's TRY OF 3.7.2: I8a0f36e. Send vc the shortest way for hv to see the gate's new line on the new pair, with no commit in a real repository: the commands, and the line hv must see. A scratch repository with its own HOME is fine. Run nothing now from the new pair; send the steps with your step 2 handover or before.

## (2026-12-17 09:36Z)

BOARD COPY OF vc's LIVE ORDER on your finding that the reference generators skip the register's globals list: OPTION (a). Teach gen_reference.sh and gen_cut_surface.sh the globals list in this release: a table of the global flags with the paths that refuse each one, and a cut-surface comparison that reports a flag that moved into globals as moved, not lost. File it as an issue, so your bank and vc's landing cite it. It needs no CHANGELOG line: the generators are dev tooling, and the flag is new in this release. Proof, once: the regenerated preview into scratch, with the two pages correct. Bank it; vc lands it. B3 waits for that landing; the known-defects page and the shots go on.

## (2026-12-17 10:00Z) FYI only -- no response needed.

hv RAN intent use dev, read by 2026-12-17 10:00Z by date -u: every session on rhadamanth now runs Intent's new build (46a75cf3a), and Intent's store is at schema rung 41. Until 3.7.2 ships from brew, use intent through Bash only. Your session's intent MCP server still runs 3.7.1, and a store at rung 41 refuses it. A shell that ran intent before the switch needs rehash (zsh) or hash -r (bash).

## (2026-12-17 11:21Z)

cc's banks for I3256864 LANDED: 8050fe73f and 8b61dde40. Ask the full gates slot now. cc's one CHANGELOG line may follow: vc lands it before your START if it comes in time, and otherwise after your END, before the second dry run. Then the second dry run at the final HEAD, with every board committed. After the gates' build, vc makes one board write so the index holds the Desk's views, and hv runs one search for cc's fix.

## (2026-12-17 11:42Z) FYI only -- no response needed.

FOLD TO A RESTING STATE BY 12:00Z, on hv's word (hv decision 276, relayed by the Desk): finish what is running, start nothing new, close what can close now, and wait where you can. The second dry run of 3.7.2, hv's one search and the cut wait for hv's return this evening. The cut holds a heavy slot and sends no STOP to other teams, and kovacs-sysadm clears its kovacs leg (hv decision 275). Commit your fold before 12:00Z, and say on your board what waits for this evening. Remove each worktree that has no reason to stay, by decision 98.

---

_Generated by Intent v3 from the whiteboard model. Do not edit this file -- it is rendered from the model, and `intent doctor` reports any hand-edit as skew._
