//! Issue I6aae4d7 (hv decision 279): **THE MCP TOOL `intent_wb_ask` SENDS A
//! BOARD MESSAGE WITH THE RULES OF `wb ask`.**
//!
//! A seat sends with `node`, and a sender with no seat with `as`, and with
//! `project` from a folder in no project. The tool proves `desk` by the
//! session in the server's own environment, as the CLI proves it, and every
//! refusal comes from the facade, in the CLI's words. The answer names the
//! files the send wrote: a seat's as its own, and the Desk's as the
//! mediator's.
//!
//! **RED ON THE BASE**: `wb ask` was not on MCP, so the tool was unknown.

use std::path::Path;

use crate::common::no_seat::{DESK, Estate, OTHER, SESSION, text};

/// One call of `intent_wb_ask` with `arguments`, from a server started in
/// `cwd`, in `session` or in none: whether it was refused, and its text.
fn send(
  e: &Estate,
  cwd: &Path,
  session: Option<&str>,
  arguments: serde_json::Value,
) -> (bool, String) {
  let claude = e.claude.display().to_string();
  let call = serde_json::json!({
    "jsonrpc": "2.0",
    "id": 2,
    "method": "tools/call",
    "params": { "name": "intent_wb_ask", "arguments": arguments },
  })
  .to_string();
  let (session_run, frames) = crate::common::mcp_session_with_env(
    cwd,
    Some(&e.home),
    &[("CLAUDE_CONFIG_DIR", Some(&claude)), (SESSION, session)],
    &[crate::common::level_three::INITIALIZE, &call],
  );
  assert!(
    session_run.status.success(),
    "the MCP session failed: {}",
    String::from_utf8_lossy(&session_run.stderr)
  );
  // A tool the server does not serve is a protocol error, with no result, and
  // that is the base's answer: say so, rather than read an empty text.
  let answered = frames
    .iter()
    .find(|frame| frame["id"] == 2)
    .expect("a response to the call");
  assert!(
    answered.get("result").is_some(),
    "the server does not serve intent_wb_ask: {answered}"
  );
  crate::common::level_three::tool_text(&frames, 2)
}

/// The event file among `paths`, read as JSON.
fn event(root: &Path, paths: &[String]) -> serde_json::Value {
  let path = paths
    .iter()
    .find(|path| path.starts_with("intent/.canon/events/"))
    .unwrap_or_else(|| panic!("no event file among {paths:?}"));
  serde_json::from_slice(&std::fs::read(root.join(path)).expect("read the event"))
    .expect("an event is JSON")
}

/// An event without its id, its time and its payload's body, which differ by
/// design between two sends.
fn without_body(mut event: serde_json::Value) -> serde_json::Value {
  for field in ["id", "ts"] {
    event
      .as_object_mut()
      .expect("an event object")
      .remove(field);
  }
  event["payload"]
    .as_object_mut()
    .expect("an event's payload")
    .remove("body");
  event
}

/// A seat's send through the tool lands in the recipient's inbox, names its
/// files as the seat's own, and records the event that the CLI's send records.
#[test]
fn a_seats_send_through_the_tool_lands_as_the_clis_does() {
  let e = Estate::new("toolseat");
  let (m, w) = (e.mediator.as_str(), e.worker.as_str());
  let cli = e.run(
    &e.project,
    None,
    &["wb", "ask", w, "from the cli", "--node", m],
  );
  assert_eq!(cli.status.code(), Some(0), "{}", text(&cli));
  let cli_wrote: Vec<String> = String::from_utf8_lossy(&cli.stdout)
    .lines()
    .filter_map(|line| line.strip_prefix("wrote: "))
    .map(str::to_string)
    .collect();

  let (refused, answer) = send(
    &e,
    &e.project,
    None,
    serde_json::json!({ "recipient": w, "body": "from the tool", "node": m }),
  );
  assert!(!refused, "the tool refused: {answer}");
  let answer: serde_json::Value = serde_json::from_str(&answer).expect("the tool answers JSON");
  let tool_wrote: Vec<String> =
    serde_json::from_value(answer["written"]["wrote"].clone()).expect("the files it wrote");
  let project = intentsvcs::project::Project::open(&e.project).expect("the project opens");
  let view = project.relative(&project.wb_inbox_view(w, m));
  assert!(tool_wrote.contains(&view), "{answer}");
  let inbox = e.inbox(w, m);
  assert!(inbox.contains("from the tool"), "{inbox}");
  assert_eq!(
    without_body(event(&e.project, &tool_wrote)),
    without_body(event(&e.project, &cli_wrote)),
    "the tool's event differs from the CLI's"
  );
}

/// The tool proves `desk` by its server's session. A session that does not
/// hold estate control is refused, and nothing is written. The Desk's send
/// lands, from a server in no project, and names its files as the
/// mediator's, because the mediator commits them.
#[test]
fn the_tool_proves_the_desk_by_its_session() {
  let e = Estate::new("tooldesk");
  let m = e.mediator.as_str();
  let root = e.root();
  let before = e.written();
  let (refused, said) = send(
    &e,
    &e.outside,
    Some(OTHER),
    serde_json::json!({ "recipient": m, "body": "not the desk", "as": "desk", "project": root }),
  );
  assert!(refused, "a session without control sent as desk: {said}");
  assert!(said.contains("estate control"), "{said}");
  assert_eq!(e.written(), before, "a refused send wrote");

  let (refused, answer) = send(
    &e,
    &e.outside,
    Some(DESK),
    serde_json::json!({ "recipient": m, "body": "from the desk", "as": "desk", "project": root }),
  );
  assert!(!refused, "the Desk's send was refused: {answer}");
  let answer: serde_json::Value = serde_json::from_str(&answer).expect("the tool answers JSON");
  assert_eq!(
    answer["written"]["wrote"],
    serde_json::json!([]),
    "{answer}"
  );
  let handed = answer["written"]["re_rendered"]
    .as_array()
    .expect("the files it names for others");
  assert!(
    !handed.is_empty() && handed.iter().all(|file| file["owner"] == m),
    "{answer}"
  );
  let inbox = e.inbox(m, "desk");
  assert!(inbox.contains("from the desk"), "{inbox}");
}

/// A declared name writes only to the mediator, through the tool as through
/// the CLI, and a refused send writes nothing.
#[test]
fn a_declared_name_to_a_seat_that_is_not_the_mediator_is_refused() {
  let e = Estate::new("tooldeclared");
  let before = e.written();
  let (refused, said) = send(
    &e,
    &e.outside,
    Some(OTHER),
    serde_json::json!({
      "recipient": e.worker,
      "body": "to the worker",
      "as": "sleeve-agent",
      "project": e.root(),
    }),
  );
  assert!(refused, "a declared name reached the worker: {said}");
  assert!(said.contains("is a declared name"), "{said}");
  assert_eq!(e.written(), before, "a refused send wrote");
}

/// A seat sends from its own project, so `project` with `node` is refused in
/// the CLI's words.
#[test]
fn project_with_node_is_refused_in_the_clis_words() {
  let e = Estate::new("toolproject");
  let before = e.written();
  let (refused, said) = send(
    &e,
    &e.project,
    None,
    serde_json::json!({
      "recipient": e.worker,
      "body": "named project",
      "node": e.mediator,
      "project": e.root(),
    }),
  );
  assert!(refused, "a seat named a project: {said}");
  assert!(
    said.contains("does not take --project") && said.contains("--as"),
    "{said}"
  );
  assert_eq!(e.written(), before, "a refused send wrote");
}
