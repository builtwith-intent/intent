//! The estate's inbox (issue I0cc4fbb): what one sender with no seat, eg the
//! Desk, has to read in each Intent project in this host's registry, and a
//! watch of it.
//!
//! **ONE WALK OF THE REGISTRY, AS ESTATE TODO WALKS IT.** Each registered
//! root is opened by `todo::open_root`, in the registry's order. `show`
//! reads each project through [`Facade::open_read_only`], which writes
//! nothing on disk, reads a project with no store from its canon in memory,
//! and stops before a store that would have to migrate. A project that cannot
//! be read is an entry with why and the remedy, never an error.
//!
//! **ONE RULE FOR WHAT ASKS FOR ACTION, AND ONE ADDRESS**, the watch's own:
//! each project is read by [`wbwatch::steps`], so an item carries the address
//! that `wb edit message` resolves in its project.
//!
//! **THE WATCH FOLLOWS EACH STORE ON DISK.** A copy in memory never moves, so
//! a project with no store on disk is said to be unfollowed, once, with the
//! remedy that makes its store.
//!
//! **A SEAT'S MONIKER IS REFUSED**, because a seat's messages are on its
//! board in its own project, which `wb show` reads. Nothing here writes.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Serialize;
use serde::ser::SerializeMap;

use super::EstateError;
use super::todo::{self, Unread};
use crate::facade::{Facade, FacadeError, ReadOnly};
use crate::model::WbMessage;
use crate::store::{Opening, Store, StoreError};
use crate::wbwatch::{self, WatchEvent};

/// The schema of the inbox, as `intent estate inbox show --json` prints it.
pub const SCHEMA: &str = "intent/estate-inbox@1";

/// The principal a read opens a project with. The inbox acts for no person
/// and records no event, so it names the mechanism, as estate todo does.
const PRINCIPAL: &str = "intent estate inbox";

/// The estate's inbox for one name. It carries no time of the read, so two
/// reads of an estate that did not change give the same answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InboxShow {
  pub schema: &'static str,
  pub name: String,
  /// Each live message to the name, and each message from it that its
  /// recipient has not handled, across the projects in stamp order.
  pub items: Vec<InboxItem>,
  /// Each project that holds no record of the name, by its directory name.
  pub no_record: Vec<String>,
  /// Each project that could not be read, with why and the remedy.
  pub unreadable: Vec<UnreadProject>,
}

/// Which way an item of the inbox goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
  /// A live message to the name.
  Message,
  /// A message from the name that its recipient has not handled.
  Sent,
}

impl Way {
  /// The item's one word, which a line starts with and JSON carries.
  pub fn word(self) -> &'static str {
    match self {
      Self::Message => "message",
      Self::Sent => "sent",
    }
  }
}

impl Serialize for Way {
  fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(self.word())
  }
}

/// One item of the inbox: which way it goes, its project, the address that
/// `wb edit message` resolves in that project, whether its sender holds a
/// seat, and the message as the project's store holds it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InboxItem {
  pub step: Way,
  /// The project's directory name, as estate todo names a project.
  pub project: String,
  pub root: String,
  pub anchor: String,
  pub seat: bool,
  pub message: WbMessage,
}

impl InboxItem {
  /// The mark beside the sender, as `wb show` prints it.
  pub fn mark(&self) -> &'static str {
    crate::views::no_seat_mark(self.seat, &self.message.sender)
  }
}

/// A project that could not be read, with why and the remedy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UnreadProject {
  /// The project's directory name, as estate todo names a project.
  pub project: String,
  pub root: String,
  pub why: String,
  pub remedy: String,
}

impl UnreadProject {
  fn new(project: String, root: &str, unread: Unread) -> Self {
    Self {
      project,
      root: root.to_string(),
      why: unread.why,
      remedy: unread.remedy,
    }
  }
}

