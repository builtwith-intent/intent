//! Issue I3256864 at the process surface (hv decisions 267 to 270): a Claude
//! that holds no seat on a project's board writes to the project's mediator,
//! and to no other seat, with `--as <name>` and the project named. The
//! mediator answers it, and the sender reads its inbox with `wb show`.
//!
//! `desk` is the name of the session that holds estate control on this host.
//! Any other session gives a name of its own, which cannot be a seat's. A
//! sender with no seat commits nothing: the mediator commits its files.

use std::path::{Path, PathBuf};
use std::process::Output;

use intentsvcs::teams::Teams;

const SESSION: &str = "CLAUDE_CODE_SESSION_ID";
/// The session that takes estate control: the Desk.
const DESK: &str = "0a1b2c3d-0000-4000-8000-00000000de5c";
/// A session that does not hold estate control.
const OTHER: &str = "0a1b2c3d-0000-4000-8000-0000000007e2";

/// One host: its HOME and Claude directory, a project whose board declares
/// the team, and a folder in no project, where the Desk works. The Desk's
/// session holds estate control, and a second session does not.
struct Estate {
  _dir: tempfile::TempDir,
  home: PathBuf,
  claude: PathBuf,
  project: PathBuf,
  outside: PathBuf,
  mediator: String,
  worker: String,
}

impl Estate {
  fn new(name: &str) -> Estate {
    let dir = tempfile::tempdir().expect("tempdir");
    let base = std::fs::canonicalize(dir.path()).expect("canonical tempdir");
    let home = base.join("home");
    let claude = home.join(".claude");
    let project = base.join("proj");
    let outside = base.join("desk");
    for made in [claude.join("sessions"), project.clone(), outside.clone()] {
      std::fs::create_dir_all(&made).expect("mkdir");
    }
    let mut e = Estate {
      _dir: dir,
      home,
      claude,
      project,
      outside,
      mediator: String::new(),
      worker: String::new(),
    };
    for args in [&["init", name][..], &["wb", "init", "team", "--apply"]] {
      let out = e.run(&e.project, None, args);
      assert_eq!(out.status.code(), Some(0), "{args:?}: {}", text(&out));
    }
    let file = std::fs::read_to_string(e.project.join("intent/whiteboard/declaration.json"))
      .expect("the declaration");
    let d: serde_json::Value = serde_json::from_str(&file).expect("plain JSON");
    let human = d["human"].as_str().expect("human").to_string();
    e.mediator = d["mediator"].as_str().expect("mediator").to_string();
    e.worker = Teams::new(&testkit::repo_root())
      .resolve(&["team".to_string()], None, false)
      .expect("team resolves")
      .seats
      .into_iter()
      .map(|s| s.moniker)
      .find(|m| m != &human && m != &e.mediator)
      .expect("a seat that is neither");
    e.session(std::process::id(), DESK, "the-desk");
    e.session(std::os::unix::process::parent_id(), OTHER, "a-session");
    let took = e.run(&e.outside, Some(DESK), &["estate", "control", "take"]);
    assert_eq!(took.status.code(), Some(0), "control take: {}", text(&took));
    e
  }

  /// One run of this build's `intent` in `cwd`, as `session`, or from a
  /// terminal with no session.
  fn run(&self, cwd: &Path, session: Option<&str>, args: &[&str]) -> Output {
    let mut c = crate::common::intent();
    c.args(args)
      .current_dir(cwd)
      .env("HOME", &self.home)
      .env("CLAUDE_CONFIG_DIR", &self.claude)
      .stdin(testkit::lifeline_for(args));
    match session {
      Some(id) => c.env(SESSION, id),
      None => c.env_remove(SESSION),
    };
    c.output().expect("run intent")
  }

