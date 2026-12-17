//! Issue I177f67b: **`--project <project>` reaches every command, before or
//! after its verb, except the commands that the dispatch table says refuse
//! it, and each of those says why.**
//!
//! Every arm runs from a project of its own (`here`) under a fixture `HOME`,
//! and names a second project (`there`) by its path, which needs no registry
//! (cc's `a_path_reaches_a_project_the_registry_does_not_list`). The name
//! forms, and the refusals of a name that matches two projects or none, are
//! issue 0590's, in `issues_project_names_another_estate.rs`.
//!
//! The checks over the whole table are unit tests: `spine.rs` checks that
//! every command takes the flag and hides it where it refuses it, and
//! `mcp.rs` checks that a tool has a `project` parameter exactly where its
//! command takes the flag. The arms here drive the binary, so they show the
//! same rules end to end.

use std::path::{Path, PathBuf};

struct Pair {
  _dir: tempfile::TempDir,
  home: PathBuf,
  /// The working directory's project.
  here: PathBuf,
  /// The project that each arm names.
  there: PathBuf,
}

impl Pair {
  /// `there` as `--project` takes it: a path, so no registry is read.
  fn named(&self) -> String {
    self.there.display().to_string()
  }
}

fn run(home: &Path, cwd: &Path, args: &[&str]) -> (String, String, i32) {
  let out = crate::common::intent()
    .args(args)
    .env("HOME", home)
    .current_dir(cwd)
    .stdin(testkit::lifeline_for(args))
    .output()
    .expect("run the v3 binary");
  (
    String::from_utf8_lossy(&out.stdout).into_owned(),
    String::from_utf8_lossy(&out.stderr).into_owned(),
    out.status.code().unwrap_or(-1),
  )
}

/// Two projects under one fixture `HOME`: `here`, where each arm runs, and
/// `there`, which each arm names.
fn pair() -> Pair {
  let dir = tempfile::tempdir().expect("tempdir");
  let base = std::fs::canonicalize(dir.path()).expect("canonical tempdir");
  let home = base.join("home");
  std::fs::create_dir_all(&home).expect("home");
  let project = |dirname: &str, name: &str| {
    let root = base.join(dirname);
    std::fs::create_dir_all(&root).expect("project dir");
    let (_, err, code) = run(&home, &root, &["init", name]);
    assert_eq!(code, 0, "fixture init of {dirname} failed: {err}");
    root
  };
  let here = project("here", "Here");
  let there = project("there", "There");
  Pair {
    _dir: dir,
    home,
    here,
    there,
  }
}

/// The line that says which project a command acted on. The door prints it
/// on stderr, once for each invocation.
fn named_line(root: &Path) -> String {
  format!(
    "project: {} at {}",
    root.file_name().expect("a name").to_string_lossy(),
    root.display()
  )
}

/// A write and a read act on the named project, with the flag after the verb
/// and before it, and the working directory's project is left byte for byte.
/// The project line goes to stderr, so stdout is what the command prints
/// without the flag.
#[test]
fn a_write_and_a_read_reach_the_named_project_from_either_side_of_the_verb() {
  let p = pair();
  let there = p.named();
  let before = crate::common::tree(&p.here);

  let (out, err, code) = run(
    &p.home,
    &p.here,
    &["st", "new", "Filed from here", "--project", &there],
  );
  assert_eq!(code, 0, "stdout={out}\nstderr={err}");
  assert!(
    err.lines().any(|line| line == named_line(&p.there)),
    "the write did not name where it wrote: {err}"
  );
  assert!(
    !out.lines().any(|line| line.starts_with("project: ")),
    "the project line reached stdout: {out}"
  );
  let id = crate::common::created(&out);

  let (listed, err, code) = run(
    &p.home,
    &p.here,
    &["--project", &there, "st", "list", "--status", "all"],
  );
  assert_eq!(code, 0, "{err}");
  assert!(
    listed.contains("Filed from here"),
    "the read did not list the named project's thread: {listed}"
  );
  let (_, err, code) = run(&p.home, &p.there, &["st", "show", &id]);
  assert_eq!(code, 0, "the thread is not in the named project: {err}");
  assert_eq!(
    crate::common::tree(&p.here),
    before,
    "the working directory's project changed"
  );

  // The control reads the working directory's own project, which opens it,
  // so it runs after the comparison above.
  let (listed, err, code) = run(&p.home, &p.here, &["st", "list", "--status", "all"]);
  assert_eq!(code, 0, "{err}");
  assert!(
    !listed.contains("Filed from here"),
    "the thread was filed in the working directory's project: {listed}"
  );
}