/// The estate's inbox for `name`, read now from each project in the registry
/// at `registry`, in its order. It writes nothing.
///
/// # Errors
///
/// [`EstateError::Registry`] when the registry cannot be read, and
/// [`EstateError::InboxSeat`] when the name holds a seat in a registered
/// project. A project that cannot be read is an entry, never an error.
pub fn show(registry: &Path, name: &str) -> Result<InboxShow, EstateError> {
  let mut items = Vec::new();
  let mut no_record = Vec::new();
  let mut unreadable = Vec::new();
  for root in crate::projects::load(registry)?.roots() {
    let shown = root.display().to_string();
    let (project, facade) = match opened(&root, registry, name) {
      Ok(opened) => opened,
      Err((project, unread)) => {
        unreadable.push(UnreadProject::new(project, &shown, unread));
        continue;
      }
    };
    match holds(facade.store(), name) {
      Ok(Holds::Seat) => {
        return Err(EstateError::InboxSeat {
          name: name.to_string(),
          project,
          root: shown,
        });
      }
      Ok(Holds::NoRecord) => no_record.push(project),
      Ok(Holds::Items(found)) => {
        items.extend(found.into_iter().map(|(step, event)| InboxItem {
          step,
          project: project.clone(),
          root: shown.clone(),
          anchor: event.anchor,
          seat: event.seat,
          message: event.message,
        }));
      }
      Err(e) => unreadable.push(UnreadProject::new(project, &shown, Unread::of(&e))),
    }
  }
  // A stable sort, so the messages of one stamp keep the registry's order.
  items.sort_by(|a, b| a.message.recorded_at.cmp(&b.message.recorded_at));
  Ok(InboxShow {
    schema: SCHEMA,
    name: name.to_string(),
    items,
    no_record,
    unreadable,
  })
}

/// A registered project opened for a read of the messages to `name`, with
/// its directory name, or that name and why it was not opened.
fn opened(
  root: &Path,
  registry: &Path,
  name: &str,
) -> Result<(String, Box<Facade>), (String, Unread)> {
  let (project, found) = todo::open_root(root, registry)?;
  let path = found.db_path();
  let ctx = todo::context(&found, PRINCIPAL);
  match Facade::open_read_only(found, ctx) {
    Ok(ReadOnly::Opened(facade)) => Ok((project, facade)),
    Ok(ReadOnly::Stopped(stop)) => {
      let refusal = wbwatch::unreadable(stop.plan, &path, name, &root.display().to_string())
        .unwrap_or_else(|| FacadeError::Store(stop.refusal()));
      Err((project, Unread::of(&refusal)))
    }
    Err(e) => Err((project, Unread::of(&e))),
  }
}

/// What one project's store holds for a name.
enum Holds {
  /// The name holds a seat there.
  Seat,
  /// The project holds no record of the name.
  NoRecord,
  /// The live messages to the name, and its messages that their recipient
  /// has not handled, each with its address.
  Items(Vec<(Way, WatchEvent)>),
}

fn holds(store: &Store, name: &str) -> Result<Holds, StoreError> {
  if store.wb_node_exists(name)? {
    return Ok(Holds::Seat);
  }
  if !store
    .hydrate_no_seat()?
    .iter()
    .any(|record| record.name == name)
  {
    return Ok(Holds::NoRecord);
  }
  let roster = store.wb_monikers()?;
  let mut found: Vec<(Way, WatchEvent)> = wbwatch::steps(&[], &store.wb_inbox(name)?, &roster)
    .into_iter()
    .map(|event| (Way::Message, event))
    .collect();
  for seat in &roster {
    found.extend(
      wbwatch::steps(&[], &store.wb_inbox(seat)?, &roster)
        .into_iter()
        .filter(|event| event.message.sender == name)
        .map(|event| (Way::Sent, event)),
    );
  }
  Ok(Holds::Items(found))
}

/// One event of the inbox's watch, with its project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InboxEvent {
  /// The project's directory name, as estate todo names a project.
  pub project: String,
  pub root: String,
  pub step: InboxStep,
}

