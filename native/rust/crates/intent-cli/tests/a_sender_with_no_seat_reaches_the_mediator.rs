//! Issue I3256864 at the process surface (hv decisions 267 to 270): a Claude
//! that holds no seat on a project's board writes to the project's mediator
//! with `--as <name>` and the project named. The mediator answers it, and the
//! sender reads its inbox with `wb show`.
//!
//! `desk` is the name of the session that holds estate control on this host.
//! Any other session gives a name of its own, which cannot be a seat's, and
//! that declared name writes to the mediator alone. The proved Desk also
//! writes to every seat, and every seat writes to it (issue Ib1e1816, hv
//! decision 279). A sender with no seat commits nothing: the mediator commits
//! its files.
//!
//! The host is `crate::common::no_seat`, which the arms of the issues that
//! build on this one drive as well.

use crate::common::no_seat::{DESK, Estate, OTHER, first_anchor, owned_by, text};

/// The Desk, in a folder in no project, sends to the mediator with the
/// project named. The mediator's inbox from `desk` holds the message, and the
/// mediator's answer to it reaches the Desk's inbox.
///
/// The Desk commits nothing in the project (hv decision 269): its send prints
/// no `wrote:` line, and the mediator's next write prints each file that the
/// send landed on a `wrote:` line, for the mediator to commit.
#[test]
fn the_desk_sends_from_a_folder_in_no_project_and_reads_the_mediators_answer() {
  let e = Estate::new("deskroute");
  let sent = e.send_as(DESK, "desk", &e.mediator, "fold now, please");
  assert_eq!(sent.status.code(), Some(0), "{}", text(&sent));
  let said = String::from_utf8_lossy(&sent.stdout).into_owned();
  assert!(
    !said.lines().any(|line| line.starts_with("wrote:")),
    "the Desk was told to commit: {said}"
  );
  let handed = owned_by(&said, &e.mediator);
  assert!(
    !handed.is_empty(),
    "the send named no file for the mediator: {said}"
  );
  let inbox = e.inbox(&e.mediator, "desk");
  assert!(inbox.contains("fold now, please"), "{inbox}");
  let answer = e.run(
    &e.project,
    None,
    &[
      "wb",
      "ask",
      "desk",
      "folded",
      "--node",
      &e.mediator,
      "--re",
      &first_anchor(&inbox),
    ],
  );
  assert_eq!(answer.status.code(), Some(0), "{}", text(&answer));
  let answered = String::from_utf8_lossy(&answer.stdout).into_owned();
  let wrote: Vec<&str> = answered
    .lines()
    .filter_map(|line| line.strip_prefix("wrote: "))
    .collect();
  for path in &handed {
    assert!(
      wrote.contains(path),
      "the mediator was not told to commit {path}: {answered}"
    );
  }
  let shown = e.show("desk");
  assert!(shown.contains("folded"), "{shown}");
}

/// A session that does not hold estate control cannot send as `desk`, and
/// nothing is written.
#[test]
fn only_the_session_that_holds_estate_control_sends_as_desk() {
  let e = Estate::new("deskproof");
  let before = e.written();
  let out = e.send_as(OTHER, "desk", &e.mediator, "hello");
  assert_eq!(out.status.code(), Some(1), "{}", text(&out));
  let said = String::from_utf8_lossy(&out.stderr);
  assert!(said.contains("estate control"), "{said}");
  assert_eq!(e.written(), before, "a refused send wrote");
}

/// A sender with a declared name reaches the mediator, and commits nothing
/// in the project (hv decision 270): its send prints no `wrote:` line, and
/// names its files for the mediator. A send to a seat that is not the
/// mediator is refused, names the mediator, and writes nothing. So is a
/// write to the sender from a seat that is not the mediator.
///
/// Each refusal says the rule of issue Ib1e1816: only `desk`, proved, writes
/// to any seat, and any seat can write to `desk`. **RED ON THE BASE** for
/// those words: each refusal named the mediator alone.
#[test]
fn a_declared_sender_reaches_the_mediator_and_no_other_seat() {
  let e = Estate::new("declared");
  let sent = e.send_as(OTHER, "sleeve-agent", &e.mediator, "a question");
  assert_eq!(sent.status.code(), Some(0), "{}", text(&sent));
  let said = String::from_utf8_lossy(&sent.stdout).into_owned();
  assert!(
    !said.lines().any(|line| line.starts_with("wrote:")),
    "the sender was told to commit: {said}"
  );
  assert!(
    !owned_by(&said, &e.mediator).is_empty(),
    "the send named no file for the mediator: {said}"
  );
  let inbox = e.inbox(&e.mediator, "sleeve-agent");
  assert!(inbox.contains("a question"), "{inbox}");
  let before = e.written();
  let out = e.send_as(OTHER, "sleeve-agent", &e.worker, "and to you");
  assert_eq!(out.status.code(), Some(1), "{}", text(&out));
  let said = String::from_utf8_lossy(&out.stderr);
  assert!(said.contains(&format!("`{}`", e.mediator)), "{said}");
  assert!(
    said.contains("is a declared name") && said.contains("Only `desk`, proved, writes to any seat"),
    "the refusal does not say the rule: {said}"
  );
  assert_eq!(e.written(), before, "a refused send wrote");
  let back = e.run(
    &e.project,
    None,
    &["wb", "ask", "sleeve-agent", "a reply", "--node", &e.worker],
  );
  assert_eq!(back.status.code(), Some(1), "{}", text(&back));
  let said = String::from_utf8_lossy(&back.stderr);
  assert!(said.contains(&format!("`{}`", e.mediator)), "{said}");
  assert!(
    said.contains("declared and not proved") && said.contains("Any seat can write to `desk`"),
    "the refusal does not say the rule: {said}"
  );
  assert_eq!(e.written(), before, "a refused write to the sender wrote");
}

