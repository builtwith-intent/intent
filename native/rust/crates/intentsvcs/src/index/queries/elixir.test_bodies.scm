; The body of each test in an Elixir file (issue Ie26c9c3): the block of a `test`
; or a `property` call, in either of Elixir's two forms, `do ... end` and
; `do: ...`. A critic rule with `critic_scope: test-body` reads the lines of these
; bodies, and every line of a file that does not parse whole.
;
; A `setup`, a `describe` and a `defp` are not test bodies. A test inside a
; `describe` or a `for` is one, because a query finds a call at any depth.

(call
  target: (identifier) @name
  (do_block) @body
  (#any-of? @name "test" "property"))

(call
  target: (identifier) @name
  (arguments
    (keywords
      (pair
        key: (keyword) @key
        value: (_) @body)))
  (#any-of? @name "test" "property")
  (#match? @key "^do:"))
