/**
 * @file Tree-sitter grammar for the nami declarative configuration language
 * @author Shio Labs
 * @license MIT
 */

/// <reference types="tree-sitter-cli/dsl" />
// @ts-check

module.exports = grammar({
  name: 'nami',

  extras: $ => [
    /[ \t\r]/,
    $.comment,
  ],

  externals: $ => [
    $._multiline_raw_start,
    $._multiline_raw_content,
    $._multiline_raw_end,
  ],

  conflicts: $ => [
    [$.test_statement, $._keyword_name],
    [$.on_block, $._keyword_name],
    // name value value: a block's arguments when a { follows.
    [$.block_statement, $._property_value],
  ],

  rules: {
    source_file: $ => seq(
      repeat($._newline),
      repeat(seq(
        $._top_level_item,
        repeat1($._newline),
      )),
      optional($._top_level_item),
    ),

    _top_level_item: $ => choice(
      $.import_statement,
      $.block,
      $.part,
      $.test_statement,
    ),

    _newline: _ => /\n/,

    // Comments start with // (not inside words like https://).
    comment: _ => token(seq('//', /[^\n]*/)),

    // from <source> import <item>
    // from <source> import { <item>... }
    import_statement: $ => seq(
      'from',
      field('source', $.import_source),
      'import',
      choice(
        $.import_item,
        $.import_list,
      ),
    ),

    import_source: $ => $.word,

    import_list: $ => seq(
      '{',
      repeat($._newline),
      repeat(seq(
        $.import_item,
        repeat1($._newline),
      )),
      optional($.import_item),
      '}',
    ),

    import_item: $ => seq(
      field('name', $._name),
      optional(seq(
        'as',
        field('alias', $._name),
      )),
    ),

    // Top-level block: system laptop { ... }
    block: $ => seq(
      field('kind', $.block_kind),
      optional(field('name', $._name)),
      field('body', $.body),
    ),

    // part meter name percent { ... }: a component's own element, and what it's given.
    part: $ => seq(
      'part',
      field('name', $._name),
      repeat(field('argument', $._name)),
      field('body', $.body),
    ),

    block_kind: _ => choice(
      'system',
      'user',
      'package',
      'setup',
      'project',
      'service',
      'component',
      'style',
      'design',
      'plugin',
      'theme',
      'agents',
    ),

    // test "name" { ... }  or  test `cmd` "regex"
    test_statement: $ => seq(
      'test',
      field('name', $._text),
      choice(
        field('expect', $._text),
        field('body', $.body),
      ),
    ),

    // on <condition> { ... }
    on_block: $ => seq(
      'on',
      field('condition', $.on_condition),
      field('body', $.body),
    ),

    on_condition: $ => choice(
      seq('host', field('host', $._name)),
      seq(
        field('system', choice('macos', 'linux')),
        optional(field('processor', choice('arm', 'x86'))),
      ),
      field('processor', choice('arm', 'x86')),
    ),

    body: $ => seq(
      '{',
      repeat($._newline),
      repeat(seq(
        $._body_item,
        repeat1($._newline),
      )),
      optional($._body_item),
      '}',
    ),

    _body_item: $ => choice(
      $.on_block,
      $.test_statement,
      $.block_statement,
      $.property_statement,
      $.bare_statement,
    ),

    // name [arg...] { ... }: rates fetch.json "https://..." { ... }
    block_statement: $ => seq(
      field('name', $._name),
      repeat(field('argument', $._simple_value)),
      field('body', $.body),
    ),

    // name value...: two in most files, and a component's calls have any number.
    property_statement: $ => seq(
      field('name', $._name),
      field('value', $._property_value),
      repeat(field('extra_value', $._property_value)),
    ),

    // name (set member)
    bare_statement: $ => field('name', $._name),

    _property_value: $ => choice(
      $.tagged_string,
      $._simple_value,
      $.list,
    ),

    _value: $ => choice(
      $._property_value,
      $.body,
    ),

    _simple_value: $ => choice(
      $._text,
      $.boolean,
      $.null,
      $.number,
      $.word,
      alias($._keyword_name, $.word),
    ),

    // secret "..." or gvariant "..."
    tagged_string: $ => prec(2, seq(
      field('tag', choice('secret', 'gvariant')),
      field('value', $._text),
    )),

    list: $ => seq(
      '[',
      repeat(choice(
        $._value,
        $._newline,
      )),
      ']',
    ),

    _name: $ => choice(
      $.word,
      alias($._keyword_name, $.word),
      $.string,
    ),

    _keyword_name: _ => choice(
      'test',
      'on',
      'from',
      'import',
      'as',
      'host',
      'macos',
      'linux',
      'arm',
      'x86',
      'secret',
      'gvariant',
      'system',
      'user',
      'package',
      'setup',
      'project',
      'service',
      'component',
      'style',
      'design',
      'part',
      'plugin',
      'theme',
      'agents',
    ),

    _text: $ => choice(
      $.string,
      $.raw_string,
      $.multiline_raw_string,
    ),

    boolean: _ => choice('true', 'false'),
    null: _ => 'none',

    number: _ => token(/-?\d[\w.:-]*/),

    // Double-quoted string with escapes and {placeholder} support.
    string: $ => seq(
      '"',
      repeat(choice(
        $.escape_sequence,
        $.escaped_placeholder,
        $.placeholder,
        token.immediate(/\$\{/),
        $._string_content,
        '$',
        '{',
      )),
      '"',
    ),

    escape_sequence: _ => token.immediate(seq(
      '\\',
      choice(
        /[nte"\\]/,
        /u\{[0-9a-fA-F]+\}/,
      ),
    )),

    _string_content: _ => token.immediate(/[^"\\{$\n]+/),

    // Single-line raw backtick string with {placeholder} support (no backslash escapes).
    raw_string: $ => seq(
      '`',
      repeat(choice(
        $.escaped_placeholder,
        $.placeholder,
        token.immediate(/\$\{/),
        $._raw_string_content,
        '$',
        '{',
      )),
      '`',
    ),

    _raw_string_content: _ => token.immediate(/[^`{$\n]+/),

    // Multi-line raw backtick string handled by src/scanner.c.
    multiline_raw_string: $ => seq(
      $._multiline_raw_start,
      repeat(choice(
        $.escaped_placeholder,
        $.placeholder,
        $._multiline_raw_content,
        '{',
      )),
      $._multiline_raw_end,
    ),

    escaped_placeholder: _ => token.immediate(/\{\{[a-z][a-z0-9._-]*\}\}/),
    placeholder: _ => token.immediate(/\{[a-z][a-z0-9._-]*\}/),

    // Bare word: run of characters without whitespace, { } [ ] " or `.
    // Cannot start with // (which starts a comment), while allowing https:// inside and bare /.
    word: _ => prec(-1, token(/(([^\s{}\[\]"`\/]|\/[^\s{}\[\]"`\/])[^\s{}\[\]"`]*|\/)/)),
  },
});
