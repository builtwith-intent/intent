//! Issue I2fa6b47 (hv decision 279): **A FILE IN A LANGUAGE THAT THE INDEX
//! NAMES AND CANNOT READ IS LISTED, WITH ITS REASON.**
//!
//! The index gives a php file the language php and parses nothing, because no
//! pack reads php. `index status` lists the file under `php no-grammar`, in its
//! text and in its JSON. A search for a definition whose `lang` is php names
//! the file with the same reason, so an agent knows which file to grep. Only
//! the structural tier answers a search for a definition. A text search reads
//! each file's text, so it is complete and names no file (issue 0548).
//!
//! **RED ON THE BASE**: the index gave a php file no language. Status listed no
//! php, and the search's entry for php named no file.

use crate::common::level_three::{INITIALIZE, estate, run, tool_text};

#[test]
fn a_php_file_is_listed_under_no_grammar_in_status_and_in_the_search() {
  let dir = estate();
  let root = dir.path();
  std::fs::create_dir_all(root.join("web")).expect("mkdir web");
  std::fs::write(root.join("web/index.php"), "<?php\nfunction quokka() {}\n")
    .expect("write web/index.php");
  let (_, err, code) = run(&["index", "rebuild"], root);
  assert_eq!(code, 0, "index rebuild: {err}");

  let (out, err, code) = run(&["index", "status", "--json"], root);
  assert_eq!(code, 0, "index status --json: {err}");
  let status: serde_json::Value = serde_json::from_str(&out).expect("status --json is JSON");
  assert_eq!(
    status["unindexed"]["php"]["no-grammar"]["paths"],
    serde_json::json!(["web/index.php"]),
    "status lists the php file under php no-grammar: {status}"
  );

  let (out, err, code) = run(&["index", "status"], root);
  assert_eq!(code, 0, "index status: {err}");
  assert!(
    out
      .lines()
      .any(|line| line == "unindexed: php no-grammar  1"),
    "the text names the reason: {out}"
  );

  let (session, frames) = crate::common::mcp_session(
    root,
    Some(testkit::fixture_home()),
    &[
      INITIALIZE,
      r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"intent_search","arguments":{"query":"quokka","lang":"php","kind":"def"}}}"#,
    ],
  );
  assert!(
    session.status.success(),
    "the MCP session failed: {}",
    String::from_utf8_lossy(&session.stderr)
  );
  let (refused, text) = tool_text(&frames, 2);
  assert!(!refused, "the search is answered: {text}");
  let answer: serde_json::Value = serde_json::from_str(&text).expect("the envelope is JSON");
  assert_eq!(answer["index"]["complete"], false, "{answer}");
  let php = answer["index"]["unindexed"]
    .as_array()
    .expect("the unindexed list")
    .iter()
    .find(|entry| entry["lang"] == "php")
    .unwrap_or_else(|| panic!("an entry names php: {answer}"));
  assert_eq!(php["reason"], "no-grammar", "{answer}");
  assert_eq!(
    php["paths"],
    serde_json::json!(["web/index.php"]),
    "the entry names the file to grep: {answer}"
  );
}
