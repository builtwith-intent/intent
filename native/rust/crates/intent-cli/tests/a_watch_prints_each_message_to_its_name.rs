//! Issue Ib1573e7 (hv decision 279): **`intent wb watch <name>` PRINTS ONE LINE
//! FOR EACH MESSAGE THAT REACHES THE NAME, SO A MONITOR WAKES ITS CLAUDE.**
//!
//! The watch opens with one line for each live message to the name, oldest
//! first. Then it prints one line for each new message and one for each edit
//! to a live message. A handled mark prints nothing. Each line puts its step
//! word first, as `estate slots watch` does, and a line break in a body prints
//! as ` / `. The watch reads the store only, so it writes nothing. It ends with
//! exit 0 when its reader goes.
//!
//! **RED ON THE BASE**: `wb watch` was not a verb.

use crate::common::no_seat::{Estate, first_anchor, text};

/// Whether `line` is the watch's line of step `step` for a message from
/// `sender` to `name` that says `body`. The anchor between them is the
/// message's minute stamp, which the arm does not know in advance.
fn says(line: &str, step: &str, sender: &str, name: &str, body: &str) -> bool {
  line.starts_with(&format!("{step}: ")) && line.ends_with(&format!(" {sender} -> {name}: {body}"))
}

#[test]
fn a_watch_opens_with_each_live_message_and_prints_each_new_one() {
  let e = Estate::new("watchone");
  let (m, w) = (e.mediator.as_str(), e.worker.as_str());
  e.ask(m, w, "first");
  let first = format!("{}#1", first_anchor(&e.inbox(w, m)));
  e.ask(m, w, "second\nline two");
  let before = e.written();

  let mut watch = e.watch(&e.project, None, &["wb", "watch", w]);
  let line = watch.next("the oldest live message");
  assert!(says(&line, "message", m, w, "first"), "{line}");
  let line = watch.next("the second live message");
  assert!(says(&line, "message", m, w, "second / line two"), "{line}");
  assert_eq!(e.written(), before, "the watch wrote");

  e.ask(m, w, "third");
  let line = watch.next("a new message");
  assert!(says(&line, "message", m, w, "third"), "{line}");

  let edit = e.run(
    &e.project,
    None,
    &[
      "wb",
      "edit",
      "message",
      &first,
      "first, as edited",
      "--node",
      m,
      "--to",
      w,
    ],
  );
  assert_eq!(edit.status.code(), Some(0), "{}", text(&edit));
  let line = watch.next("an edit to a live message");
  assert!(says(&line, "edited", m, w, "first, as edited"), "{line}");

  // A handled mark is a receipt, and the watch prints none: the next line it
  // prints is the next message's.
  let clear = e.run(&e.project, None, &["wb", "clear", m, "--node", w]);
  assert_eq!(clear.status.code(), Some(0), "{}", text(&clear));
  e.ask(m, w, "fourth");
  let line = watch.next("the message after a clear");
  assert!(says(&line, "message", m, w, "fourth"), "{line}");

  // The reader goes, and the watch's next write meets no reader.
  watch.lose_the_reader();
  e.ask(m, w, "fifth");
  watch.wait_for_the_reader_to_go();
  e.ask(m, w, "sixth");
  let (status, err) = watch.ended();
  assert!(status.success(), "{status:?}: {err}");
  assert!(!err.contains("panicked"), "{err}");
}

/// A name that is not on the roster and has no record as a sender is refused,
/// as `wb show` refuses it, and the watch prints nothing to stdout.
#[test]
fn a_watch_of_a_name_with_no_record_is_refused() {
  let e = Estate::new("watchnone");
  let out = e.run(&e.project, None, &["wb", "watch", "nobody-here"]);
  assert_eq!(out.status.code(), Some(1), "{}", text(&out));
  assert!(out.stdout.is_empty(), "{}", text(&out));
  let said = String::from_utf8_lossy(&out.stderr);
  assert!(said.contains("roster"), "{said}");
}

/// A project with no store on disk has nothing to watch: the watch refuses,
/// names the step that makes the store, `intent wb show <name> --project
/// <root>`, which reads the committed canon, and makes none itself.
#[test]
fn a_watch_in_a_project_with_no_store_is_refused() {
  let e = Estate::new("watchnostore");
  let cache = e.project.join("intent/.cache");
  std::fs::remove_file(cache.join("intent.db")).expect("remove the store");
  for name in ["intent.db-wal", "intent.db-shm"] {
    match std::fs::remove_file(cache.join(name)) {
      Ok(()) => {}
      Err(gone) if gone.kind() == std::io::ErrorKind::NotFound => {}
      Err(other) => panic!("remove {name}: {other}"),
    }
  }
  let out = e.run(&e.project, None, &["wb", "watch", &e.worker]);
  assert_eq!(out.status.code(), Some(1), "{}", text(&out));
  assert!(out.stdout.is_empty(), "{}", text(&out));
  let said = String::from_utf8_lossy(&out.stderr);
  assert!(
    said.contains("remedy:") && said.contains("intent wb show"),
    "the refusal does not name the read that makes the store: {said}"
  );
  assert!(
    !cache.join("intent.db").exists(),
    "the refused watch made a store"
  );
}
