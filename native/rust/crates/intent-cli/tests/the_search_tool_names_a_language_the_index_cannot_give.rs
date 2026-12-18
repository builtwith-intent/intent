//! Issue I64bbe42: **A SEARCH WHOSE `lang` NAMES A LANGUAGE THAT THE INDEX
//! GIVES TO NO FILE IS NOT WHOLE, AND THE SEARCH TOOL SAYS WHAT TO GREP.**
//!
//! The index holds a cobol file only as text, so a search with `lang` cobol
//! can reach no file. The answer says `complete: false`, with an entry that
//! names cobol and no file. The terminal prints each entry's words. The tool's
//! JSON carries the entry as data, and an entry that names no file gives an
//! agent nothing to grep, so the tool's note carries the same words.
//!
//! **RED ON THE COMMIT BEFORE THIS ONE**: the answer said `complete: true`
//! with no entry, so an agent read 0 hits as proof that a name was absent.
//!
//! **COBOL SINCE ISSUE I2fa6b47.** The index now names php, and its entry
//! names each php file under `no-grammar`. Cobol is in no row of the index's
//! roster, so its entry still names no file, which is this arm's subject. The
//! move passes on its base, where cobol was in no row either.

use crate::common::level_three::{INITIALIZE, estate, tool_text};
use intentsvcs::search::Unindexed;

#[test]
fn a_search_in_a_language_the_index_cannot_give_says_in_its_note_what_to_grep() {
  let dir = estate();
  let root = dir.path();
  std::fs::create_dir_all(root.join("web")).expect("mkdir web");
  std::fs::write(
    root.join("web/legacy.cbl"),
    "       IDENTIFICATION DIVISION.\n      * quokka\n",
  )
  .expect("write web/legacy.cbl");

  let (session, frames) = crate::common::mcp_session(
    root,
    Some(testkit::fixture_home()),
    &[
      INITIALIZE,
      r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"intent_search","arguments":{"query":"quokka","lang":"cobol"}}}"#,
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
    "an answer that can reach no cobol file is not whole: {answer}"
  );
  let cobol: Vec<Unindexed> = answer["index"]["unindexed"]
    .as_array()
    .expect("the unindexed list")
    .iter()
    .filter(|entry| entry["lang"] == "cobol")
    .map(|entry| serde_json::from_value(entry.clone()).expect("an unindexed entry"))
    .collect();
  assert!(!cobol.is_empty(), "an entry names cobol: {answer}");
  let note = answer["note"].as_str().unwrap_or_default();
  for entry in &cobol {
    assert!(
      note.contains(&entry.words()),
      "the note carries the words that the terminal prints, `{}`: {note:?}",
      entry.words()
    );
  }
}