/// What one event of the inbox's watch reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InboxStep {
  /// A message or an edit in the project, as `wb watch` gives it there.
  Watched(Box<WatchEvent>),
  /// The project could not be read, with why and the remedy. Said once, and
  /// again only when the reason changes.
  Unreadable(Unread),
  /// The project, which could not be read or followed, is read again.
  Readable,
  /// The project has no store on disk, so the watch cannot follow it. Said
  /// once, with the remedy that makes the store.
  Unfollowed(Unread),
}

impl InboxEvent {
  /// The event's one word, which a line starts with and JSON carries.
  pub fn word(&self) -> &'static str {
    match &self.step {
      InboxStep::Watched(event) => event.step.word(),
      InboxStep::Unreadable(_) => "unreadable",
      InboxStep::Readable => "readable",
      InboxStep::Unfollowed(_) => "unfollowed",
    }
  }
}

impl Serialize for InboxEvent {
  /// One flat object, as `wb watch --json` prints a watch event, with the
  /// project after the step.
  fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    let mut map = serializer.serialize_map(None)?;
    map.serialize_entry("step", self.word())?;
    map.serialize_entry("project", &self.project)?;
    map.serialize_entry("root", &self.root)?;
    match &self.step {
      InboxStep::Watched(event) => {
        map.serialize_entry("anchor", &event.anchor)?;
        map.serialize_entry("seat", &event.seat)?;
        map.serialize_entry("message", &event.message)?;
      }
      InboxStep::Unreadable(unread) | InboxStep::Unfollowed(unread) => {
        map.serialize_entry("why", &unread.why)?;
        map.serialize_entry("remedy", &unread.remedy)?;
      }
      InboxStep::Readable => {}
    }
    map.end()
  }
}

/// Watch `name` in each project in the registry at `registry`. It gives
/// `emit` first each project that cannot be read or followed, in the
/// registry's order, then each live message to the name in stamp order. Then,
/// after each `pause`, it gives each new message and each edit in any
/// project, and each project that becomes unreadable, is read again or cannot
/// be followed. It reads the registry again at each pause, so a project
/// registered while it runs is followed from then. It returns `Ok` when
/// `emit` answers false, because the reader has gone.
///
/// # Errors
///
/// [`EstateError::Registry`] when the registry cannot be read, and, before
/// the first event, [`EstateError::InboxSeat`] when the name holds a seat in
/// a registered project. After the first event, a project where the name
/// takes a seat is said to be unreadable.
pub fn watch(
  registry: &Path,
  name: &str,
  pause: Duration,
  mut emit: impl FnMut(&InboxEvent) -> bool,
) -> Result<(), EstateError> {
  let mut followed: BTreeMap<PathBuf, Followed> = BTreeMap::new();
  let mut opening: Vec<InboxEvent> = Vec::new();
  for root in crate::projects::load(registry)?.roots() {
    let (now, steps) = follow(&root, registry, name, None);
    if matches!(now.state, State::Seat) {
      return Err(EstateError::InboxSeat {
        name: name.to_string(),
        project: now.project,
        root: root.display().to_string(),
      });
    }
    opening.extend(events(&root, &now.project, steps));
    followed.insert(root, now);
  }
  // A stable sort: the projects that cannot be read or followed first, in
  // the registry's order, and then the messages in stamp order.
  opening.sort_by(|a, b| stamp(a).cmp(&stamp(b)));
  for event in &opening {
    if !emit(event) {
      return Ok(());
    }
  }
  loop {
    std::thread::sleep(pause);
    let mut next = BTreeMap::new();
    let mut found = Vec::new();
    for root in crate::projects::load(registry)?.roots() {
      let was = followed.remove(&root);
      let (now, steps) = follow(&root, registry, name, was);
      found.extend(events(&root, &now.project, steps));
      next.insert(root, now);
    }
    followed = next;
    for event in &found {
      if !emit(event) {
        return Ok(());
      }
    }
  }
}

