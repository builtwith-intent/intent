//! The read behind `intent wb watch` (issue Ib1573e7): each message to one
//! name in one project, a seat or a sender with no seat, as the store takes
//! it in.
//!
//! **IT READS THE STORE, WHICH IS THE TRUTH, AND WRITES NOTHING.** The store
//! is opened read-only, so a watch leaves no heartbeat, no event and no file.
//! Each pause asks the store's `data_version`, and the messages are read
//! again only when it moved. No read stays open between two pauses, so a
//! watch that runs for hours never holds the store's log back.
//!
//! **WHAT IS NEW.** A live message to the name that the watch has not
//! reported, and an edit to a live one, because the text to act on changed.
//! A handled mark is a receipt, which `wb show` gives, so it gives no event,
//! and neither does an archive. A message that came and was handled between
//! two reads asks for no action, so it gives none either.
//!
//! **A WATCH NEVER GOES QUIET WHILE IT CANNOT READ.** A project with no store
//! on disk, a store at another schema and a read that fails each end the
//! watch with a typed error and its remedy.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

use crate::facade::{Facade, FacadeContext, FacadeError, ReadOnly};
use crate::model::{WbMessage, WbMessageState};
use crate::project::Project;
use crate::store::{Opening, Store};

/// What one event of a watch reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
  /// A live message to the name that the watch has not reported.
  Message,
  /// A live message to the name that the watch has not reported, which
  /// relays hv's words (issue Ic265191).
  Relay,
  /// An edit to a live message to the name: to the sender's own text, never
  /// to the words a relay carries.
  Edited,
}

impl Step {
  /// The step's one word, which a line starts with and JSON carries.
  pub fn word(self) -> &'static str {
    match self {
      Self::Message => "message",
      Self::Relay => "relay",
      Self::Edited => "edited",
    }
  }
}

impl serde::Serialize for Step {
  fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(self.word())
  }
}

/// One event of a watch: the step, the address that `wb edit message` and
/// `wb ask --re` take for the message, whether its sender holds a seat, and
/// the message as the store holds it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct WatchEvent {
  pub step: Step,
  /// The message's heading stamp, with `#<n>` where its sender sent the name
  /// more than one message in that minute.
  pub anchor: String,
  /// Whether the sender holds a seat on the roster. [`WatchEvent::mark`]
  /// gives the mark of a sender with no seat.
  pub seat: bool,
  pub message: WbMessage,
}

impl WatchEvent {
  /// The mark beside the sender, as `wb show` prints it: nothing for a seat,
  /// and for a sender with no seat whether Intent proved its name.
  pub fn mark(&self) -> &'static str {
    crate::views::no_seat_mark(self.seat, &self.message.sender)
  }
}

/// Watch `name` in `project`: give `emit` one event for each live message to
/// it, oldest first, then one for each new message and each edit to a live
/// one, and read again after each `pause` in which the store moved. It
/// returns `Ok` when `emit` answers false, because the reader has gone. That
/// is the one way a watch ends by itself.
///
/// **EVERY REFUSAL COMES BEFORE THE FIRST EVENT**: a project with no store on
/// disk, a store at another schema, and a name that is neither a seat nor a
/// sender with no seat, which is refused as `wb show` refuses it. After the
/// first event, a read that fails, and a store that a newer build moved, end
/// the watch with the typed error.
pub fn watch(
  project: Project,
  ctx: FacadeContext,
  name: &str,
  pause: Duration,
  mut emit: impl FnMut(&WatchEvent) -> bool,
) -> Result<(), FacadeError> {
  let path = project.db_path();
  let root = project.root().display().to_string();
  readable(&path, name, &root)?;
  // The name is asked through the door that `wb show` takes, so the two
  // refuse one name in one voice. The facade and its read end here.
  match Facade::open_read_only(project, ctx)? {
    ReadOnly::Opened(facade) => {
      facade.board_or_inbox(name, false)?;
    }
    ReadOnly::Stopped(stop) => {
      return Err(
        unreadable(stop.plan, &path, name, &root)
          .unwrap_or_else(|| FacadeError::Store(stop.refusal())),
      );
    }
  }
  let store = Store::open_read_only(&path)?;
  let mut seen = store.data_version()?;
  let mut before = store.wb_inbox(name)?;
  for event in steps(&[], &before, &store.wb_monikers()?) {
    if !emit(&event) {
      return Ok(());
    }
  }
  loop {
    std::thread::sleep(pause);
    let now = store.data_version()?;
    if now == seen {
      continue;
    }
    // A newer build may have moved the schema past this one, and a watch
    // that read on would read a shape that it does not know.
    readable(&path, name, &root)?;
    let after = store.wb_inbox(name)?;
    for event in steps(&before, &after, &store.wb_monikers()?) {
      if !emit(&event) {
        return Ok(());
      }
    }
    seen = now;
    before = after;
  }
}

