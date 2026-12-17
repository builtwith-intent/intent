; Intent's symbol query for shell (ST4ef9a52, WP 3397c337). tree-sitter-bash
; 0.25.1 ships a highlight query and no tags query, and hv ruled on 2026-12-08
; (design.md, decision (a), choice a1) that Intent writes this one, as it does
; for Rust and Elixir. The capture vocabulary is stated in rust.scm and read by
; `index::symbols` for every language. This file uses only these captures:
;   @definition.function  a function, in each of its three forms
;   @definition.variable  a variable that the file binds, wherever it binds it
;   @reference.call       a command's name, as a call
;   @name                 the row's name
;   @ignore               a name that is never a row
; A capture whose name starts with `_` feeds a predicate and gives no row.
; A bats file reaches this query with each `@test "..."` header masked to
; spaces, so the body of each test is a brace group of plain bash.
; A zsh script parses with the zsh grammar and reads with zsh.scm (hv decision
; 222, issue I8b20ee7), so this query reads bash, sh and bats.

; ---- definitions

; `name() {`, `function name {` and `function name() {`.
(function_definition
  name: (word) @name) @definition.function

; **A VARIABLE IS NAMED WHEREVER THE FILE BINDS IT** (issue I63d4837): in a
; function body, a loop, a conditional or a subshell, as at the top level. A
; name that only a function binds has no other definition, so a query that
; read the top level alone answered 0 hits for it with `complete: true`.

; `name=value` and `name+=value`, alone or with others on one line, and in
; `local`, `declare`, `typeset`, `export` and `readonly`.
(variable_assignment
  name: (variable_name) @name) @definition.variable

; `name[i]=value` defines the array.
(variable_assignment
  name: (subscript
    name: (variable_name) @name)) @definition.variable

; `local name`, `declare -A name`, `export name` and `readonly name`, with no
; value.
(declaration_command
  (variable_name) @name @definition.variable)

; The variable of a `for` or a `select` loop.
(for_statement
  variable: (variable_name) @name) @definition.variable

; Each plain name that `read`, `mapfile` or `readarray` is given. A name that
; an expansion gives is known only when the script runs. An option's value
; that looks like a name (`read -p Prompt`) also gives a row.
(command
  name: (command_name
    (word) @_command)
  argument: (word) @name @definition.variable
  (#any-of? @_command "read" "mapfile" "readarray")
  (#match? @name "^[A-Za-z_][A-Za-z0-9_]*$"))

; The name after `printf -v`.
(command
  name: (command_name
    (word) @_command)
  argument: (word) @_flag
  .
  argument: (word) @name @definition.variable
  (#eq? @_command "printf")
  (#eq? @_flag "-v")
  (#match? @name "^[A-Za-z_][A-Za-z0-9_]*$"))

; The name that `getopts` sets, after its option string.
(command
  name: (command_name
    (word) @_command)
  .
  argument: (_)
  .
  argument: (word) @name @definition.variable
  (#eq? @_command "getopts")
  (#match? @name "^[A-Za-z_][A-Za-z0-9_]*$"))

; A prefix assignment sets the environment of one command (`IFS= read -r
; line`, `LC_ALL=C sort`), so it names no variable of the file.
(command
  (variable_assignment
    name: [
      (variable_name) @ignore
      (subscript
        name: (variable_name) @ignore)
    ]))

; ---- references

; Each command, by the name that runs it: a function of this file or another,
; a builtin, or a program. A name that a variable gives (`$cmd args`) is not a
; word, so it is not a row.
(command
  name: (command_name
    (word) @name)) @reference.call
