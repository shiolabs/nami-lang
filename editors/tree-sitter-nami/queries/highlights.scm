; Comments
(comment) @comment

; Imports
[
  "from"
  "import"
  "as"
] @keyword

(import_source) @type

; Top-level blocks
(block_kind) @keyword
(block
  name: (_) @type)

; A component's parts
(part
  "part" @keyword
  name: (_) @type)
(part
  argument: (_) @variable.parameter)

; Conditions
(on_block
  "on" @keyword)

(on_condition
  "host" @keyword)

(on_condition
  host: (_) @type)

(on_condition
  system: _ @constant.builtin)

(on_condition
  processor: _ @constant.builtin)

; Tests
(test_statement
  "test" @keyword)

; Tagged strings
(tagged_string
  tag: _ @keyword)

; Block statements & properties
(block_statement
  name: (_) @function)

(property_statement
  name: (_) @property)

; Literals
(boolean) @boolean
(null) @constant.builtin
(number) @number

; Strings & placeholders
(string) @string
(raw_string) @string
(multiline_raw_string) @string
(escape_sequence) @string.escape
(escaped_placeholder) @string.escape
(placeholder) @embedded

; Punctuation
[
  "{"
  "}"
  "["
  "]"
] @punctuation.bracket