/// A file argument is read where the command runs, and the named project
/// takes what the file says.
#[test]
fn a_file_argument_is_read_from_the_working_directory() {
  let p = pair();
  let (out, err, code) = run(&p.home, &p.there, &["st", "new", "Has an objective"]);
  assert_eq!(code, 0, "{err}");
  let id = crate::common::created(&out);
  std::fs::write(
    p.here.join("objective.md"),
    "Read from the working directory.\n",
  )
  .expect("write the objective");
  let before = crate::common::tree(&p.here);

  let (out, err, code) = run(
    &p.home,
    &p.here,
    &[
      "set",
      &id,
      "objective",
      "--from",
      "objective.md",
      "--project",
      &p.named(),
    ],
  );
  assert_eq!(code, 0, "stdout={out}\nstderr={err}");
  let (shown, err, code) = run(&p.home, &p.there, &["st", "show", &id]);
  assert_eq!(code, 0, "{err}");
  assert!(
    shown.contains("Read from the working directory."),
    "the objective did not reach the named project: {shown}"
  );
  assert_eq!(
    crate::common::tree(&p.here),
    before,
    "the working directory's project changed"
  );
}

/// A command that reads a project's own files reads the named project's:
/// `info` reports its root and its name, and `search --outline` reads its
/// index.
#[test]
fn info_and_the_index_answer_for_the_named_project() {
  let p = pair();
  let (_, err, code) = run(&p.home, &p.there, &["lang", "init", "rust"]);
  assert_eq!(code, 0, "{err}");
  std::fs::create_dir_all(p.there.join("src")).expect("the source directory");
  std::fs::write(
    p.there.join("src").join("lib.rs"),
    "pub fn only_in_there() {}\n",
  )
  .expect("write the source");
  let (_, err, code) = run(&p.home, &p.there, &["index", "rebuild"]);
  assert_eq!(code, 0, "{err}");
  let there = p.named();

  let (info, err, code) = run(&p.home, &p.here, &["info", "--project", &there]);
  assert_eq!(code, 0, "{err}");
  let says = |words: &[&str]| {
    info
      .lines()
      .any(|line| line.split_whitespace().eq(words.iter().copied()))
  };
  assert!(
    says(&["Location:", there.as_str()]) && says(&["Name:", "There"]),
    "info did not report the named project: {info}"
  );

  let (outline, err, code) = run(
    &p.home,
    &p.here,
    &["search", "--outline", "src/lib.rs", "--project", &there],
  );
  assert_eq!(code, 0, "{err}");
  assert!(
    outline.contains("only_in_there"),
    "the outline did not read the named project's index: {outline}"
  );
}

/// Each command that refuses the flag says why, in the words that the
/// dispatch table declares for it, and reads and writes nothing. Each sample
/// names the command it runs and the declared path that refuses it: an exact
/// path of one word, an exact path of two, and a family that refuses it for
/// each command under it.
#[test]
fn a_command_that_refuses_the_flag_says_why_and_writes_nothing() {
  let p = pair();
  let there = p.named();
  let bare = p.here.parent().expect("the fixture base").join("bare");
  std::fs::create_dir_all(&bare).expect("a directory in no project");
  let table: serde_json::Value =
    serde_json::from_str(intent_cli::dispatch::TABLE).expect("the table parses");
  let project = table["globals"]
    .as_array()
    .expect("the table declares its root-level flags")
    .iter()
    .find(|global| global["spellings"][0] == "--project")
    .expect("the table declares --project");
  let declared = |path: &str| {
    project["refused"]
      .as_array()
      .expect("--project declares the commands that refuse it")
      .iter()
      .find(|group| {
        group["paths"]
          .as_array()
          .is_some_and(|paths| paths.iter().any(|p| p == path))
      })
      .map(|group| {
        (
          group["why"].as_str().expect("a why").to_string(),
          group["remedy"].as_str().expect("a remedy").to_string(),
        )
      })
      .unwrap_or_else(|| panic!("the table does not refuse `{path}`"))
  };
  let here_before = crate::common::tree(&p.here);
  let there_before = crate::common::tree(&p.there);

  for (cwd, invoked, rest, refused_at) in [
    (&bare, "init", &["Elsewhere"][..], "init"),
    (&p.here, "wb ask", &["vc", "hello"][..], "wb ask"),
    (&p.here, "estate status", &[][..], "estate"),
    (&p.here, "daemon status", &[][..], "daemon"),
  ] {
    let (why, remedy) = declared(refused_at);
    let mut args: Vec<&str> = invoked.split(' ').collect();
    args.extend(rest);
    args.extend(["--project", there.as_str()]);
    let (out, err, code) = run(&p.home, cwd, &args);
    // Exit 1: `spine::Failure::Error`, the command ran and the answer is no.
    assert_eq!(code, 1, "`intent {invoked}`: stdout={out}\nstderr={err}");
    assert!(
      err.contains(&format!("`intent {invoked}` does not take --project"))
        && err.contains(&why)
        && err.contains(&remedy),
      "`intent {invoked}` did not give the reason and the remedy the table declares: {err}"
    );
    assert!(
      !err.lines().any(|line| line.starts_with("project: ")),
      "`intent {invoked}` opened the named project before it refused: {err}"
    );
  }
  assert!(
    std::fs::read_dir(&bare)
      .expect("read the bare directory")
      .next()
      .is_none(),
    "`intent init` wrote into the working directory before it refused"
  );
  assert_eq!(
    crate::common::tree(&p.here),
    here_before,
    "the working directory's project changed"
  );
  assert_eq!(
    crate::common::tree(&p.there),
    there_before,
    "the named project changed"
  );
}

