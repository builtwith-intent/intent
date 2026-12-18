//! Issue Ie1d99a3: **INTENT'S MCP SERVER ANSWERS THE ESTATE TOOLS IN A FOLDER
//! IN NO PROJECT.**
//!
//! `intent estate init` gives the Desk's folder a `.mcp.json`, and that folder
//! is in no project. An estate tool reads or writes the host and no project,
//! so the server answers it there, as the CLI does. Every other tool opens a
//! project, so it refuses there with its remedy.
//!
//! **RED ON THE BASE**: the server opened a project for each call, so it
//! refused every estate tool in a folder in no project.

use crate::common::level_three::{INITIALIZE, tool_text};
use crate::common::no_seat::{DESK, Estate, SESSION, text};

/// In the Desk's folder, the estate inbox tool answers what `--json` prints,
/// and a project tool refuses with the remedy that names a project.
#[test]
fn an_estate_tool_answers_in_a_folder_in_no_project_and_a_project_tool_refuses() {
  let e = Estate::new("hostmcp");
  e.register(&[&e.project]);
  let sent = e.send_as(DESK, "desk", &e.mediator, "a question");
  assert_eq!(sent.status.code(), Some(0), "{}", text(&sent));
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
    &e.outside,
    Some(&e.home),
    &[("CLAUDE_CONFIG_DIR", Some(&claude)), (SESSION, Some(DESK))],
    &[
      INITIALIZE,
      r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"intent_estate_inbox_show","arguments":{"name":"desk"}}}"#,
      r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"intent_st_list","arguments":{}}}"#,
    ],
  );
  assert!(
    session.status.success(),
    "the MCP session failed: {}",
    String::from_utf8_lossy(&session.stderr)
  );
  let (refused, answer) = tool_text(&frames, 2);
  assert!(
    !refused,
    "the estate tool refused in a folder in no project: {answer}"
  );
  let answered: serde_json::Value = serde_json::from_str(&answer).expect("the tool answers JSON");
  assert_eq!(answered, printed);

  let (refused, answer) = tool_text(&frames, 3);
  assert!(
    refused,
    "a project tool answered in a folder in no project: {answer}"
  );
  assert!(
    answer.contains("no Intent project found") && answer.contains("remedy:"),
    "the refusal names its remedy: {answer}"
  );
}