  /// One Claude Code session file, in the shape Claude Code writes it, in the
  /// folder in no project.
  fn session(&self, pid: u32, session_id: &str, name: &str) {
    let start = intentsvcs::estate::proc_start_of(pid)
      .expect("read a process's start")
      .expect("the process runs");
    let body = serde_json::json!({
      "pid": pid,
      "sessionId": session_id,
      "cwd": self.outside,
      "startedAt": 1_792_820_660_805_u64,
      "procStart": start,
      "version": "2.1.310",
      "kind": "interactive",
      "entrypoint": "cli",
      "name": name,
      "status": "busy",
      "updatedAt": 1_792_848_120_372_u64,
      "statusUpdatedAt": 1_792_848_120_372_u64,
    });
    std::fs::write(
      self.claude.join("sessions").join(format!("{pid}.json")),
      serde_json::to_vec_pretty(&body).expect("json"),
    )
    .expect("write a session file");
  }

  fn root(&self) -> String {
    self.project.display().to_string()
  }

  /// A send from the folder in no project, as `session`, under `name`.
  fn send_as(&self, session: &str, name: &str, to: &str, body: &str) -> Output {
    self.run(
      &self.outside,
      Some(session),
      &[
        "wb",
        "ask",
        to,
        body,
        "--as",
        name,
        "--project",
        &self.root(),
      ],
    )
  }

  /// `wb show <name>` from the folder in no project, as the Desk.
  fn show(&self, name: &str) -> String {
    let out = self.run(
      &self.outside,
      Some(DESK),
      &["wb", "show", name, "--project", &self.root()],
    );
    assert_eq!(out.status.code(), Some(0), "wb show {name}: {}", text(&out));
    String::from_utf8_lossy(&out.stdout).into_owned()
  }

  /// What a write lands in the project: its boards and its canon.
  fn written(&self) -> Vec<std::collections::BTreeMap<PathBuf, Vec<u8>>> {
    ["intent/whiteboard", "intent/.canon"]
      .iter()
      .map(|rel| crate::common::tree(&self.project.join(rel)))
      .collect()
  }

  fn inbox(&self, recipient: &str, sender: &str) -> String {
    std::fs::read_to_string(
      self
        .project
        .join(format!("intent/whiteboard/{recipient}/inbox.{sender}.md")),
    )
    .unwrap_or_else(|e| panic!("{recipient}'s inbox from {sender}: {e}"))
  }

  /// Doctor's half-staged findings in the project, run as git runs it while it
  /// makes a commit: with the commit's index named (issue I841398a).
  fn half_staged_in_a_commit(&self) -> Vec<(String, String)> {
    let args = ["doctor", "--format", "json"];
    let out = crate::common::intent()
      .args(args)
      .current_dir(&self.project)
      .env("HOME", &self.home)
      .env("CLAUDE_CONFIG_DIR", &self.claude)
      .env_remove(SESSION)
      .env("GIT_INDEX_FILE", self.project.join(".git").join("index"))
      .stdin(testkit::lifeline_for(&args))
      .output()
      .expect("run doctor");
    crate::common::half_staged_findings(&out)
  }
}

fn text(out: &Output) -> String {
  format!(
    "stdout: {}\nstderr: {}",
    String::from_utf8_lossy(&out.stdout),
    String::from_utf8_lossy(&out.stderr)
  )
}

/// The anchor of an inbox view's first message: the stamp in its heading.
fn first_anchor(inbox: &str) -> String {
  let heading = inbox
    .lines()
    .find_map(|line| line.strip_prefix("## ("))
    .unwrap_or_else(|| panic!("no message heading: {inbox}"));
  heading[..heading.find(')').expect("the stamp's closing bracket")].to_string()
}

/// The files that a verb's output names as `owner`'s to commit.
fn owned_by<'a>(stdout: &'a str, owner: &str) -> Vec<&'a str> {
  let mark = format!(" ({owner}'s)");
  stdout
    .lines()
    .filter_map(|line| line.strip_prefix("re-rendered: "))
    .filter_map(|line| line.strip_suffix(mark.as_str()))
    .collect()
}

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
  assert_eq!(e.written(), before, "a refused send wrote");
  let back = e.run(
    &e.project,
    None,
    &["wb", "ask", "sleeve-agent", "a reply", "--node", &e.worker],
  );
  assert_eq!(back.status.code(), Some(1), "{}", text(&back));
  let said = String::from_utf8_lossy(&back.stderr);
  assert!(said.contains(&format!("`{}`", e.mediator)), "{said}");
  assert_eq!(e.written(), before, "a refused write to the sender wrote");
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
