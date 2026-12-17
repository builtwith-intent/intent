//! Issue I64bbe42: **A SEARCH WHOSE `lang` NAMES A LANGUAGE THAT THE INDEX
//! GIVES TO NO FILE IS NOT WHOLE, AND THE SEARCH TOOL SAYS WHAT TO GREP.**
//!
//! The index holds a php file only as text, so a search with `lang` php can
//! reach no file. The answer says `complete: false`, with an entry that names
//! php and no file. The terminal prints each entry's words. The tool's JSON
//! carries the entry as data, and an entry that names no file gives an agent
//! nothing to grep, so the tool's note carries the same words.
//!
//! **RED ON THE COMMIT BEFORE THIS ONE**: the answer said `complete: true`
//! with no entry, so an agent read 0 hits as proof that a name was absent.

use crate::common::level_three::{INITIALIZE, estate, tool_text};
use intentsvcs::search::Unindexed;

#[test]
fn a_search_in_a_language_the_index_cannot_give_says_in_its_note_what_to_grep() {
  let dir = estate();
  let root = dir.path();
  std::fs::create_dir_all(root.join("web")).expect("mkdir web");
  std::fs::write(root.join("web/index.php"), "<?php\nfunction quokka() {}\n")
    .expect("write web/index.php");

  let (session, frames) = crate::common::mcp_session(
    root,
    Some(testkit::fixture_home()),
    &[
      INITIALIZE,
      r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"intent_search","arguments":{"query":"quokka","lang":"php"}}}"#,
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

  assert_eq!(
    answer["index"]["complete"], false,
    "an answer that can reach no php file is not whole: {answer}"
  );
  let php: Vec<Unindexed> = answer["index"]["unindexed"]
    .as_array()
    .expect("the unindexed list")
    .iter()
    .filter(|entry| entry["lang"] == "php")
    .map(|entry| serde_json::from_value(entry.clone()).expect("an unindexed entry"))
    .collect();
  assert!(!php.is_empty(), "an entry names php: {answer}");
  let note = answer["note"].as_str().unwrap_or_default();
  for entry in &php {
    assert!(
      note.contains(&entry.words()),
      "the note carries the words that the terminal prints, `{}`: {note:?}",
      entry.words()
    );
  }
}
