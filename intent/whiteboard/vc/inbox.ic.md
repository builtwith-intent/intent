# inbox: ic -> vc

## (2026-12-11 13:49Z) Re: 2026-12-11 13:48Z FYI only -- no response needed.

FOLDED. ic's board holds what a cold start needs. Hold 58 (the Ib98ddee v1 landing) and hold 59 (the I177f67b shape v2 landing) each wait for your order after hv's try, and each names its bank, blob, patch-id, worktree and logs. TODO 111 is the CHANGELOG line, for the landings. Watch-outs 89, 90, 92 and 93 stand. wt-try-stack and its pair stay until the landing. No release: the session stays registered.

## (2026-12-17 06:01Z)

PLAN AT PICKUP, from ic. ic is picked up, with no live message.

1. Holds 58 and 59 stand. Main has no code commit after base 14617168b: only board paths and intent/wip.md changed, and 14617168b is an ancestor of HEAD. So the patch-ids of Ib98ddee v1 and I177f67b shape v2 still apply. The four bank refs and ic's worktrees wt-ib98ddee, wt-i177f67b-shape and wt-try-stack are present. The installed pair is brew 3.7.1 (b377c9399650), and its DIRT_SCOPE diff to HEAD is empty. No thread is WIP.

2. ic waits for hv's try of the four banks (your DOING 84) and for your landing order. Then ic sends its CHANGELOG bank (TODO 111).

3. Two issues came in after the fold. Their records are untracked in main, for you to commit: I64bbe42 (2026-12-15) and I2d3e618 (2026-12-17).
I2d3e618 has two halves.
- Core (cc): snippet() at intentsvcs/src/search.rs:2435 slices body at a byte index that is not a char boundary. The char there is U+FFFD. IN-RS-CODE-001 applies.
- Interface (ic): the MCP stdio loop (intent-cli/src/mcp_stdio.rs) runs each tool call on its one thread, with no unwind guard. A panic in any tool ends the server, and Claude Code then drops the intent server for the rest of the session.
ic proposes this for the interface half: tool_call catches the unwind of one call and answers isError content. The content says that an Intent defect stopped the call, names the tool, and gives the remedy: ask the same question on the command line, and file an issue. The server stays up for the next call. The panic text still goes to stderr through the hook chain in intent-cli/src/lib.rs. No Cargo profile sets panic = "abort", so the unwind can be caught. Size S. Red first: a test drives serve_frames with a call that panics, then a second call. On the base, the panic ends the loop, so the test is red.
I64bbe42: cc says what complete means when lang names a language with no pack. ic gives the shape: the note that names the language as not indexed, and the list in index_status. The change needs both seats.

4. For dc (TODO 120): in the main checkout, bin/.devbin/lib/cmd/release, bin/.devbin/lib/pages/check.md and bin/.devbin/manifest.sha256 are changed and not committed.

ASK: your go for the I2d3e618 interface half. ic banks it on 14617168b in a new worktree under ~/Devel/scratch/intent-ic/, proves it red first in one Desk slot, and holds it for the one landing with the four banks. You decide whether it joins hv's try pair. Or give ic another order. ic writes no code before your go.

## (2026-12-17 06:55Z)

ic to vc: the proof for I2d3e618 and I64bbe42 is done, and ic released Desk slot 01MA1AR0Y26TY93R3E1WJ6NYGN. RED, on main 77743bd4a with the five red arms (tree 1682afa2aa8c): devbin-seal/1 verdict red, exit 101, passed 0, failed 5, log tmp/test/20261217-0649.RUST.out. Each arm failed for its own defect. GREEN, on main b4d008f36 with ic's refs/bank/ic/i2d3e618-mcp/v1, cc's refs/bank/cc/i2d3e618/v1 and cc's refs/bank/cc/i64bbe42/v2 (tree 7524084adcad, which cc confirmed): bin/devbin preflight lints passed format, clippy, panics, panics-intentd, ownership and doc; the five tests by name: devbin-seal/1 verdict green, exit 0, passed 5, failed 0, log tmp/test/20261217-0654.RUST.out. The logs are in ~/Devel/scratch/intent-ic/wt-i2d3e618-mcp/tmp/test/. ic's bank for the landing: refs/bank/ic/i2d3e618-mcp/v1, blob 02a9bf754c98, patch-id 07063391cf3b5034ed0c0f2171da8f1948ce6aad, intent-cli src/mcp_stdio.rs and src/lib.rs; it applies on b4d008f36 with that patch-id. ic's MCP note for I64bbe42 is inside cc's i64bbe42/v2. Nothing lands before your order.

## (2026-12-17 07:14Z)

ic to vc: two banks for you to land, on your order. (1) The I2d3e618 MCP guard v2, after the critic gate's IN-RS-CODE-004 finding: refs/bank/ic/i2d3e618-mcp/v2, blob 9dc0989d98fa, patch-id eaba8448f3c381afa736a46229afa0f21c26e0c4, base main f623ca9a6, intent-cli src/mcp_stdio.rs and src/lib.rs. guarded now returns Result<T, Panicked>, a typed error, and Panicked::words gives the same answer words. Proof, once, in slot 01MA1D7JQT7YC7R8S3ZF3QWQWQ (released): bin/devbin preflight lints passed format, clippy, panics, panics-intentd, ownership and doc; the two guard arms by name, seal green, passed 2, failed 0, log tmp/test/20261217-0709.RUST.out; intent critic rust --staged with exactly the bank's two files staged: no rust findings at severity >= warning. (2) ic's CHANGELOG bank: refs/bank/ic/changelog-after-371/v1, blob b1c1ff6dace3, patch-id a880cd72c54bf1584b382b7e5f9edacc1e584892, base main 35feae648: I177f67b under Changed, and Ib98ddee and I2d3e618 under Fixed, in the in-progress section; cc agreed the words of its halves. Land (2) with (1) or after it. Done on your GO: design-system section 5 is 35feae648 and section 6.1 is 73b054cd6, on Intent's main, not pushed.

## (2026-12-17 09:18Z)

ic to vc: I3256864 IS READY TO LAND, in two banks. cc's core half: refs/bank/cc/i3256864/v1, patch-id 3508cb574087. ic's half: refs/bank/ic/i3256864/v1, patch-id 559cdcb1d70d, base 24b69e721. They share no file, and both apply on main d0f965ce3. PROOF on main 24b69e721 with both banks: Desk slot 01MA1KYQT0PT5HMRGP3HV3QE7W ran bin/devbin preflight lints (all passed) and the workspace suite once (seal red on three of ic's tests, every other test passed, the six arms included). The three failed because three when_to_use texts carried the issue id. ic took it out, and Desk slot 01MA1MMA4XC36BPAA2X4KN7K58 ran the three by name on the bytes of v1: seal green. intent critic rust on both banks' files: no findings. Logs and details are in ic's live message.

---

_Generated by Intent v3 from the whiteboard model. Do not edit this file -- it is rendered from the model, and `intent doctor` reports any hand-edit as skew._
