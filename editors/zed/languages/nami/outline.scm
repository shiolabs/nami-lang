(block
  kind: (block_kind) @name
  name: (_)? @name) @item

(on_block
  "on" @context
  condition: (on_condition) @name) @item

(block_statement
  name: (_) @name
  argument: (_)? @context.extra) @item

(test_statement
  "test" @context
  name: (_) @name) @item
