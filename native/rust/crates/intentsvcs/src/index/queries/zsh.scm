; Intent's symbol query for zsh (issue I8b20ee7, hv decision 222). A zsh script
; is shell to the index, and it parses with tree-sitter-zsh 0.64.3, which ships
; a highlight query and no tags query. This query names what shell.scm names,
; in the zsh grammar's own nodes, so a zsh script gives the rows that a bash
; script gives. The capture vocabulary is stated in rust.scm and read by
; `index::symbols` for every language. This file uses only these captures:
;   @definition.function  a function, in each of its forms
;   @definition.variable  a variable that the file binds, wherever it binds it
;   @reference.call       a command's name, as a call
;   @name                 the row's name
;   @ignore               a name that is never a row
; A capture whose name starts with `_` feeds a predicate and gives no row.

; ---- definitions

; `name() {`, `function name {`, `function name() {`, and the one-line
; `name() { cmd }` with no `;` before its brace.
(function_definition
  name: (word) @name) @definition.function

; **A VARIABLE IS NAMED WHEREVER THE SCRIPT BINDS IT** (issue I63d4837), as
; shell.scm says.

; `name=value` and `name+=value`, alone or with others on one line, and in
; `local`, `typeset`, `integer`, `float`, `export` and `readonly`.
(variable_assignment
  name: (variable_name) @name) @definition.variable

; `name[i]=value` defines the array.
(variable_assignment
  name: (subscript
    name: (variable_name) @name)) @definition.variable

; `local name`, `typeset -A name`, `export name` and `readonly name`, with no
; value. The zsh grammar gives each name as a word, as it gives each option,
; so a word that starts with `-` or `+` is an option and not a name.
(declaration_command
  argument: (word) @name @definition.variable
  (#not-match? @name "^[-+]"))

; The variable of a `for`, a short `for`, a `foreach` or a `select` loop.
[
  (for_statement
    variable: (simple_variable_name) @name)
  (terse_for_statement
    variable: (simple_variable_name) @name)
  (foreach_statement
    variable: (simple_variable_name) @name)
  (select_statement
    variable: (simple_variable_name) @name)
] @definition.variable

; Each plain name that `read`, `mapfile` or `readarray` is given. A name that
; an expansion gives is known only when the script runs. An option's value
; that looks like a name (`read -k count`) also gives a row.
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
; line`, `LC_ALL=C sort`), so it names no variable of the script.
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