/// Issue Ib1e1816 (hv decision 279): the proved Desk writes to a seat that is
/// not the mediator. The message lands in the seat's inbox from `desk`. The
/// Desk commits nothing: its send names its files for the mediator, who
/// commits each file that the Desk writes (hv decision 270).
///
/// **RED ON THE BASE**: a sender with no seat wrote to the mediator alone.
#[test]
fn the_desk_writes_to_a_seat_that_is_not_the_mediator() {
  let e = Estate::new("deskseat");
  let sent = e.send_as(DESK, "desk", &e.worker, "your slot is granted");
  assert_eq!(sent.status.code(), Some(0), "{}", text(&sent));
  let said = String::from_utf8_lossy(&sent.stdout).into_owned();
  assert!(
    !said.lines().any(|line| line.starts_with("wrote:")),
    "the Desk was told to commit: {said}"
  );
  let project = intentsvcs::project::Project::open(&e.project).expect("the project opens");
  let view = project.relative(&project.wb_inbox_view(&e.worker, "desk"));
  assert!(
    owned_by(&said, &e.mediator).contains(&view.as_str()),
    "the send did not name {view} for the mediator: {said}"
  );
  let inbox = e.inbox(&e.worker, "desk");
  assert!(inbox.contains("your slot is granted"), "{inbox}");
  // The Desk's receipt names the seat it wrote to, not the mediator.
  let shown = e.show("desk");
  assert!(
    shown.contains(&format!("sent, not handled by {} (1)", e.worker)),
    "{shown}"
  );
}

/// Issue Ib1e1816: a seat that is not the mediator writes to the Desk, and
/// commits its own message, as it commits every message that it sends. The
/// Desk reads the message with `wb show desk`, with its sender, and marks it
/// handled with `wb clear <seat> --as desk`.
///
/// **RED ON THE BASE**: only the mediator wrote to a sender with no seat.
#[test]
fn a_seat_writes_to_the_desk_and_the_desk_reads_and_marks_it() {
  let e = Estate::new("seatdesk");
  let first = e.send_as(DESK, "desk", &e.mediator, "the Desk is here");
  assert_eq!(first.status.code(), Some(0), "{}", text(&first));
  let sent = e.run(
    &e.project,
    None,
    &["wb", "ask", "desk", "hold 3 is met", "--node", &e.worker],
  );
  assert_eq!(sent.status.code(), Some(0), "{}", text(&sent));
  let said = String::from_utf8_lossy(&sent.stdout).into_owned();
  let project = intentsvcs::project::Project::open(&e.project).expect("the project opens");
  let view = project.relative(&project.wb_inbox_view("desk", &e.worker));
  let wrote = format!("wrote: {view}");
  assert!(
    said.lines().any(|line| line == wrote.as_str()),
    "the seat was not told to commit {view}: {said}"
  );
  let shown = e.show("desk");
  assert!(
    shown.contains(&format!("{} -> desk", e.worker)) && shown.contains("hold 3 is met"),
    "{shown}"
  );
  let cleared = e.run(
    &e.outside,
    Some(DESK),
    &[
      "wb",
      "clear",
      &e.worker,
      "--as",
      "desk",
      "--project",
      &e.root(),
    ],
  );
  assert_eq!(cleared.status.code(), Some(0), "{}", text(&cleared));
  let shown = e.show("desk");
  assert!(!shown.contains("hold 3 is met"), "{shown}");
}

/// A sender with no seat cannot take the name of a seat on the roster.
#[test]
fn a_declared_sender_cannot_take_a_seats_name() {
  let e = Estate::new("seatname");
  let before = e.written();
  let out = e.send_as(OTHER, &e.worker, &e.mediator, "hello");
  assert_eq!(out.status.code(), Some(1), "{}", text(&out));
  let said = String::from_utf8_lossy(&out.stderr);
  assert!(said.contains("roster"), "{said}");
  assert_eq!(e.written(), before, "a refused send wrote");
}

