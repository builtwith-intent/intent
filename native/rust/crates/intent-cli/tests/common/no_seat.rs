//! One host for the arms about a Claude with no seat (issue I3256864) and the
//! issues that build on it: its HOME and Claude directory, a project whose
//! board declares the team, and a folder in no project, where the Desk works.
//! The Desk's session holds estate control, and a second session does not.
//!
//! **ONE FIXTURE FOR EVERY FILE THAT NEEDS A PROVED DESK.** The routes, the
//! watch, the estate read, the relay and the MCP send tool all drive this
//! host, so no file keeps its own copy of how a session proves `desk`.

use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Output, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::thread::JoinHandle;
use std::time::Duration;

use intentsvcs::teams::Teams;

pub const SESSION: &str = "CLAUDE_CODE_SESSION_ID";
/// The session that takes estate control: the Desk.
pub const DESK: &str = "0a1b2c3d-0000-4000-8000-00000000de5c";
/// A session that does not hold estate control.
pub const OTHER: &str = "0a1b2c3d-0000-4000-8000-0000000007e2";

/// How long a watch's arm waits for one line.
const LINE_WAIT: Duration = Duration::from_secs(20);
/// The pause between two looks at a watch that is to end, and how many looks
/// it gets: twenty seconds in all, as the slots watch's arm waits.
const POLL: Duration = Duration::from_millis(50);
const POLLS: usize = 400;

/// One host: its HOME and Claude directory, a project whose board declares
/// the team, and a folder in no project, where the Desk works. The Desk's
/// session holds estate control, and a second session does not.
pub struct Estate {
  _dir: tempfile::TempDir,
  base: PathBuf,
  pub home: PathBuf,
  pub claude: PathBuf,
  pub project: PathBuf,
  pub outside: PathBuf,
  pub mediator: String,
  pub worker: String,
}

impl Estate {
  pub fn new(name: &str) -> Estate {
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
      base,
      home,
      claude,
      project,
      outside,
      mediator: String::new(),
      worker: String::new(),
    };
    e.declare_the_team(&e.project, name);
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

  /// `intent init <name>` and the team's board in `root`.
  fn declare_the_team(&self, root: &Path, name: &str) {
    for args in [&["init", name][..], &["wb", "init", "team", "--apply"]] {
      let out = self.run(root, None, args);
      assert_eq!(out.status.code(), Some(0), "{args:?}: {}", text(&out));
    }
  }

  /// A second project on this host, `name`, whose board declares the same
  /// team, so its mediator and its worker have the same monikers.
  pub fn another_project(&self, name: &str) -> PathBuf {
    let root = self.base.join(name);
    std::fs::create_dir_all(&root).expect("mkdir another project");
    self.declare_the_team(&root, name);
    root
  }

  /// The host's project registry, naming `roots` in this order.
  pub fn register(&self, roots: &[&Path]) {
    let config = self.home.join(".config/intent");
    std::fs::create_dir_all(&config).expect("the config dir");
    let projects: Vec<serde_json::Value> = roots
      .iter()
      .map(|root| serde_json::json!({ "root": root.display().to_string() }))
      .collect();
    std::fs::write(
      config.join("projects.json"),
      serde_json::json!({ "schema": 1, "projects": projects }).to_string(),
    )
    .expect("write the registry");
  }

  /// A `Command` for this build's `intent` in `cwd`, as `session`, or from a
  /// terminal with no session.
  pub fn command(&self, cwd: &Path, session: Option<&str>, args: &[&str]) -> Command {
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
    c
  }

  /// One run of this build's `intent` in `cwd`, as `session`, or from a
  /// terminal with no session.
  pub fn run(&self, cwd: &Path, session: Option<&str>, args: &[&str]) -> Output {
    self
      .command(cwd, session, args)
      .output()
      .expect("run intent")
  }

  /// A command that runs until its reader goes, eg `wb watch`, started in
  /// `cwd` as `session`, with each line of its stdout handed on as it comes.
  pub fn watch(&self, cwd: &Path, session: Option<&str>, args: &[&str]) -> Watch {
    let mut child = self
      .command(cwd, session, args)
      .stdin(Stdio::null())
      .stdout(Stdio::piped())
      .stderr(Stdio::piped())
      .spawn()
      .expect("start the watch");
    let stdout = child.stdout.take().expect("the watch's stdout");
    let (tx, rx) = channel();
    let reader = std::thread::spawn(move || {
      for line in BufReader::new(stdout).lines().map_while(Result::ok) {
        if tx.send(line).is_err() {
          break;
        }
      }
    });
    Watch {
      child,
      lines: Some(rx),
      reader,
    }
  }