/// What the watch knows of one registered project.
struct Followed {
  /// The project's directory name, as estate todo names a project.
  project: String,
  state: State,
}

enum State {
  /// Its store is read.
  Reading(Reading),
  /// It could not be read, for `why`, and `before` holds the messages to the
  /// name at the last read that worked.
  Unreadable { why: String, before: Vec<WbMessage> },
  /// It has no store on disk.
  Unfollowed,
  /// The name holds a seat there.
  Seat,
}

/// A store that the watch reads: its data version at the last read, and the
/// messages to the name at that read.
struct Reading {
  path: PathBuf,
  store: Box<Store>,
  seen: i64,
  before: Vec<WbMessage>,
}

/// What the watch said of a project at its last read.
enum Said {
  Nothing,
  Read,
  Unreadable(String),
  Unfollowed,
  Seat,
}

/// One registered root at one read: what the watch knows of it now, and the
/// steps since `was`. A store that the watch reads, and that is still on
/// disk, is read again only when it moved. Any other root is opened afresh.
fn follow(
  root: &Path,
  registry: &Path,
  name: &str,
  was: Option<Followed>,
) -> (Followed, Vec<InboxStep>) {
  match was {
    Some(Followed {
      project,
      state: State::Reading(reading),
    }) if matches!(Store::exists_at(&reading.path), Ok(true)) => {
      moved(project, reading, name, root)
    }
    was => {
      let (said, before) = recall(was);
      fresh(root, registry, name, &said, before)
    }
  }
}

/// What the watch said of a project, and the messages to the name that it
/// has given there.
fn recall(was: Option<Followed>) -> (Said, Vec<WbMessage>) {
  match was.map(|followed| followed.state) {
    None => (Said::Nothing, Vec::new()),
    Some(State::Reading(reading)) => (Said::Read, reading.before),
    Some(State::Unreadable { why, before }) => (Said::Unreadable(why), before),
    Some(State::Unfollowed) => (Said::Unfollowed, Vec::new()),
    Some(State::Seat) => (Said::Seat, Vec::new()),
  }
}

/// A store that the watch reads, read again when it moved: its new messages
/// and edits, or why it can no longer be read.
fn moved(project: String, reading: Reading, name: &str, root: &Path) -> (Followed, Vec<InboxStep>) {
  match reread(&reading, name, &root.display().to_string()) {
    Ok(None) => (
      Followed {
        project,
        state: State::Reading(reading),
      },
      Vec::new(),
    ),
    Ok(Some(read)) => {
      let steps = watched(&reading.before, &read);
      (
        Followed {
          project,
          state: State::Reading(Reading {
            seen: read.seen,
            before: read.messages,
            ..reading
          }),
        },
        steps,
      )
    }
    Err(e) => unreadable(project, Unread::of(&e), &Said::Read, reading.before),
  }
}

/// A root opened afresh: its project read from the messages that the watch
/// has given there, or why it cannot be read or followed.
fn fresh(
  root: &Path,
  registry: &Path,
  name: &str,
  said: &Said,
  before: Vec<WbMessage>,
) -> (Followed, Vec<InboxStep>) {
  let shown = root.display().to_string();
  let (project, found) = match todo::open_root(root, registry) {
    Ok(opened) => opened,
    Err((project, unread)) => return unreadable(project, unread, said, before),
  };
  let path = found.db_path();
  let opening = match Store::opening_at(&path) {
    Ok(opening) => opening,
    Err(e) => return unreadable(project, Unread::of(&e), said, before),
  };
  if let Some(refusal) = wbwatch::unreadable(opening, &path, name, &shown) {
    let unread = Unread::of(&refusal);
    return match opening {
      Opening::Create => unfollowed(project, unread, said),
      _ => unreadable(project, unread, said, before),
    };
  }
  let store = match Store::open_read_only(&path) {
    Ok(store) => store,
    Err(e) => return unreadable(project, Unread::of(&e), said, before),
  };
  match store.wb_node_exists(name) {
    Ok(false) => {}
    Ok(true) => {
      let refusal = EstateError::InboxSeat {
        name: name.to_string(),
        project: project.clone(),
        root: shown,
      };
      let steps = match said {
        Said::Seat => Vec::new(),
        _ => vec![InboxStep::Unreadable(Unread::of(&refusal))],
      };
      return (
        Followed {
          project,
          state: State::Seat,
        },
        steps,
      );
    }
    Err(e) => return unreadable(project, Unread::of(&e), said, before),
  }
  let read = match read_all(&store, name) {
    Ok(read) => read,
    Err(e) => return unreadable(project, Unread::of(&e), said, before),
  };
  let mut steps = Vec::new();
  if matches!(said, Said::Unreadable(_) | Said::Unfollowed | Said::Seat) {
    steps.push(InboxStep::Readable);
  }
  steps.extend(watched(&before, &read));
  (
    Followed {
      project,
      state: State::Reading(Reading {
        path,
        store: Box::new(store),
        seen: read.seen,
        before: read.messages,
      }),
    },
    steps,
  )
}