/// The flag with no command is refused, as `--daemon` with none is: nothing
/// takes it.
#[test]
fn the_flag_with_no_command_is_refused() {
  let p = pair();
  let (out, err, code) = run(&p.home, &p.here, &["--project", &p.named()]);
  assert_eq!(code, 1, "stdout={out}\nstderr={err}");
  assert!(
    err.contains("`--project` is given with no command"),
    "the refusal did not say why: {err}"
  );
}

/// `intent --help` lists the flag once, at the root. A command that takes it
/// lists it in its own help, and a command that refuses it does not.
#[test]
fn the_flag_is_in_the_help_of_each_command_that_takes_it() {
  let p = pair();
  let help = |argv: &[&str]| {
    let mut args = argv.to_vec();
    args.push("--help");
    let (out, err, code) = run(&p.home, &p.here, &args);
    assert_eq!(code, 0, "`intent {}`: {err}", args.join(" "));
    out
  };
  let root = help(&[]);
  assert_eq!(
    root.matches("--project").count(),
    1,
    "`intent --help` does not list --project exactly once: {root}"
  );
  for argv in [&["st", "list"][..], &["issues", "add"][..]] {
    let text = help(argv);
    assert!(
      text.contains("--project"),
      "`intent {} --help` does not list --project: {text}",
      argv.join(" ")
    );
  }
  for argv in [&["init"][..], &["estate", "status"][..]] {
    let text = help(argv);
    assert!(
      !text.contains("--project"),
      "`intent {} --help` lists --project, which it refuses: {text}",
      argv.join(" ")
    );
  }
}

/// A tool whose command takes the flag has a `project` parameter, and a call
/// that names a project is answered from that project. A tool whose command
/// refuses the flag has no such parameter, and refuses one by name.
#[test]
fn an_mcp_call_names_its_project_where_its_command_takes_the_flag() {
  let p = pair();
  let (_, err, code) = run(&p.home, &p.there, &["st", "new", "Listed over MCP"]);
  assert_eq!(code, 0, "{err}");
  let there = serde_json::to_string(&p.named()).expect("a JSON string");
  let list = format!(
    r#"{{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{{"name":"intent_st_list","arguments":{{"status":"all","project":{there}}}}}}}"#
  );
  let status = format!(
    r#"{{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{{"name":"intent_estate_status","arguments":{{"project":{there}}}}}}}"#
  );
  let (out, frames) = crate::common::mcp_session(
    &p.here,
    Some(&p.home),
    &[
      r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"drive","version":"0"}}}"#,
      r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
      r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
      &list,
      &status,
    ],
  );
  assert!(
    out.status.success(),
    "the MCP session failed: {}",
    String::from_utf8_lossy(&out.stderr)
  );
  let answer = |id: i64| {
    frames
      .iter()
      .find(|frame| frame["id"] == id)
      .unwrap_or_else(|| panic!("no response to request {id}: {frames:?}"))
  };
  let tools = answer(2)["result"]["tools"]
    .as_array()
    .expect("tools/list lists tools");
  let takes = |name: &str| {
    tools
      .iter()
      .find(|tool| tool["name"] == name)
      .unwrap_or_else(|| panic!("no tool named {name}"))["inputSchema"]["properties"]
      .get("project")
      .is_some()
  };
  assert!(
    takes("intent_st_list"),
    "intent_st_list has no project parameter"
  );
  assert!(
    !takes("intent_estate_status"),
    "intent_estate_status has a project parameter, and its command refuses --project"
  );

  let listed = &answer(3)["result"];
  assert_eq!(listed["isError"], false, "the call was refused: {listed}");
  assert!(
    listed["content"][0]["text"]
      .as_str()
      .expect("text")
      .contains("Listed over MCP"),
    "the call did not answer from the named project: {listed}"
  );
  let refused = &answer(4)["result"];
  assert_eq!(refused["isError"], true, "the call was answered: {refused}");
  assert!(
    refused["content"][0]["text"]
      .as_str()
      .expect("text")
      .contains("no parameter named `project`"),
    "the call was refused for another reason: {refused}"
  );
}