  /// One Claude Code session file, in the shape Claude Code writes it, in the
  /// folder in no project.
  pub fn session(&self, pid: u32, session_id: &str, name: &str) {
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

  pub fn root(&self) -> String {
    self.project.display().to_string()
  }

  /// A send from the folder in no project, as `session`, under `name`.
  pub fn send_as(&self, session: &str, name: &str, to: &str, body: &str) -> Output {
    self.send_as_in(&self.project, session, name, to, body)
  }

  /// [`Estate::send_as`] into the project at `project`.
  pub fn send_as_in(
    &self,
    project: &Path,
    session: &str,
    name: &str,
    to: &str,
    body: &str,
  ) -> Output {
    let root = project.display().to_string();
    self.run(
      &self.outside,
      Some(session),
      &["wb", "ask", to, body, "--as", name, "--project", &root],
    )
  }

  /// A send from the seat `from`, in the project, from a terminal with no
  /// session; the arm asserts that it succeeded.
  pub fn ask(&self, from: &str, to: &str, body: &str) {
    self.ask_in(&self.project, from, to, body);
  }

  /// [`Estate::ask`] in the project at `project`.
  pub fn ask_in(&self, project: &Path, from: &str, to: &str, body: &str) {
    let out = self.run(project, None, &["wb", "ask", to, body, "--node", from]);
    assert_eq!(out.status.code(), Some(0), "{from} -> {to}: {}", text(&out));
  }

  /// `wb show <name>` from the folder in no project, as the Desk.
  pub fn show(&self, name: &str) -> String {
    let out = self.run(
      &self.outside,
      Some(DESK),
      &["wb", "show", name, "--project", &self.root()],
    );
    assert_eq!(out.status.code(), Some(0), "wb show {name}: {}", text(&out));
    String::from_utf8_lossy(&out.stdout).into_owned()
  }

  /// What a write lands in the project: its boards and its canon.
  pub fn written(&self) -> Vec<std::collections::BTreeMap<PathBuf, Vec<u8>>> {
    ["intent/whiteboard", "intent/.canon"]
      .iter()
      .map(|rel| crate::common::tree(&self.project.join(rel)))
      .collect()
  }

  pub fn inbox(&self, recipient: &str, sender: &str) -> String {
    std::fs::read_to_string(
      self
        .project
        .join(format!("intent/whiteboard/{recipient}/inbox.{sender}.md")),
    )
    .unwrap_or_else(|e| panic!("{recipient}'s inbox from {sender}: {e}"))
  }

  /// Doctor's half-staged findings in the project, run as git runs it while it
  /// makes a commit: with the commit's index named (issue I841398a).
  pub fn half_staged_in_a_commit(&self) -> Vec<(String, String)> {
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

/// A watch that runs: its lines as they come, and the child, which the arm
/// kills if it ends while the watch still runs.
pub struct Watch {
  child: Child,
  lines: Option<Receiver<String>>,
  reader: JoinHandle<()>,
}

impl Watch {
  /// The watch's next line. `waited_for` says what the arm waits for.
  pub fn next(&self, waited_for: &str) -> String {
    self
      .lines
      .as_ref()
      .expect("the reader is still here")
      .recv_timeout(LINE_WAIT)
      .unwrap_or_else(|e| panic!("no line from the watch for {waited_for}: {e}"))
  }

  /// The reader goes, as a stopped Monitor's or `| head -n 1`'s does: the
  /// forwarding thread stops at the next line it is handed and closes the
  /// pipe, so the watch's write after that line meets no reader.
  pub fn lose_the_reader(&mut self) {
    self.lines = None;
  }

  /// Wait until the forwarding thread has closed the pipe, after the line
  /// that [`Watch::lose_the_reader`] lets it take.
  pub fn wait_for_the_reader_to_go(&self) {
    let gone = (0..POLLS).any(|_| {
      let gone = self.reader.is_finished();
      if !gone {
        std::thread::sleep(POLL);
      }
      gone
    });
    assert!(gone, "the reader never took the watch's next line");
  }

  /// The watch's exit and its stderr, once it has ended by itself.
  pub fn ended(&mut self) -> (ExitStatus, String) {
    let status = (0..POLLS)
      .find_map(|_| {
        let done = self.child.try_wait().expect("poll the watch");
        if done.is_none() {
          std::thread::sleep(POLL);
        }
        done
      })
      .expect("the watch ended by itself");
    let mut err = String::new();
    self
      .child
      .stderr
      .take()
      .expect("the watch's stderr")
      .read_to_string(&mut err)
      .expect("read the watch's stderr");
    (status, err)
  }
}

impl Drop for Watch {
  fn drop(&mut self) {
    let _ = self.child.kill();
    let _ = self.child.wait();
  }
}

pub fn text(out: &Output) -> String {
  format!(
    "stdout: {}\nstderr: {}",
    String::from_utf8_lossy(&out.stdout),
    String::from_utf8_lossy(&out.stderr)
  )
}

/// The anchor of an inbox view's first message: the stamp in its heading.
pub fn first_anchor(inbox: &str) -> String {
  let heading = inbox
    .lines()
    .find_map(|line| line.strip_prefix("## ("))
    .unwrap_or_else(|| panic!("no message heading: {inbox}"));
  heading[..heading.find(')').expect("the stamp's closing bracket")].to_string()
}

/// The files that a verb's output names as `owner`'s to commit.
pub fn owned_by<'a>(stdout: &'a str, owner: &str) -> Vec<&'a str> {
  let mark = format!(" ({owner}'s)");
  stdout
    .lines()
    .filter_map(|line| line.strip_prefix("re-rendered: "))
    .filter_map(|line| line.strip_suffix(mark.as_str()))
    .collect()
}
