#include "tree_sitter/parser.h"
#include <stdbool.h>
#include <stdint.h>

enum TokenType {
  MULTILINE_RAW_START,
  MULTILINE_RAW_CONTENT,
  MULTILINE_RAW_END,
};

void *tree_sitter_nami_external_scanner_create(void) { return NULL; }
void tree_sitter_nami_external_scanner_destroy(void *payload) { (void)payload; }
unsigned tree_sitter_nami_external_scanner_serialize(void *payload, char *buffer) {
  (void)payload;
  (void)buffer;
  return 0;
}
void tree_sitter_nami_external_scanner_deserialize(void *payload, const char *buffer, unsigned length) {
  (void)payload;
  (void)buffer;
  (void)length;
}

static bool is_horiz_space(int32_t c) {
  return c == ' ' || c == '\t';
}

// Checks whether the rest of the current line is `<horiz-space>*`<horiz-space>*(\r?\n|EOF)`.
// Sets *consumed to true if any non-EOF character was advanced.
static bool scan_closing_line_ahead(TSLexer *lexer, bool *consumed) {
  while (is_horiz_space(lexer->lookahead)) {
    lexer->advance(lexer, false);
    *consumed = true;
  }
  if (lexer->lookahead != '`') {
    return false;
  }
  lexer->advance(lexer, false);
  *consumed = true;
  while (is_horiz_space(lexer->lookahead)) {
    lexer->advance(lexer, false);
    *consumed = true;
  }
  return lexer->lookahead == '\n' || lexer->lookahead == '\r' || lexer->eof(lexer);
}

bool tree_sitter_nami_external_scanner_scan(void *payload, TSLexer *lexer, const bool *valid_symbols) {
  (void)payload;

  // Bail out during error recovery when all external tokens are valid at once.
  if (valid_symbols[MULTILINE_RAW_START] && valid_symbols[MULTILINE_RAW_CONTENT] && valid_symbols[MULTILINE_RAW_END]) {
    return false;
  }

  // Opening backtick at the end of a line: `<horiz-space>*\r?\n
  if (valid_symbols[MULTILINE_RAW_START]) {
    while (is_horiz_space(lexer->lookahead)) {
      lexer->advance(lexer, true);
    }
    if (lexer->lookahead == '`') {
      lexer->advance(lexer, false);
      while (is_horiz_space(lexer->lookahead)) {
        lexer->advance(lexer, false);
      }
      if (lexer->lookahead == '\n') {
        lexer->advance(lexer, false);
        lexer->result_symbol = MULTILINE_RAW_START;
        lexer->mark_end(lexer);
        return true;
      }
      if (lexer->lookahead == '\r') {
        lexer->advance(lexer, false);
        if (lexer->lookahead == '\n') {
          lexer->advance(lexer, false);
        }
        lexer->result_symbol = MULTILINE_RAW_START;
        lexer->mark_end(lexer);
        return true;
      }
      return false;
    }
  }

  // Closing backtick on a line of its own: <horiz-space>*`<horiz-space>*(\r?\n|EOF)
  // Check this before content when starting at column 0.
  bool has_content = false;
  if (valid_symbols[MULTILINE_RAW_END] && lexer->get_column(lexer) == 0) {
    bool consumed = false;
    lexer->mark_end(lexer);
    if (scan_closing_line_ahead(lexer, &consumed)) {
      lexer->mark_end(lexer);
      lexer->result_symbol = MULTILINE_RAW_END;
      return true;
    }
    if (!valid_symbols[MULTILINE_RAW_CONTENT]) {
      return false;
    }
    if (consumed) {
      has_content = true;
      lexer->mark_end(lexer);
    }
    if (lexer->lookahead == '{') {
      if (has_content) {
        lexer->result_symbol = MULTILINE_RAW_CONTENT;
        return true;
      }
      return false;
    }
    if (!lexer->eof(lexer)) {
      if (lexer->lookahead == '$') {
        has_content = true;
        lexer->advance(lexer, false);
        if (lexer->lookahead == '{') {
          lexer->advance(lexer, false);
        }
        lexer->mark_end(lexer);
      } else {
        has_content = true;
        lexer->advance(lexer, false);
        lexer->mark_end(lexer);
      }
    }
  }

  // Content inside a multi-line raw string. Stop before '{' (placeholders)
  // or before a closing backtick line.
  if (valid_symbols[MULTILINE_RAW_CONTENT]) {
    while (!lexer->eof(lexer)) {
      if (lexer->get_column(lexer) == 0) {
        lexer->mark_end(lexer);
        bool consumed = false;
        if (scan_closing_line_ahead(lexer, &consumed)) {
          if (has_content) {
            lexer->result_symbol = MULTILINE_RAW_CONTENT;
            return true;
          }
          return false;
        }
        if (consumed) {
          has_content = true;
          lexer->mark_end(lexer);
        }
        if (lexer->lookahead == '{') {
          if (has_content) {
            lexer->result_symbol = MULTILINE_RAW_CONTENT;
            return true;
          }
          return false;
        }
        if (lexer->eof(lexer)) {
          break;
        }
        // Always advance at least one character if we did not hit closing line or '{'.
      }

      if (lexer->lookahead == '{') {
        if (has_content) {
          lexer->mark_end(lexer);
          lexer->result_symbol = MULTILINE_RAW_CONTENT;
          return true;
        }
        return false;
      }

      if (lexer->lookahead == '$') {
        has_content = true;
        lexer->advance(lexer, false);
        if (lexer->lookahead == '{') {
          lexer->advance(lexer, false);
        }
        lexer->mark_end(lexer);
        continue;
      }

      has_content = true;
      lexer->advance(lexer, false);
      lexer->mark_end(lexer);
    }

    if (has_content) {
      lexer->result_symbol = MULTILINE_RAW_CONTENT;
      return true;
    }
  }

  return false;
}
