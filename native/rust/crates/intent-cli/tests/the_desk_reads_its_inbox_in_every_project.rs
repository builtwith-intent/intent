//! Issue I0cc4fbb (hv decision 279): **`intent estate inbox show|watch <name>`
//! READS A SENDER'S INBOX IN EVERY REGISTERED PROJECT AT ONCE.**
//!
//! `show` reads each project in the registry once and prints one list in stamp
//! order across the projects: each live message to the name, and each message
//! of the name's that its recipient has not handled. Each line puts the
//! project, by its directory's name as `estate todo` names it, after the step
//! word. A project with no record for the name is counted, and a project that
//! cannot be read is named with its reason and its remedy. `watch` follows the
//! same names in every project. Neither writes, and neither takes `--project`.
//! A seat's moniker is refused, because it names a different seat in each
//! project.
//!
//! **RED ON THE BASE**: `estate inbox` was not a verb.

use std::path::{Path, PathBuf};

use crate::common::no_seat::{DESK, Estate, SESSION, text};

/// The host with three registered projects of one team, in this order. In
/// `proj` the Desk asked the mediator, the mediator answered, and the
/// mediator marked the Desk's message handled. In `bravo` the Desk asked and
/// the mediator answered, and the Desk's message is not handled. `charlie`
/// holds no record for `desk`.
struct Three {
  e: Estate,
  bravo: PathBuf,
}

fn three_projects(name: &str) -> Three {
  let e = Estate::new(name);
  let bravo = e.another_project("bravo");
  let charlie = e.another_project("charlie");
  e.register(&[&e.project, &bravo, &charlie]);
  let m = e.mediator.clone();
  let sent = e.send_as(DESK, "desk", &m, "alpha ask");
  assert_eq!(sent.status.code(), Some(0), "{}", text(&sent));
  e.ask(&m, "desk", "alpha answer");
  let cleared = e.run(&e.project, None, &["wb", "clear", "desk", "--node", &m]);
  assert_eq!(cleared.status.code(), Some(0), "{}", text(&cleared));
  let sent = e.send_as_in(&bravo, DESK, "desk", &m, "bravo ask");
  assert_eq!(sent.status.code(), Some(0), "{}", text(&sent));
  e.ask_in(&bravo, &m, "desk", "bravo answer");
  Three { e, bravo }
}

/// A project's name as the estate's views give it: its directory's name.
fn named(root: &Path) -> String {
  root
    .file_name()
    .expect("a project's directory has a name")
    .to_string_lossy()
    .into_owned()
}

/// Whether `line` is the line of step `step` in `project` for a message from
/// `sender` to `recipient` that says `body`. The anchor between them is the
/// message's minute stamp, which the arm does not know in advance.
fn says(line: &str, step: &str, project: &str, sender: &str, recipient: &str, body: &str) -> bool {
  line.starts_with(&format!("{step}: {project} "))
    && line.ends_with(&format!(" {sender} -> {recipient}: {body}"))
}

#[test]
fn show_lists_each_projects_messages_in_stamp_order_and_counts_the_rest() {
  let t = three_projects("inboxshow");
  let (e, m) = (&t.e, t.e.mediator.as_str());
  let before = e.written();
  let out = e.run(&e.outside, Some(DESK), &["estate", "inbox", "show", "desk"]);
  assert_eq!(out.status.code(), Some(0), "{}", text(&out));
  let shown = String::from_utf8_lossy(&out.stdout).into_owned();
  let (alpha, bravo) = (named(&e.project), named(&t.bravo));
  let steps: Vec<&str> = shown
    .lines()
    .filter(|line| line.starts_with("message: ") || line.starts_with("sent: "))
    .collect();
  let expected = [
    ("message", alpha.as_str(), m, "desk", "alpha answer"),
    ("sent", bravo.as_str(), "desk", m, "bravo ask"),
    ("message", bravo.as_str(), m, "desk", "bravo answer"),
  ];
  assert_eq!(steps.len(), expected.len(), "{shown}");
  for (line, (step, project, sender, recipient, body)) in steps.iter().zip(expected) {
    assert!(
      says(line, step, project, sender, recipient, body),
      "expected {step} in {project}, {sender} -> {recipient}: {body}; got {line}\n{shown}"
    );
  }
  assert!(
    shown.lines().any(|line| line == "no record: 1 project(s)"),
    "{shown}"
  );
  assert_eq!(e.written(), before, "the estate read wrote in a project");
}

