//! Issue Ic265191 (hv decision 279, option A of decision 2): **`wb ask
//! --relay "<hv's words>"` KEEPS hv'S WORDS APART FROM THE RELAYER'S TEXT.**
//!
//! The store keeps hv's words in a field of their own, and the body keeps the
//! relayer's text. The inbox view prints the relay first, as a quote marked
//! `hv, relayed by <sender>, written <time>`, then the text. The JSON gives
//! `relay: {words}`, and the watch prints the step word `relay:` with hv's
//! words first. The Desk relays to a project's mediator, a seat relays to its
//! mediator, and the mediator relays to the Desk. Every other route is
//! refused, and so is a relay from a declared name. An edit changes the
//! relayer's text and never hv's words.
//!
//! **RED ON THE BASE**: `wb ask` took no `--relay`.

use crate::common::no_seat::{DESK, Estate, OTHER, first_anchor, text};

/// The live message to `node` whose body is `body`, from `wb show --json`.
fn shown_message(e: &Estate, node: &str, body: &str) -> serde_json::Value {
  let out = e.run(&e.project, None, &["wb", "show", node, "--json"]);
  assert_eq!(out.status.code(), Some(0), "{}", text(&out));
  let board: serde_json::Value = serde_json::from_slice(&out.stdout).expect("plain JSON");
  board["messages"]
    .as_array()
    .expect("the board's messages")
    .iter()
    .find(|message| message["body"] == body)
    .unwrap_or_else(|| panic!("no live message to {node} says {body:?}: {board}"))
    .clone()
}

#[test]
fn the_desks_relay_keeps_hvs_words_apart_in_each_view() {
  let e = Estate::new("relaydesk");
  let m = e.mediator.as_str();
  let root = e.root();
  let out = e.run(
    &e.outside,
    Some(DESK),
    &[
      "wb",
      "ask",
      m,
      "act on this",
      "--relay",
      "ship it",
      "--as",
      "desk",
      "--project",
      &root,
    ],
  );
  assert_eq!(out.status.code(), Some(0), "{}", text(&out));

  let inbox = e.inbox(m, "desk");
  assert!(inbox.contains("hv, relayed by desk, written "), "{inbox}");
  let words = inbox.find("ship it").expect("hv's words in the inbox view");
  let own = inbox
    .find("act on this")
    .expect("the Desk's text in the view");
  assert!(words < own, "hv's words do not come first: {inbox}");

  let message = shown_message(&e, m, "act on this");
  assert_eq!(message["relay"]["words"], "ship it", "{message}");

  let watch = e.watch(&e.project, None, &["wb", "watch", m]);
  let line = watch.next("the relay");
  assert!(
    line.starts_with("relay: ")
      && line.contains(&format!(" desk -> {m}"))
      && line.ends_with(": \"ship it\" / act on this"),
    "{line}"
  );
}

/// A seat relays to its mediator the words that hv said to it directly, and
/// the mediator relays to the Desk a word of hv's for the whole estate.
#[test]
fn a_seat_relays_to_its_mediator_and_the_mediator_to_the_desk() {
  let e = Estate::new("relayseat");
  let (m, w) = (e.mediator.as_str(), e.worker.as_str());
  let out = e.run(
    &e.project,
    None,
    &[
      "wb",
      "ask",
      m,
      "hv said this to me",
      "--relay",
      "hold the cut",
      "--node",
      w,
    ],
  );
  assert_eq!(out.status.code(), Some(0), "{}", text(&out));
  let inbox = e.inbox(m, w);
  assert!(
    inbox.contains(&format!("hv, relayed by {w}, written ")) && inbox.contains("hold the cut"),
    "{inbox}"
  );

  let first = e.send_as(DESK, "desk", m, "the Desk is here");
  assert_eq!(first.status.code(), Some(0), "{}", text(&first));
  let out = e.run(
    &e.project,
    None,
    &[
      "wb",
      "ask",
      "desk",
      "for the estate",
      "--relay",
      "every team folds",
      "--node",
      m,
    ],
  );
  assert_eq!(out.status.code(), Some(0), "{}", text(&out));
  let inbox = e.inbox("desk", m);
  assert!(
    inbox.contains(&format!("hv, relayed by {m}, written ")) && inbox.contains("every team folds"),
    "{inbox}"
  );
}

/// A relay off its two routes is refused, and names them. A relay from a
/// declared name is refused, because Intent does not prove the name. Nothing
/// is written.
#[test]
fn a_relay_off_its_routes_is_refused_and_writes_nothing() {
  let e = Estate::new("relayroutes");
  let (m, w) = (e.mediator.as_str(), e.worker.as_str());
  let root = e.root();
  let routes = format!("a relay goes to this project's mediator, `{m}`, or from `{m}` to `desk`");
  let before = e.written();

  let out = e.run(
    &e.project,
    None,
    &["wb", "ask", w, "do this", "--relay", "words", "--node", m],
  );
  assert_eq!(out.status.code(), Some(1), "{}", text(&out));
  let said = String::from_utf8_lossy(&out.stderr);
  assert!(said.contains(&routes), "{said}");

  let out = e.run(
    &e.outside,
    Some(DESK),
    &[
      "wb",
      "ask",
      w,
      "do this",
      "--relay",
      "words",
      "--as",
      "desk",
      "--project",
      &root,
    ],
  );
  assert_eq!(out.status.code(), Some(1), "{}", text(&out));
  let said = String::from_utf8_lossy(&out.stderr);
  assert!(said.contains(&routes), "{said}");

  let out = e.run(
    &e.outside,
    Some(OTHER),
    &[
      "wb",
      "ask",
      m,
      "do this",
      "--relay",
      "words",
      "--as",
      "sleeve-agent",
      "--project",
      &root,
    ],
  );
  assert_eq!(out.status.code(), Some(1), "{}", text(&out));
  let said = String::from_utf8_lossy(&out.stderr);
  assert!(said.contains("not hv's word"), "{said}");

  assert_eq!(e.written(), before, "a refused relay wrote");
}

/// `wb edit message` changes the relayer's text, and hv's words stay as they
/// were relayed.
#[test]
fn an_edit_to_a_relay_changes_the_text_and_never_hvs_words() {
  let e = Estate::new("relayedit");
  let (m, w) = (e.mediator.as_str(), e.worker.as_str());
  let out = e.run(
    &e.project,
    None,
    &[
      "wb",
      "ask",
      m,
      "my text",
      "--relay",
      "the words",
      "--node",
      w,
    ],
  );
  assert_eq!(out.status.code(), Some(0), "{}", text(&out));
  let anchor = first_anchor(&e.inbox(m, w));
  let edit = e.run(
    &e.project,
    None,
    &[
      "wb",
      "edit",
      "message",
      &anchor,
      "my text, corrected",
      "--node",
      w,
      "--to",
      m,
    ],
  );
  assert_eq!(edit.status.code(), Some(0), "{}", text(&edit));
  let message = shown_message(&e, m, "my text, corrected");
  assert_eq!(message["relay"]["words"], "the words", "{message}");
}
