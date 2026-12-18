//! Issue I2fa6b47: **A LANGUAGE THAT NO PACK READS IS NAMED, AND ITS FILES ARE
//! LISTED.**
//!
//! The index gave a file a language only where a pack reads it, so a php file
//! was code with no language, and `intent index status` did not list it. The
//! roster now names such a language, and the reconcile gives each of its files
//! the reason `no-grammar`, so the status lists them.
//!
//! The rule of who joins is the second half: an `.eex` template has a name of
//! its own, a `.heex` template stays elixir, and a `.scm` file, which is both
//! Scheme and a tree-sitter query, has no language.
//!
//! **RED ON THE BASE, 4c9612747f9f**: the status lists no php and no eex file.

use crate::common::{Fixture, git_init_at};

#[test]
fn a_language_with_no_pack_is_named_and_its_files_are_listed() {
  let fx = Fixture::new();
  git_init_at(fx.root());
  fx.write_file(".gitignore", "intent/.cache/\n");
  fx.write_file("src/lib.rs", "pub fn kept() {}\n");
  fx.write_file("web/index.php", "<?php\nfunction quokka() {}\n");
  fx.write_file("priv/notes.md.eex", "# <%= @title %>\n");
  fx.write_file("lib/page.heex", "<p>{@title}</p>\n");
  fx.write_file(
    "queries/tags.scm",
    "(function_item name: (identifier) @name) @definition.function\n",
  );
  let mut f = fx.facade_on_disk();
  let status = f.index_rebuild().expect("rebuild");
  let listed = |lang: &str, reason: &str| -> Vec<String> {
    status
      .unindexed
      .get(lang)
      .and_then(|by_reason| by_reason.get(reason))
      .map(|files| files.paths.clone())
      .unwrap_or_default()
  };

  assert_eq!(
    listed("php", "no-grammar"),
    ["web/index.php"],
    "a php file is named, and the index reads none of it: {:?}",
    status.unindexed
  );
  assert_eq!(
    listed("eex", "no-grammar"),
    ["priv/notes.md.eex"],
    "an EEx template has a name of its own, and no parse: {:?}",
    status.unindexed
  );
  // The fixture declares rust only, so a file that is elixir to the index is
  // listed as not declared.
  assert_eq!(
    listed("elixir", "not-declared"),
    ["lib/page.heex"],
    "a .heex file stays in the elixir row: {:?}",
    status.unindexed
  );
  assert!(
    status
      .unindexed
      .values()
      .flat_map(|by_reason| by_reason.values())
      .all(|files| files.paths.iter().all(|path| !path.ends_with(".scm"))),
    "a .scm file has no language, so no list names it: {:?}",
    status.unindexed
  );
}
