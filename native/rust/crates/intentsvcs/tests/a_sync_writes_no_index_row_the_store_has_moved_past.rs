//! Issue If176ffb: intentd's pass read the file index, scanned the tree, and
//! then replaced the whole index from that scan. A board write that landed
//! between the read and the replace had recorded its board.json, and the
//! replace wrote the scan's older sha back over that row. The board then read
//! as moved on disk while the file and the store agreed, and the next board
//! write whose render failed left every seat refused.
//!
//! **THE SEAM IS TWO CONNECTIONS TO ONE STORE.** The replace runs inside the
//! pass's render, before the commit's hold (issue `0441`), so the hold cannot
//! see it. The second connection records its row after the first has read the
//! index, which is the window the live estate hit, reached without a clock.

use crate::common::Fixture;
use intentsvcs::store::Store;
use intentsvcs::sync::{FileEntry, FileState};

const BOARD: &str = "intent/whiteboard/ac/board.json";

fn row(path: &str, sha256: &str) -> FileEntry {
  FileEntry {
    path: path.to_string(),
    size: 1,
    mtime: "2026-12-11T00:00:00Z".to_string(),
    sha256: sha256.to_string(),
    state: FileState::Clean,
    findings: Vec::new(),
  }
}

fn sha_of(store: &Store, path: &str) -> Option<String> {
  store
    .file_index()
    .expect("the file index reads")
    .into_iter()
    .find(|e| e.path == path)
    .map(|e| e.sha256)
}

#[test]
fn a_row_another_connection_recorded_after_the_read_survives_the_replace() {
  let fx = Fixture::new();
  let db = fx.project().db_path();
  let mut pass = Store::open(&db).expect("the pass's connection opens");
  let mut writer = Store::open(&db).expect("the writer's connection opens");
  pass
    .record_file_entries(&[row(BOARD, "older")])
    .expect("the board's row before the pass");

  let previous = pass
    .file_index()
    .expect("the pass reads the index before its scan");
  writer
    .record_file_entries(&[row(BOARD, "newer")])
    .expect("the board write records what it landed");
  pass
    .replace_file_index(&[row(BOARD, "older")], &previous)
    .expect("the pass replaces the index from its scan");

  assert_eq!(
    sha_of(&pass, BOARD).as_deref(),
    Some("newer"),
    "the replace wrote the scan's older sha back over the row a board write recorded after the read"
  );
}

#[test]
fn a_row_nobody_moved_takes_the_scan_and_a_row_the_scan_did_not_meet_leaves() {
  let fx = Fixture::new();
  let mut pass = Store::open(&fx.project().db_path()).expect("the pass's connection opens");
  pass
    .record_file_entries(&[row("a.md", "before"), row("gone.md", "before")])
    .expect("the index before the scan");

  let previous = pass
    .file_index()
    .expect("the pass reads the index before its scan");
  pass
    .replace_file_index(&[row("a.md", "after")], &previous)
    .expect("the pass replaces the index from its scan");

  assert_eq!(
    sha_of(&pass, "a.md").as_deref(),
    Some("after"),
    "a row nobody moved takes the scan's entry"
  );
  assert_eq!(
    sha_of(&pass, "gone.md"),
    None,
    "a row the scan did not meet, and nobody moved, leaves the index"
  );
}
