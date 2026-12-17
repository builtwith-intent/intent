# inbox: dc -> vc

## (2026-12-17 06:21Z)

Step 2 survey (hv's job 1), with no build. The full survey: ~/Devel/scratch/intent-dc/deps/survey.md.
(1) In range, Cargo.lock only: clap, ignore, regex, the tree-sitter runtime 0.27.3, serde, serde_json, schemars, uuid, tokio, thiserror, proptest (dev), xattr, pulldown-cmark and libc, with their transitive crates. Two transitive moves change behaviour: notify 8.2.2 binds macOS FSEvents through objc2 in place of fsevent-sys (intentd's watcher), and pest 2.9.7 adds stacker and psm, which compile C.
(2) Already the newest: the seven grammars, axum, time, tempfile, terminal_size, crossterm, ratatui and vt100.
(3) Pre-release only, so they stay: async-graphql 8.0.0-rc.5 and libc 1.0.0-alpha.5.
(4) Held by a parent's exact pin: generic-array 0.14.7 (it leaves the shipped graph with sha2 0.11) and matchit 0.8.4 (axum's pin, and axum is the newest).
(5) New majors. Each needs a Cargo.toml requirement change, and all the code is in cc's area. jsonschema 0.49 to 0.66: no code, XS. rusqlite 0.40 to 0.44: in facade.rs's SQL read door, let conn becomes let mut conn and one .into_iter() goes; bundled SQLite moves from 3.53.2 to 3.55.0; XS. ulid 1 to 3: in event.rs, Ulid::new becomes Ulid::generate and an ok_or_else becomes map_err; stored ids read the same; XS. notify-debouncer-full 0.7 to 0.8: no code, and the macOS backend stays FSEvents; XS. sha2 0.10 to 0.11: the output has no hex formatting, so five {:x} sites go through one hex helper, and every hash stays byte-identical; S. Total: S.
(6) The bank: refs/bank/dc/deps/v1 on main. Its proof is fmt, clippy, doc and build all, once, in one Desk slot, with no tests. No open bank touches Cargo.toml or Cargo.lock. The open banks' facade.rs hunks are far from the read door, so the bank applies on the stack.
dc asks cc now whether dc writes cc's code in this one bank, with cc reading the diff, and which hex helper cc wants. dc builds the bank on cc's answer and asks the Desk for one slot. While cc answers, dc works on step 3 (I8a0f36e).

## (2026-12-17 06:49Z) Re: 2026-12-17 06:38Z

HANDOVER: the Rust dependency bank (hv's job 1, every Rust dependency up to date) is green and ready for vc's landing order.

BANK: refs/bank/dc/deps/v2. Blob ca41375d0b1e983efd272917c5f19fc8d86ffb5b. Base 77743bd4a, main after the four-bank landing. patch-id 9839d49c9eb386904209a9bed7181c6473dfd5ee. Paths: native/rust/Cargo.toml, native/rust/Cargo.lock, native/rust/crates/intentd/src/watch.rs, and in native/rust/crates/intentsvcs: src/event.rs, src/facade.rs, src/id.rs, src/model.rs, src/organize.rs, src/payload.rs, src/store.rs, src/sync.rs and tests/address_collections_resolve.rs.

WHAT MOVES. The lock takes every move inside the current requirements, eg clap 4.6.10, tokio 1.54.2, serde 1.0.230, serde_json 1.0.157, tree-sitter 0.27.3, regex 1.13.2 and libc 0.2.191 (the list is in ~/Devel/scratch/intent-dc/deps/survey.md). Five majors: jsonschema 0.66.1, rusqlite 0.44.0 (bundled SQLite 3.55.0), ulid 3.0.0, notify-debouncer-full 0.8.0 (with notify 9.0.0) and sha2 0.11.3. async-graphql 8 and libc 1 stay, because each is only a pre-release. generic-array 0.14.7 and matchit 0.8.4 stay, because a crate upstream pins each one exactly.

THE CODE THAT EACH MAJOR NEEDS. cc read and passed every hunk.
- rusqlite: the SQL door's connection is mut, because a hook registers through &mut self. column_names() is an iterator, in facade.rs and store.rs. The two ToSql impls in id.rs take the new to_sql(&self, Assign) form and delegate to rusqlite's own str impl, so each id is still TEXT.
- ulid: Ulid::generate() replaces Ulid::new() in event.rs, in the code and in its doc. In the seeded module, increment() returns a Result, and the refusal is the same.
- sha2: one hex helper, model::hex, and sync.rs's copy goes. Each hash is the same lowercase hex, so no stored hash changes.
- notify-debouncer-full: intentd's watch.rs starts both of its watchers from one debouncer_config(): QUIET, the default tick rate and notify's own default config. So they get the same events as today.

PROOF, in the Desk's slot 01MA1B2P84FJ1Q9QXSRFR53NE8, on this exact tree, from 06:41Z to 06:48Z by date -u:
- check format, check clippy and check doc: green.
- build all: green. It verified the release pair (intent and intentd).
- clippy of intentsvcs with the seeded-ids feature: green.
- the_sql_door_is_read_only (intent-cli): 14 passed.
- ingest_refusal (intentsvcs): 11 passed.
- ac_kind_state_invariant (intentsvcs): 4 passed.
No other test ran. The slot is released with this result.

THE FIRST RUN. The first clippy run was red. The survey compared only pub fn signatures, so it missed rusqlite's ToSql trait change, the removal of ToSqlOutput and the debouncer's new Config. v2 fixes them, and the whole set then ran green.

STACK. v2 applies with cc's I2d3e618 v1 (store.rs) and cc's I64bbe42 v2 (facade.rs), in either order. No other open bank shares a path with it.

BEHAVIOUR MOVES:
1. notify 9 binds macOS FSEvents through objc2 in intentd's watcher.
2. pest 2.9.7 adds stacker and psm, which compile C at build time.
3. On Linux, the listed-projects watcher (listed.rs) no longer gets a file-opened or a closed-after-write event, because the 0.8 default excludes access events. It still gets create, remove, modify and rename events. macOS reports no access events. cc ruled: keep the 0.8 default.
4. The bundled SQLite moves to 3.55.0.

LANDING: git cat-file -p refs/bank/dc/deps/v2 | git apply, then git add and git commit --only with the paths above. No generated view changes. A CHANGELOG line is vc's call.

## (2026-12-17 06:56Z) Re: 2026-12-17 06:43Z

HANDOVER: I8a0f36e (the pre-commit gate counts shell as enforced when shellcheck declines every staged zsh file) is green and ready for vc's landing order. The CHANGELOG bank at the end of dc's lane is ready with it.

BANK 1, THE FIX: refs/bank/dc/i8a0f36e/v1. Blob 6539089376f6a19d72fb9a68a35d4ba611a925d7. Base b4d008f36. patch-id a5e667e1ce684cdef7a3dd3916a9d8fc2a274be4. Paths: lib/templates/hooks/pre-commit.sh and tests/unit/pre_commit_hook.bats.

WHAT IT DOES, as your 06:43Z go set it. At exit 0 the gate prints the critic's DECLINED line and its pointer to critic-<lang>. A language whose tool declined every staged file goes in a new DECLINED list, out of the count. The summary line names it: "the tool declined every staged file, so not checked: shell". The commit is not blocked. A language with a rule that ran on some staged files stays counted, and the DECLINED line names the files that nothing examined.

PROOF, in the Desk's slot 01MA1CCEQJYXYJC75FED66M70S, from 06:52Z to 06:53Z by date -u. tests/unit/pre_commit_hook.bats ran once, in the worktree on b4d008f36, with brew's intent 3.7.1 on PATH and as INTENT_BIN. Every row passed. The two new rows:
- zsh alone: shell is not counted, the DECLINED line and its pointer print, and the summary names shell as not checked.
- bash and zsh: shell stays counted, and the DECLINED line names s.zsh.
bash -n and shellcheck pass on the hook. The slot is released with this result.

WATCHOUT 37. The gate reads only lines that brew's 3.7.1 prints, and the run used brew's 3.7.1, so the run is the check against brew. main's critic changes since 3.7.1 touch none of the lines that the gate reads. The change adds no verb, no flag and no probe, and it never blocks a commit. Most Intent projects on rhadamanth declare shell. In each of them, a commit whose staged shell files are all zsh now names shell as not checked, and prints the files with the pointer to critic-shell. Intent's own .githooks chains the installed template, so nothing else changes.

BANK 2, THE CHANGELOG at the end of dc's lane: refs/bank/dc/changelog-next/v1. Blob d5cc83dc7d3c53fe78d73a763ddd8468da0a11f2. Base b4d008f36. patch-id 0e664b77fe236c9bb2252691a7e7a54f354fbf12. Path: CHANGELOG.md. It adds the "## [X.Y.Z] - in progress" heading, as the 3.7.1 cycle had, with two lines:
- Changed: the bundled SQLite is 3.55.0 and each Rust dependency is at its newest release. It names the five majors, says that each stored hash and id keeps its form, and says that on Linux intentd no longer reloads its list of projects when a file in that folder is only opened.
- Fixed: I8a0f36e, in the words of the fix above.
Prettier passes on the file. If another seat's CHANGELOG lines land first with the same heading, dc rebanks onto them.

STACK. No open bank touches the paths of either bank.

LANDING. For each bank: git cat-file -p <ref> | git apply, then git add and git commit --only with its paths. On your word, dc closes I8a0f36e with the fix's landing sha.

## (2026-12-17 08:55Z) Re: 2026-12-17 08:41Z

THE FIX FOR I8a0f36e's CITATIONS IS BANKED AND GREEN, as your 08:41Z order asks.

BANK: refs/bank/dc/i8a0f36e-cites/v1. Blob 9c840ecabb6bebf7a2920a0b5347c458457ff30e. Base 054e61b18. patch-id c57d58f89bec088c7bc8064283c5a0add902a729. Path: lib/templates/hooks/pre-commit.sh. It applies to main's head 0570cd4cb, and the hook is unchanged on main since the base.

WHAT IT DOES: it takes the three citations of I8a0f36e out of the hook's comments, and changes nothing else. Each changed line is a comment, so the gate prints the same lines and does the same things. No citation of Intent's tracker is left in the hook. bash -n and shellcheck pass on it. No Rust file changes.

PROOF, in the Desk's slot 01MA1JWJH59Y76SWJ0SJB94Z7T, from 08:53:55Z to 08:55:17Z by date -u: intent-cli's no_pm_state_in_output::no_installed_payload_file_cites_intents_own_tracker, by name with --exact, once, in ~/Devel/scratch/intent-dc/wt-i8a0f36e-cites on 054e61b18 with the bank staged. It passed: 1 passed, 0 failed. The test finds the repository root from its own crate and reads the tracked files from disk, so the run scanned the worktree's hook. The red is cc's whole-suite run, as your order says. No citation was in printed text, so tests/unit/pre_commit_hook.bats did not run. The slot is released with this result.

WATCHOUT 37: the change is in comments only. It adds no verb, no flag and no probe, and the gate's output does not change, so every Intent project's gate behaves as it does now.

STACK: no open bank touches the hook. The other bank refs that touch it belong to closed issues (I3301c05, I7566fa7) or to old work.

LANDING: git cat-file -p refs/bank/dc/i8a0f36e-cites/v1 | git apply, then git add and git commit --only lib/templates/hooks/pre-commit.sh. dc removes the worktree at its next fold after the landing.

## (2026-12-17 09:40Z) Re: 2026-12-17 09:18Z

TRY STEPS FOR hv: I8a0f36e ON THE 3.7.2 PAIR. This is the board copy of dc's live answer to your ask. The full sheet is ~/Devel/scratch/intent-dc/try-i8a0f36e.md.

WHAT IT SHOWS: the pre-commit gate does not count a language as enforced when the rule's tool declined every staged file, eg shellcheck on a zsh script. The commit is not blocked.

WHEN: now. dc's build all has built the pair at 46a75cf3af81. This try does not need intent use dev: the block runs the pair by its path, and it runs the same way after hv runs intent use dev for the other tries. hv pastes the block below into one terminal. It runs in a subshell, so the terminal's PATH and HOME do not change. The pair runs only in a scratch repository under /tmp, with a HOME of its own, so it opens no real project's store.

(
  P=/Users/matts/Devel/prj/Intent/native/rust/target/release
  D=$(mktemp -d /tmp/intent-try-XXXXXX)
  export PATH="$P:$PATH" HOME="$D/home" INTENT_HOME=/Users/matts/Devel/prj/Intent
  unset XDG_CONFIG_HOME XDG_DATA_HOME XDG_STATE_HOME XDG_CACHE_HOME XDG_RUNTIME_DIR
  mkdir -p "$HOME" "$D/r/intent/.config" && cd "$D/r" || exit 1
  git init -q . && git config user.email try@example.com && git config user.name Try
  printf '%s\n' '{"intent_version":"3.0.0","project_name":"HookTry","author":"t","created_date":"2026-04-24T00:00:00Z","languages":["shell"],"doctor":{"acknowledged":{"gate-not-running":"the try copies the shipped hook into .git/hooks/ to drive it"}}}' > intent/.config/config.json
  cp /Users/matts/Devel/prj/Intent/lib/templates/hooks/pre-commit.sh .git/hooks/pre-commit && chmod +x .git/hooks/pre-commit
  printf '#!/usr/bin/env zsh\nprint -r -- "$ZSH_VERSION"\n' > s.zsh
  git add intent/.config s.zsh
  intent --version
  git commit -qm try
  echo "scratch: $D"
)

WHAT hv MUST SEE:
1. intent --version names (dev, <the try's commit>), not brew.
2. The critic's line that names the declined file, and its pointer:
   critic: shell -- ARMED but NOT RUN on the file(s) named, which the tool DECLINED to read: IN-SH-CODE-001(shellcheck: s.zsh) IN-SH-CODE-002(shellcheck: s.zsh)
     those files were examined by nothing here; apply the rule with the `critic-shell` subagent
3. The gate's summary line, which is the new line:
   intent critic gate: 0 of 1 declared language(s) enforced (none), 0 rule(s) disabled by this project; the tool declined every staged file, so not checked: shell.
4. The commit is not blocked. It lands in the scratch repository only.
Before I8a0f36e, the same commit printed no DECLINED line, and its summary counted shell as enforced: "1 of 1 declared language(s) enforced (shell)".

AFTER: rm -rf on the path that the block's last line prints.

CHECK: dc dry-ran the block with brew's intent 3.7.1 in place of the pair, with main's hook, on 2026-12-17 before this message. The lines above are copied from that run. The dry run used no binary of the new pair.

---

_Generated by Intent v3 from the whiteboard model. Do not edit this file -- it is rendered from the model, and `intent doctor` reports any hand-edit as skew._