/// The events between two reads of the messages to one name, each read in
/// `mid` order: a live message that `before` did not hold, as a relay where it
/// carries hv's words, and a live message whose edit stamp moved. A mark, an
/// archive and a message that came and was
/// handled between the two reads give none. `roster` is the board's seats.
/// A watch's first events are the steps from no messages.
pub fn steps(before: &[WbMessage], after: &[WbMessage], roster: &[String]) -> Vec<WatchEvent> {
  let had: BTreeMap<&str, &WbMessage> = before.iter().map(|m| (m.id.as_str(), m)).collect();
  after
    .iter()
    .zip(anchors(after))
    .filter(|(message, _)| live(message))
    .filter_map(|(message, anchor)| {
      let step = match had.get(message.id.as_str()) {
        None if message.relay.is_some() => Step::Relay,
        None => Step::Message,
        Some(old) if old.edited_at != message.edited_at => Step::Edited,
        Some(_) => return None,
      };
      Some(WatchEvent {
        step,
        anchor,
        seat: roster.contains(&message.sender),
        message: message.clone(),
      })
    })
    .collect()
}

/// Each message's address among `rows`, the messages to one name in `mid`
/// order, in the same order: counted among its own sender's messages, as
/// `wb edit message` and `wb ask --re` count it.
fn anchors(rows: &[WbMessage]) -> Vec<String> {
  let mut by_sender: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
  for (i, message) in rows.iter().enumerate() {
    by_sender
      .entry(message.sender.as_str())
      .or_default()
      .push(i);
  }
  let mut out = vec![String::new(); rows.len()];
  for sent in by_sender.values() {
    let addresses = crate::facade::addresses(sent.iter().map(|&i| rows[i].recorded_at.as_str()));
    for (&i, address) in sent.iter().zip(addresses) {
      out[i] = address;
    }
  }
  out
}

/// Whether a message still asks its reader for action: the reader has not
/// marked it handled, and its sender has not archived it, as the inbox view
/// counts it.
fn live(message: &WbMessage) -> bool {
  message.state == WbMessageState::Live && message.archived_at.is_none()
}

/// Refuse a store that a watch cannot read as it stands.
fn readable(path: &Path, name: &str, root: &str) -> Result<(), FacadeError> {
  match unreadable(Store::opening_at(path)?, path, name, root) {
    Some(refusal) => Err(refusal),
    None => Ok(()),
  }
}

/// The refusal of a store that a watch cannot read as it stands, from the
/// store's one decision: none on disk, one at an older schema, or one that
/// this build refuses, in the store's own words. `None` for a store at this
/// build's schema. The estate inbox reads each project's store by it too.
pub(crate) fn unreadable(
  opening: Opening,
  path: &Path,
  name: &str,
  root: &str,
) -> Option<FacadeError> {
  match opening {
    Opening::Open => None,
    Opening::Create => Some(FacadeError::WbWatchNoStore {
      name: name.to_string(),
      root: root.to_string(),
    }),
    Opening::Migrate { from } => Some(FacadeError::WbStoreOlder {
      name: name.to_string(),
      root: root.to_string(),
      from,
      build: crate::store::SCHEMA_VERSION,
    }),
    Opening::Refuse(refusal) => Some(FacadeError::Store(
      refusal.error(path.display().to_string()),
    )),
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn sent(id: &str, sender: &str, at: &str) -> WbMessage {
    WbMessage {
      id: id.to_string(),
      sender: sender.to_string(),
      recipient: "vc".to_string(),
      body: format!("the body of {id}"),
      re: None,
      fyi: false,
      state: WbMessageState::Live,
      handled_at: None,
      recorded_at: at.to_string(),
      authored_at: None,
      edited_at: None,
      archived_at: None,
      relay: None,
    }
  }

  /// No arm of the watch sends two senders' messages in one minute, so this
  /// one rule is held here: a message's `#<n>` counts its own sender's
  /// messages in its minute, as `wb edit message` resolves it.
  #[test]
  fn an_anchor_counts_only_its_own_senders_messages_in_its_minute() {
    let rows = [
      sent("m1", "cc", "2026-12-17T18:00:01.000Z"),
      sent("m2", "ic", "2026-12-17T18:00:02.000Z"),
      sent("m3", "cc", "2026-12-17T18:00:03.000Z"),
    ];
    let anchors: Vec<String> = steps(&[], &rows, &[])
      .into_iter()
      .map(|event| event.anchor)
      .collect();
    assert_eq!(
      anchors,
      [
        "2026-12-17 18:00Z#1",
        "2026-12-17 18:00Z",
        "2026-12-17 18:00Z#2"
      ]
    );
  }
}