/// One read of a project's store: its data version, the messages to the
/// name, and the board's seats.
struct Read {
  seen: i64,
  messages: Vec<WbMessage>,
  roster: Vec<String>,
}

fn read_all(store: &Store, name: &str) -> Result<Read, StoreError> {
  Ok(Read {
    seen: store.data_version()?,
    messages: store.wb_inbox(name)?,
    roster: store.wb_monikers()?,
  })
}

/// The store read again, or `None` when it did not move. A store that a
/// newer build moved, or that would now have to migrate, is refused, as
/// `wb watch` refuses it.
fn reread(reading: &Reading, name: &str, root: &str) -> Result<Option<Read>, FacadeError> {
  if reading.store.data_version()? == reading.seen {
    return Ok(None);
  }
  if let Some(refusal) =
    wbwatch::unreadable(Store::opening_at(&reading.path)?, &reading.path, name, root)
  {
    return Err(refusal);
  }
  Ok(Some(read_all(&reading.store, name)?))
}

/// The watch's steps between the messages given and a read.
fn watched(before: &[WbMessage], read: &Read) -> Vec<InboxStep> {
  wbwatch::steps(before, &read.messages, &read.roster)
    .into_iter()
    .map(|event| InboxStep::Watched(Box::new(event)))
    .collect()
}

/// A project that could not be read: said once, and again only when the
/// reason changes.
fn unreadable(
  project: String,
  unread: Unread,
  said: &Said,
  before: Vec<WbMessage>,
) -> (Followed, Vec<InboxStep>) {
  let why = unread.why.clone();
  let steps = match said {
    Said::Unreadable(was) if *was == why => Vec::new(),
    _ => vec![InboxStep::Unreadable(unread)],
  };
  (
    Followed {
      project,
      state: State::Unreadable { why, before },
    },
    steps,
  )
}

/// A project with no store on disk: said once.
fn unfollowed(project: String, unread: Unread, said: &Said) -> (Followed, Vec<InboxStep>) {
  let steps = match said {
    Said::Unfollowed => Vec::new(),
    _ => vec![InboxStep::Unfollowed(unread)],
  };
  (
    Followed {
      project,
      state: State::Unfollowed,
    },
    steps,
  )
}

/// Each step as an event of its project.
fn events(root: &Path, project: &str, steps: Vec<InboxStep>) -> Vec<InboxEvent> {
  let shown = root.display().to_string();
  steps
    .into_iter()
    .map(|step| InboxEvent {
      project: project.to_string(),
      root: shown.clone(),
      step,
    })
    .collect()
}

/// The order of the opening: each project's state first, and each message by
/// its stamp.
fn stamp(event: &InboxEvent) -> Option<&str> {
  match &event.step {
    InboxStep::Watched(watched) => Some(watched.message.recorded_at.as_str()),
    _ => None,
  }
}
