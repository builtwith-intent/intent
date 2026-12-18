//! Issue I5f31339: **an older store's remedy sends the backup to the older
//! Intent.**
//!
//! The read-only door's refusal of an older store, and the watch's refusal of
//! another project's older store, said "take `intent backup` first if an older
//! Intent must go on reading it". This build's `intent backup` opens the store,
//! and the open migrates it, before it takes the snapshot. So the snapshot was
//! at this build's schema, and the older Intent could not read it. A snapshot
//! is a rollback at its own schema only, so the older Intent must take it.

use intentsvcs::facade::FacadeError;
use intentsvcs::remedy::Remedy;
use intentsvcs::store::{DDL, Opening, SCHEMA_VERSION, Store, StoreError};
use rusqlite::Connection;

#[test]
fn an_older_stores_remedy_sends_the_backup_to_the_older_intent() {
  let dir = tempfile::tempdir().expect("tempdir");
  let older = dir.path().join("older.db");
  {
    let conn = Connection::open(&older).expect("create");
    conn.execute_batch(DDL).expect("apply");
    conn
      .pragma_update(None, "user_version", SCHEMA_VERSION - 1)
      .expect("stamp the store one schema back");
  }
  let read_only = Store::open_read_only(&older)
    .err()
    .expect("the read-only door refuses a store that opening would migrate");
  assert!(
    matches!(
      read_only,
      StoreError::WouldWrite {
        opening: Opening::Migrate { .. },
        ..
      }
    ),
    "the refusal is the read-only door's, for a migration: {read_only}"
  );
  let watch = FacadeError::WbStoreOlder {
    name: "cc".to_string(),
    root: dir.path().display().to_string(),
    from: SCHEMA_VERSION - 1,
    build: SCHEMA_VERSION,
  };

  for remedy in [read_only.remedy(), watch.remedy()] {
    for step in [
      "first run `intent backup` in the project with that older Intent",
      "This build's `intent backup` migrates the store before it takes the snapshot",
    ] {
      assert!(remedy.contains(step), "the remedy says {step}: {remedy}");
    }
  }
}