/// `show` is a bounded read, so it has an MCP tool, and the tool answers what
/// `--json` prints. The server runs in a registered project, because it opens
/// a project for each call.
#[test]
fn the_inbox_tool_answers_what_the_json_gives() {
  let t = three_projects("inboxtool");
  let e = &t.e;
  let out = e.run(
    &e.outside,
    Some(DESK),
    &["estate", "inbox", "show", "desk", "--json"],
  );
  assert_eq!(out.status.code(), Some(0), "{}", text(&out));
  let printed: serde_json::Value =
    serde_json::from_slice(&out.stdout).expect("`--json` prints JSON");
  let claude = e.claude.display().to_string();
  let (session, frames) = crate::common::mcp_session_with_env(
    &e.project,
    Some(&e.home),
    &[("CLAUDE_CONFIG_DIR", Some(&claude)), (SESSION, Some(DESK))],
    &[
      crate::common::level_three::INITIALIZE,
      r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"intent_estate_inbox_show","arguments":{"name":"desk"}}}"#,
    ],
  );
  assert!(
    session.status.success(),
    "the MCP session failed: {}",
    String::from_utf8_lossy(&session.stderr)
  );
  let (refused, answer) = crate::common::level_three::tool_text(&frames, 2);
  assert!(!refused, "the tool refused: {answer}");
  let answered: serde_json::Value = serde_json::from_str(&answer).expect("the tool answers JSON");
  assert_eq!(answered, printed);
}

/// A project whose folder is gone cannot be read. `show` names it with its
/// reason and its remedy on one line, and reads the other projects.
#[test]
fn a_project_that_cannot_be_read_is_named_with_its_remedy() {
  let t = three_projects("inboxgone");
  let e = &t.e;
  std::fs::remove_dir_all(&t.bravo).expect("remove bravo's folder");
  let out = e.run(&e.outside, Some(DESK), &["estate", "inbox", "show", "desk"]);
  assert_eq!(out.status.code(), Some(0), "{}", text(&out));
  let shown = String::from_utf8_lossy(&out.stdout).into_owned();
  let gone = format!("unreadable: {} ", named(&t.bravo));
  assert!(
    shown
      .lines()
      .any(|line| line.starts_with(&gone) && line.contains("remedy: ")),
    "{shown}"
  );
  assert!(
    shown.lines().any(|line| says(
      line,
      "message",
      &named(&e.project),
      &e.mediator,
      "desk",
      "alpha answer"
    )),
    "{shown}"
  );
}

/// `watch` follows every registered project: a message sent in the second
/// project after the watch opens prints one line, with its project.
#[test]
fn the_watch_prints_a_message_that_reaches_the_name_in_another_project() {
  let t = three_projects("inboxwatch");
  let (e, m) = (&t.e, t.e.mediator.as_str());
  let bravo = named(&t.bravo);
  let watch = e.watch(
    &e.outside,
    Some(DESK),
    &["estate", "inbox", "watch", "desk"],
  );
  // The opening ends with the latest live message, bravo's answer.
  while !says(
    &watch.next("the opening's live messages"),
    "message",
    &bravo,
    m,
    "desk",
    "bravo answer",
  ) {}
  e.ask_in(&t.bravo, m, "desk", "bravo, later");
  let line = watch.next("a message sent in bravo after the watch opened");
  assert!(
    says(&line, "message", &bravo, m, "desk", "bravo, later"),
    "{line}"
  );
}

/// A seat's moniker names a different seat in each project, so the estate
/// read refuses it, and its remedy names the read of one project. The
/// `estate` refusal of `--project` covers the read, as it covers every
/// estate verb.
#[test]
fn a_seats_moniker_and_a_named_project_are_refused() {
  let e = Estate::new("inboxrefused");
  e.register(&[&e.project]);
  let out = e.run(
    &e.outside,
    Some(DESK),
    &["estate", "inbox", "show", &e.mediator],
  );
  assert_eq!(out.status.code(), Some(1), "{}", text(&out));
  assert!(out.stdout.is_empty(), "{}", text(&out));
  let said = String::from_utf8_lossy(&out.stderr);
  assert!(
    said.contains(&format!("intent wb show {} --project", e.mediator)),
    "{said}"
  );

  let out = e.run(
    &e.outside,
    Some(DESK),
    &["estate", "inbox", "show", "desk", "--project", &e.root()],
  );
  assert_eq!(out.status.code(), Some(1), "{}", text(&out));
  assert!(out.stdout.is_empty(), "{}", text(&out));
  let said = String::from_utf8_lossy(&out.stderr);
  assert!(
    said.contains("`intent estate inbox show` does not take --project"),
    "{said}"
  );
}