/// A seat still writes only from its own project: `--node` with `--project`
/// refuses as before, and the remedy names the route for a sender with no
/// seat.
#[test]
fn a_seat_that_names_another_project_is_refused_and_told_the_route() {
  let e = Estate::new("seatroute");
  let before = e.written();
  let out = e.run(
    &e.outside,
    Some(OTHER),
    &[
      "wb",
      "ask",
      &e.mediator,
      "hello",
      "--node",
      &e.worker,
      "--project",
      &e.root(),
    ],
  );
  assert_eq!(out.status.code(), Some(1), "{}", text(&out));
  let said = String::from_utf8_lossy(&out.stderr);
  assert!(said.contains("does not take --project"), "{said}");
  assert!(said.contains("--as"), "{said}");
  assert_eq!(e.written(), before, "a refused send wrote");
}

/// The sender's inbox lists each message that it sent and the mediator has
/// not handled. After the mediator's `clear`, the message is not listed.
#[test]
fn the_senders_inbox_lists_what_the_mediator_has_not_handled() {
  let e = Estate::new("receipt");
  let sent = e.send_as(DESK, "desk", &e.mediator, "is the cut today?");
  assert_eq!(sent.status.code(), Some(0), "{}", text(&sent));
  let waiting = format!("sent, not handled by {}", e.mediator);
  let shown = e.show("desk");
  assert!(
    shown.contains(&format!("{waiting} (1)")) && shown.contains("is the cut today?"),
    "{shown}"
  );
  let cleared = e.run(
    &e.project,
    None,
    &["wb", "clear", "desk", "--node", &e.mediator],
  );
  assert_eq!(cleared.status.code(), Some(0), "{}", text(&cleared));
  let shown = e.show("desk");
  assert!(
    shown.contains(&format!("{waiting} (0)")) && !shown.contains("is the cut today?"),
    "{shown}"
  );
}

/// A send as a sender with no seat writes its record with the mediator's inbox
/// from it, so doctor's commit gate holds the two as a pair: a commit that
/// stages the record, while the view is edited and not staged, is refused, and
/// the finding names the view.
#[test]
fn a_commit_of_a_senders_record_without_its_inbox_view_is_refused() {
  let e = Estate::new("halfpair");
  crate::common::git_init(&e.project);
  let first = e.send_as(OTHER, "sleeve-agent", &e.mediator, "a question");
  assert_eq!(first.status.code(), Some(0), "{}", text(&first));
  crate::common::git_commit_all(&e.project);
  let again = e.send_as(OTHER, "sleeve-agent", &e.mediator, "a second question");
  assert_eq!(again.status.code(), Some(0), "{}", text(&again));
  let project = intentsvcs::project::Project::open(&e.project).expect("the project opens");
  let record = project.relative(&project.no_seat_json(&e.mediator, "sleeve-agent"));
  let view = project.relative(&project.wb_inbox_view(&e.mediator, "sleeve-agent"));
  let args = ["add", "--", record.as_str()];
  let added = std::process::Command::new("git")
    .args(args)
    .current_dir(&e.project)
    .stdin(testkit::lifeline_for(&args))
    .status()
    .expect("run git add");
  assert!(added.success(), "git add {record}");

  let found = e.half_staged_in_a_commit();
  let [(file, detail)] = found.as_slice() else {
    panic!("the record is staged and its view is edited, and doctor found: {found:?}");
  };
  assert_eq!(file, &view);
  assert!(
    detail.contains(&record),
    "the finding does not name the staged half: {detail}"
  );
}

/// The words of a sender with no seat, and of the mediator's answer to it,
/// reach `intent search`. Each is in a generated view, which the file corpus
/// leaves out, so the index holds them only from the board's rows.
#[test]
fn a_senders_words_and_the_mediators_answer_reach_the_search() {
  let e = Estate::new("searched");
  let sent = e.send_as(OTHER, "sleeve-agent", &e.mediator, "quartzite lanterns");
  assert_eq!(sent.status.code(), Some(0), "{}", text(&sent));
  let answer = e.run(
    &e.project,
    None,
    &[
      "wb",
      "ask",
      "sleeve-agent",
      "obsidian ferries",
      "--node",
      &e.mediator,
    ],
  );
  assert_eq!(answer.status.code(), Some(0), "{}", text(&answer));
  let project = intentsvcs::project::Project::open(&e.project).expect("the project opens");
  for (words, recipient, sender) in [
    ("quartzite lanterns", e.mediator.as_str(), "sleeve-agent"),
    ("obsidian ferries", "sleeve-agent", e.mediator.as_str()),
  ] {
    let found = e.run(&e.project, None, &["search", words]);
    let view = project.relative(&project.wb_inbox_view(recipient, sender));
    assert!(
      String::from_utf8_lossy(&found.stdout).contains(&view),
      "a search for {words:?} does not name {view}: {}",
      text(&found)
    );
  }
}
