#!/usr/bin/env python3
"""
TIDESCRIPT GRAMMAR VALIDATION HARNESS (M0.1)
============================================

**ARCHIVED AT M2 — DO NOT RUN, DO NOT EXTEND.**

This file is kept as history only. The Rust parser in
`compiler/crates/tds-parser/` replaced it; see
`tests/grammar/archive/README.md` for the replacement map and
`specification/COMPILER_READINESS.md` §7.3 for the criterion that retired it.

WHAT THIS WAS
  A development tool that checked every file in examples/ against
  specification/GRAMMAR.ebnf, and checked that every file in
  tests/grammar/negative/ is REJECTED with a syntax error.

  It was a hand-written tokenizer + recursive-descent parser transcribed
  from GRAMMAR.ebnf. Where they disagree, the EBNF is normative and this
  script must be fixed.

WHAT THIS WAS NOT
  * Not the TideScript compiler. The compiler is Rust.
  * Not a type checker, interpreter, or executor. No program is run,
    no output is produced, no semantics are tested.

USAGE (historical — the paths below no longer resolve)
  python3 tests/grammar/archive/check_grammar.py   # from the TIDESCRIPT/ root
"""

import glob
import os
import sys

# ---------------------------------------------------------------------------
# Keyword registry (SYNTAX.md §2) — 33 active + 8 reserved
# ---------------------------------------------------------------------------
ACTIVE_KEYWORDS = {
    "unit", "bring", "const", "var", "fn", "do", "end", "give",
    "when", "otherwise", "loop", "while", "for", "each", "in", "stop", "next",
    "and", "or", "not", "true", "false", "none", "as",
    "record", "enum", "case", "type", "open",
    "security", "default", "allow", "deny", "unsafe",
    "managed", "shared", "defer", "arena", "mut",
    "effect", "foreign", "from",
}
RESERVED_KEYWORDS = {
    "match", "trait", "impl", "self",
    "capability",
}
KEYWORDS = ACTIVE_KEYWORDS | RESERVED_KEYWORDS

OPERATORS = [
    "..=", "..", "<<", ">>", "<=", ">=", "==", "!=", "->", ":=",
    "+=", "-=", "*=", "/=", "%=",
    ";", ",", "(", ")", "[", "]", ":", "=", "<", ">",
    "+", "-", "*", "/", "%", "&", "|", "^", ".", "?",
]
ASSIGN_OPS = {"=", "+=", "-=", "*=", "/=", "%="}
CMP_OPS = {"==", "!=", "<", "<=", ">", ">=", "in"}

KW, IDENT, INT, FLOAT, TEXT, CHAR, OP, EOF = (
    "KW", "IDENT", "INT", "FLOAT", "TEXT", "CHAR", "OP", "EOF")


class TideScriptSyntaxError(Exception):
    def __init__(self, msg, line, col):
        super().__init__("line %d, col %d: %s" % (line, col, msg))
        self.line, self.col = line, col


# ---------------------------------------------------------------------------
# Tokenizer
# ---------------------------------------------------------------------------

def _check_underscores(run, what, line, col):
    """L3: '_' must separate two digits of the run."""
    if run.startswith("_") or run.endswith("_") or "__" in run:
        raise TideScriptSyntaxError(
            "misplaced '_' in %s literal '%s'" % (what, run), line, col)


def tokenize(src):
    toks = []
    i, n = 0, len(src)
    line, col = 1, 1

    def err(msg):
        raise TideScriptSyntaxError(msg, line, col)

    def advance(k=1):
        nonlocal i, line, col
        for _ in range(k):
            if i < n and src[i] == "\n":
                line += 1
                col = 1
            else:
                col += 1
            i += 1

    def add(kind, value):
        toks.append((kind, value, line, col))

    # optional shebang
    if src.startswith("#!"):
        while i < n and src[i] != "\n":
            advance()

    while i < n:
        c = src[i]

        # whitespace
        if c in " \t\r\n":
            advance()
            continue

        # comments (L5, L6: block comments nest)
        if src.startswith("///", i):
            while i < n and src[i] != "\n":
                advance()
            continue
        if src.startswith("//", i):
            while i < n and src[i] != "\n":
                advance()
            continue
        if src.startswith("/*", i):
            depth = 0
            sl, sc = line, col
            while i < n:
                if src.startswith("/*", i):
                    depth += 1
                    advance(2)
                elif src.startswith("*/", i):
                    depth -= 1
                    advance(2)
                    if depth == 0:
                        break
                else:
                    advance()
            else:
                raise TideScriptSyntaxError("unterminated block comment", sl, sc)
            continue

        # numeric literals (L4: '.' continues a float only before a digit)
        if c.isdigit():
            sl, sc = line, col
            if src.startswith("0x", i) or src.startswith("0X", i):
                advance(2)
                j = i
                while j < n and (src[j] in "0123456789abcdefABCDEF_"):
                    j += 1
                run = src[i:j]
                if not run or not run[0].isalnum():
                    err("empty hexadecimal literal")
                _check_underscores(run, "hexadecimal", sl, sc)
                advance(j - i)
                add(INT, run)
                continue
            if src.startswith("0b", i) or src.startswith("0B", i):
                advance(2)
                j = i
                while j < n and src[j] in "01_":
                    j += 1
                run = src[i:j]
                if not run:
                    err("empty binary literal")
                _check_underscores(run, "binary", sl, sc)
                advance(j - i)
                add(INT, run)
                continue
            if src.startswith("0o", i) or src.startswith("0O", i):
                advance(2)
                j = i
                while j < n and src[j] in "01234567_":
                    j += 1
                run = src[i:j]
                if not run:
                    err("empty octal literal")
                _check_underscores(run, "octal", sl, sc)
                advance(j - i)
                add(INT, run)
                continue

            j = i
            while j < n and (src[j].isdigit() or src[j] == "_"):
                j += 1
            intpart = src[i:j]
            _check_underscores(intpart, "numeric", sl, sc)
            is_float = False
            # fraction
            if j < n and src[j] == "." and j + 1 < n and src[j + 1].isdigit():
                is_float = True
                j += 1
                k = j
                while k < n and (src[k].isdigit() or src[k] == "_"):
                    k += 1
                frac = src[j:k]
                _check_underscores(frac, "numeric", sl, sc)
                j = k
            # exponent
            if j < n and src[j] in "eE":
                k = j + 1
                if k < n and src[k] in "+-":
                    k += 1
                if k < n and src[k].isdigit():
                    is_float = True
                    while k < n and (src[k].isdigit() or src[k] == "_"):
                        k += 1
                    exp = src[j + 1:k].lstrip("+-")
                    _check_underscores(exp, "exponent", sl, sc)
                    j = k
            text = src[i:j]
            advance(j - i)
            add(FLOAT if is_float else INT, text)
            continue

        # text literal
        if c == '"':
            sl, sc = line, col
            advance()
            while True:
                if i >= n:
                    raise TideScriptSyntaxError("unterminated text literal", sl, sc)
                if src[i] == "\n":
                    raise TideScriptSyntaxError(
                        "raw newline in text literal (multiline text is "
                        "deferred, see SYNTAX.md §11 U9)", sl, sc)
                if src[i] == '"':
                    advance()
                    break
                if src[i] == "\\":
                    advance()
                    if i >= n:
                        raise TideScriptSyntaxError(
                            "unterminated escape", line, col)
                    e = src[i]
                    if e in 'ntr0\\"\'':
                        advance()
                    elif e == "u":
                        advance()  # 'u'
                        if i >= n or src[i] != "{":
                            err("expected '{' after \\u")
                        advance()
                        k = 0
                        while i < n and src[i] in "0123456789abcdefABCDEF":
                            k += 1
                            advance()
                        if not (1 <= k <= 6):
                            err("\\u{...} needs 1..6 hex digits")
                        if i >= n or src[i] != "}":
                            err("expected '}' to close \\u{...}")
                        advance()
                    else:
                        err("unknown escape '\\%s'" % e)
                else:
                    advance()
            add(TEXT, "")
            continue

        # char literal
        if c == "'":
            sl, sc = line, col
            advance()
            if i >= n:
                raise TideScriptSyntaxError("unterminated char literal", sl, sc)
            if src[i] == "\n":
                raise TideScriptSyntaxError("raw newline in char literal", sl, sc)
            if src[i] == "\\":
                advance()
                if i >= n:
                    raise TideScriptSyntaxError("unterminated escape", sl, sc)
                e = src[i]
                if e in 'ntr0\\"\'':
                    advance()
                elif e == "u":
                    advance()
                    if i >= n or src[i] != "{":
                        err("expected '{' after \\u")
                    advance()
                    k = 0
                    while i < n and src[i] in "0123456789abcdefABCDEF":
                        k += 1
                        advance()
                    if not (1 <= k <= 6):
                        err("\\u{...} needs 1..6 hex digits")
                    if i >= n or src[i] != "}":
                        err("expected '}' to close \\u{...}")
                    advance()
                else:
                    err("unknown escape '\\%s'" % e)
            else:
                advance()
            if i >= n or src[i] != "'":
                raise TideScriptSyntaxError(
                    "unterminated char literal", sl, sc)
            advance()
            add(CHAR, "")
            continue

        # identifiers / keywords (L2)
        if c.isalpha() or c == "_":
            j = i
            while j < n and (src[j].isalnum() or src[j] == "_"):
                j += 1
            word = src[i:j]
            advance(j - i)
            if word in KEYWORDS:
                add(KW, word)
            else:
                add(IDENT, word)
            continue

        # operators (L1: maximal munch)
        for op in OPERATORS:
            if src.startswith(op, i):
                add(OP, op)
                advance(len(op))
                break
        else:
            err("unexpected character %r" % c)

    toks.append((EOF, "", line, col))
    return toks


# ---------------------------------------------------------------------------
# Parser — direct transcription of GRAMMAR.ebnf productions
# ---------------------------------------------------------------------------

class Parser:
    def __init__(self, toks):
        self.toks = toks
        self.i = 0

    # -- token helpers ------------------------------------------------------
    def peek(self, k=0):
        j = min(self.i + k, len(self.toks) - 1)
        return self.toks[j]

    def kind(self, k=0):
        return self.peek(k)[0]

    def value(self, k=0):
        return self.peek(k)[1]

    def at_kw(self, word, k=0):
        t = self.peek(k)
        return t[0] == KW and t[1] == word

    def at_op(self, op, k=0):
        t = self.peek(k)
        return t[0] == OP and t[1] == op

    def err(self, msg):
        t = self.peek()
        raise TideScriptSyntaxError(
            "%s (found %s %r)" % (msg, t[0].lower(), t[1]), t[2], t[3])

    def accept_kw(self, word):
        if self.at_kw(word):
            self.i += 1
            return True
        return False

    def expect_kw(self, word):
        if not self.accept_kw(word):
            self.err("expected '%s'" % word)

    def accept_op(self, op):
        if self.at_op(op):
            self.i += 1
            return True
        return False

    def expect_op(self, op):
        if not self.accept_op(op):
            self.err("expected '%s'" % op)

    def expect_ident(self, what="identifier"):
        t = self.peek()
        if t[0] != IDENT:
            self.err("expected %s" % what)
        self.i += 1
        return t[1]

    def expect_eof(self):
        if self.peek()[0] != EOF:
            self.err("expected end of file")

    # -- 1. compilation unit ------------------------------------------------
    def parse_unit_file(self):
        self.expect_kw("unit")
        self.dotted_identifier()
        self.expect_op(";")
        while self.at_kw("bring"):
            self.import_decl()
        while self.kind() != EOF:
            self.top_decl()
        self.expect_eof()

    def dotted_identifier(self):
        self.expect_ident("unit path segment")
        while self.accept_op("."):
            self.expect_ident("unit path segment")

    def import_decl(self):
        self.expect_kw("bring")
        self.dotted_identifier()
        if self.accept_kw("as"):
            self.expect_ident("import alias")
        self.expect_op(";")

    # -- 2. top-level items -------------------------------------------------
    def top_decl(self):
        if self.accept_kw("open"):
            t = self.peek()
            if t[0] != KW or t[1] not in ("fn", "const", "var",
                                          "record", "enum", "type"):
                self.err("'open' must precede fn/const/var/record/enum/type")
            self.top_item()
            return
        self.top_item()

    def top_item(self):
        t = self.peek()
        if t[0] != KW:
            self.err("expected a declaration (fn/const/var/record/enum/"
                     "type/security)")
        w = t[1]
        if w == "fn" or w == "unsafe":
            self.fn_decl()
        elif w == "const":
            self.unit_binding("const")
        elif w == "var":
            self.unit_binding("var")
        elif w == "record":
            self.record_decl()
        elif w == "enum":
            self.enum_decl()
        elif w == "type":
            self.type_alias()
        elif w == "security":
            self.security_decl()
        elif w == "foreign":
            self.foreign_decl()
        else:
            self.err("expected a declaration (fn/const/var/record/enum/"
                     "type/security)")

    def unit_binding(self, kw):
        """D2: unit-level bindings MUST be annotated."""
        self.expect_kw(kw)
        self.expect_ident()
        self.expect_op(":")
        self.type_expr()
        self.expect_op(":=")
        self.expression()
        self.expect_op(";")

    def type_params(self):
        self.expect_op("[")
        self.expect_ident("type parameter")
        while self.accept_op(","):
            if self.at_op("]"):
                break
            self.expect_ident("type parameter")
        self.expect_op("]")

    def fn_decl(self):
        self.accept_kw("unsafe")   # D39: unsafe fn
        self.expect_kw("fn")
        self.expect_ident("function name")
        if self.at_op("["):
            self.type_params()
        self.param_clause()
        if self.accept_op("->"):
            self.type_expr()
        self.effect_list()
        self.fn_body()

    def effect_list(self):
        # D52: optional 'effect a.b, c.d' declaration list.
        if not self.at_kw("effect"):
            return
        self.i += 1
        self.effect_ref()
        while self.accept_op(","):
            self.effect_ref()

    def effect_ref(self):
        self.expect_ident("effect name")
        while self.accept_op("."):
            self.expect_ident("effect name")

    def foreign_decl(self):
        # D49: 'foreign fn name(params) [-> T] [from "lib"] ;'
        self.expect_kw("foreign")
        self.expect_kw("fn")
        self.expect_ident("foreign function name")
        self.param_clause()
        if self.accept_op("->"):
            self.type_expr()
        if self.accept_kw("from"):
            t = self.peek()
            if t[0] != TEXT:
                self.err("expected a string literal after 'from'")
            self.i += 1
        self.expect_op(";")

    def type_alias(self):
        # 'open' prefix (if any) is consumed by top_decl before dispatch
        self.expect_kw("type")
        self.expect_ident("type alias name")
        if self.at_op("["):
            self.type_params()
        self.expect_op("=")
        self.type_expr()
        self.expect_op(";")

    def param_clause(self):
        self.expect_op("(")
        if not self.at_op(")"):
            self.param()
            while self.accept_op(","):
                if self.at_op(")"):
                    break
                self.param()
        self.expect_op(")")

    def param(self):
        self.expect_ident("parameter name")
        self.expect_op(":")
        self.type_expr()

    def fn_body(self):
        self.expect_kw("do")
        self.statement_seq(stop={"end"})
        self.expect_kw("end")

    # -- 3./4. records and enums --------------------------------------------
    def record_decl(self):
        self.expect_kw("record")
        self.expect_ident("record name")
        if self.at_op("["):
            self.type_params()
        self.expect_kw("do")
        while True:
            if self.at_kw("const"):
                self.err("'const' is not permitted in a record body (D20): "
                         "a bare field is immutable, prefix 'var' to make "
                         "it mutable")
            if self.at_kw("var") or self.kind() == IDENT:
                self.field_decl()
            elif self.at_kw("fn") or self.at_kw("unsafe"):
                self.method_decl()
            else:
                break
        self.expect_kw("end")

    def field_decl(self):
        # D20: bare field = immutable; optional 'var' prefix = mutable.
        self.accept_kw("var")
        self.expect_ident("field name")
        self.expect_op(":")
        self.type_expr()
        if self.accept_op(":="):
            self.expression()
        self.expect_op(";")

    def method_decl(self):
        # methods carry no visibility prefix (SYNTAX.md §5.4)
        self.accept_kw("unsafe")   # D39: unsafe method
        self.expect_kw("fn")
        self.expect_ident("method name")
        if self.at_op("["):
            self.type_params()
        self.param_clause()
        if self.accept_op("->"):
            self.type_expr()
        self.fn_body()

    def enum_decl(self):
        self.expect_kw("enum")
        self.expect_ident("enum name")
        if self.at_op("["):
            self.type_params()
        self.expect_kw("do")
        while self.at_kw("case"):
            self.enum_variant()
        while self.at_kw("fn") or self.at_kw("unsafe"):
            self.method_decl()
        self.expect_kw("end")

    def enum_variant(self):
        self.expect_kw("case")
        self.expect_ident("variant name")
        if self.accept_op("("):
            self.named_payload()
            while self.accept_op(","):
                if self.at_op(")"):
                    break
                self.named_payload()
            self.expect_op(")")
        self.expect_op(";")

    def named_payload(self):
        self.expect_ident("payload field name")
        self.expect_op(":")
        self.type_expr()

    # -- 5. security declaration ---------------------------------------------
    def security_decl(self):
        self.expect_kw("security")
        self.expect_ident("security policy name")
        self.expect_kw("do")
        while not self.at_kw("end"):
            self.security_clause()
        self.expect_kw("end")

    def security_clause(self):
        if self.accept_kw("default"):
            if not (self.accept_kw("allow") or self.accept_kw("deny")):
                self.err("expected 'allow' or 'deny' after 'default'")
            self.expect_op(";")
            return
        if self.accept_kw("allow") or self.accept_kw("deny"):
            self.dotted_identifier()
            while self.kind() == IDENT:
                self.expect_ident("capability parameter name")
                self.literal()
            self.expect_op(";")
            return
        self.err("expected 'default', 'allow', 'deny' or 'end'")

    def literal(self):
        t = self.peek()
        if t[0] in (INT, FLOAT, TEXT, CHAR):
            self.i += 1
            return
        if t[0] == KW and t[1] in ("true", "false", "none"):
            self.i += 1
            return
        self.err("expected a literal (capability parameter values are "
                 "literals in M0.1)")

    # -- 6. statements --------------------------------------------------------
    def statement_seq(self, stop):
        while self.kind() != EOF:
            t = self.peek()
            if t[0] == KW and t[1] in stop:
                return
            self.statement(stop)

    def statement(self, stop=frozenset()):
        t = self.peek()
        if t[0] == KW:
            w = t[1]
            if w in ("var", "const"):
                return self.local_binding(w)
            if w == "give":
                self.i += 1
                if not self.at_op(";"):
                    self.expression()
                return self.expect_op(";")
            if w == "stop":
                self.i += 1
                return self.expect_op(";")
            if w == "next":
                self.i += 1
                return self.expect_op(";")
            if w == "when":
                return self.when_statement()
            if w == "while":
                self.i += 1
                self.expression()
                self.expect_kw("do")
                self.statement_seq({"end"})
                return self.expect_kw("end")
            if w == "loop":
                self.i += 1
                self.expect_kw("do")
                self.statement_seq({"end"})
                return self.expect_kw("end")
            if w == "for":
                self.i += 1
                self.expect_ident("loop variable")
                self.expect_kw("in")
                self.expression()
                self.expect_kw("do")
                self.statement_seq({"end"})
                return self.expect_kw("end")
            if w == "each":
                self.i += 1
                self.expect_ident("loop variable")
                self.expect_kw("in")
                self.expression()
                self.expect_kw("do")
                self.statement_seq({"end"})
                return self.expect_kw("end")
            if w == "do":
                self.i += 1
                self.statement_seq({"end"})
                return self.expect_kw("end")
            if w == "unsafe":
                self.i += 1
                self.expect_kw("do")
                self.statement_seq({"end"})
                return self.expect_kw("end")
            if w == "defer":
                self.i += 1
                self.expect_kw("do")
                self.statement_seq({"end"})
                return self.expect_kw("end")
            if w == "arena":
                self.i += 1
                self.expect_kw("do")
                self.statement_seq({"end"})
                return self.expect_kw("end")
        # expression statement or assignment (shared prefix, D1)
        e = self.expression()
        t = self.peek()
        if t[0] == OP and t[1] in ASSIGN_OPS:
            if not is_lvalue(e):
                self.err("left side of assignment must be a binding, "
                         "field or element access")
            self.i += 1
            self.expression()
            return self.expect_op(";")
        return self.expect_op(";")

    def local_binding(self, kw):
        self.expect_kw(kw)
        self.expect_ident("binding name")
        if self.accept_op(":"):
            self.type_expr()
        self.expect_op(":=")
        self.expression()
        self.expect_op(";")

    def when_statement(self):
        self.expect_kw("when")
        self.expression()
        self.expect_kw("do")
        self.statement_seq({"end", "otherwise"})
        if self.accept_kw("otherwise"):
            self.when_clause()
        self.expect_kw("end")

    def when_clause(self):
        if self.accept_kw("do"):
            self.statement_seq({"end", "otherwise"})
            return
        if self.accept_kw("when"):
            self.expression()
            self.expect_kw("do")
            self.statement_seq({"end", "otherwise"})
            if self.accept_kw("otherwise"):
                self.when_clause()
            return
        self.err("expected 'do' or 'when' after 'otherwise'")

    # -- 7. expressions --------------------------------------------------------
    def expression(self):
        return self.or_expr()

    def or_expr(self):
        e = self.and_expr()
        while self.accept_kw("or"):
            self.and_expr()
        return e

    def and_expr(self):
        e = self.comparison()
        while self.accept_kw("and"):
            self.comparison()
        return e

    def comparison(self):
        e = self.range_expr()
        t = self.peek()
        if t[0] == OP and t[1] in CMP_OPS - {"in"} or self.at_kw("in"):
            self.i += 1
            self.range_expr()
            t2 = self.peek()
            if (t2[0] == OP and t2[1] in CMP_OPS - {"in"}) or self.at_kw("in"):
                self.err("comparison operators are non-associative; "
                         "parenthesize (D4)")
        return e

    def range_expr(self):
        e = self.bit_or_expr()
        if self.at_op("..") or self.at_op("..="):
            self.i += 1
            self.bit_or_expr()
            if self.at_op("..") or self.at_op("..="):
                self.err("range operators are non-associative (D4)")
        return e

    def bit_or_expr(self):
        e = self.bit_xor_expr()
        while self.accept_op("|"):
            self.bit_xor_expr()
        return e

    def bit_xor_expr(self):
        e = self.bit_and_expr()
        while self.accept_op("^"):
            self.bit_and_expr()
        return e

    def bit_and_expr(self):
        e = self.shift_expr()
        while self.accept_op("&"):
            self.shift_expr()
        return e

    def shift_expr(self):
        e = self.additive()
        while self.at_op("<<") or self.at_op(">>"):
            self.i += 1
            self.additive()
        return e

    def additive(self):
        e = self.multiplicative()
        while self.at_op("+") or self.at_op("-"):
            self.i += 1
            self.multiplicative()
        return e

    def multiplicative(self):
        e = self.unary_expr()
        while self.at_op("*") or self.at_op("/") or self.at_op("%"):
            self.i += 1
            self.unary_expr()
        return e

    def unary_expr(self):
        if self.at_op("-") or self.at_kw("not"):
            self.i += 1
            self.unary_expr()
            return ("unary",)
        if self.at_op("&"):
            # D36: shared borrow '&e' / exclusive borrow '&mut e'
            self.i += 1
            self.accept_kw("mut")
            return ("borrow", self.postfix_expr())
        return self.cast_expr()

    def cast_expr(self):
        e = self.postfix_expr()
        while self.accept_kw("as"):
            self.type_expr()
        return e

    def postfix_expr(self):
        e = self.primary_expr()
        return self.postfix_ops(e)

    def postfix_ops(self, e):
        while True:
            if self.at_op("("):
                self.i += 1
                if not self.at_op(")"):
                    self.arg_list()
                self.expect_op(")")
                e = ("call", e)
            elif self.at_op("["):
                self.i += 1
                self.expression()
                while self.accept_op(","):
                    self.expression()
                self.expect_op("]")
                e = ("index", e)
            elif self.at_op("."):
                self.i += 1
                t = self.peek()
                if t[0] == IDENT or t[0] == INT:
                    self.i += 1
                    e = ("member", e)
                else:
                    self.err("expected member name or tuple index after '.'")
            elif self.at_op("?"):
                self.i += 1
                e = ("propagate", e)
            else:
                return e

    def arg_list(self):
        self.argument()
        while self.accept_op(","):
            if self.at_op(")"):
                break
            self.argument()

    def argument(self):
        # labeled argument: IDENT ':' expression
        if self.kind() == IDENT and self.at_op(":", 1):
            self.i += 2
        self.expression()

    def primary_expr(self):
        t = self.peek()
        if t[0] == IDENT:
            self.i += 1
            return ("ident", t[1])
        if t[0] in (INT, FLOAT, TEXT, CHAR):
            self.i += 1
            return ("literal",)
        if t[0] == KW and t[1] in ("true", "false", "none"):
            self.i += 1
            return ("literal",)
        if t[0] == OP and t[1] == "(":
            return self.paren_or_tuple()
        if t[0] == OP and t[1] == "[":
            return self.array_literal()
        if t[0] == KW and t[1] == "fn":
            return self.fn_literal()
        if t[0] == KW and t[1] == "when":
            return self.when_expr()
        if t[0] == KW and t[1] in ("managed", "shared"):
            # D33: allocation tier prefix — 'managed T(...)' / 'shared T(...)'
            self.i += 1
            name = self.expect_ident("allocation target")
            return ("alloc", self.postfix_ops(("ident", name)))
        self.err("expected an expression")

    def when_expr(self):
        # D31 (M0.2): `when` as a conditional expression — `otherwise`
        # is mandatory, branches are single expressions, one `end`.
        self.expect_kw("when")
        self.expression()
        self.expect_kw("do")
        self.expression()
        self.expect_kw("otherwise")
        self.when_expr_tail()
        self.expect_kw("end")
        return ("when_expr",)

    def when_expr_tail(self):
        if self.accept_kw("do"):
            self.expression()
            return
        if self.accept_kw("when"):
            self.expression()
            self.expect_kw("do")
            self.expression()
            if self.accept_kw("otherwise"):
                self.when_expr_tail()
            return
        self.err("expected 'do' or 'when' after 'otherwise'")

    def array_literal(self):
        # D22: '[' elements ']' — elements may be empty.
        self.expect_op("[")
        if not self.at_op("]"):
            self.expression()
            while self.accept_op(","):
                if self.at_op("]"):
                    break
                self.expression()
        self.expect_op("]")
        return ("array",)

    def paren_or_tuple(self):
        self.expect_op("(")
        if self.accept_op(")"):
            return ("unit",)
        self.expression()
        if self.accept_op(","):
            # tuple: at least one more element
            if not self.at_op(")"):
                self.expression()
            while self.accept_op(","):
                if self.at_op(")"):
                    break
                self.expression()
            self.expect_op(")")
            return ("tuple",)
        self.expect_op(")")
        return ("paren",)

    def fn_literal(self):
        self.expect_kw("fn")
        self.param_clause()
        if self.accept_op("->"):
            self.type_expr()
        self.effect_list()
        self.fn_body()
        return ("fn_literal",)

    # -- 8. type expressions ---------------------------------------------------
    def type_expr(self):
        t = self.peek()
        if t[0] == KW and t[1] == "fn":
            self.fn_type()
            return
        if t[0] == OP and t[1] == "(":
            self.tuple_or_paren_type()
            return
        self.type_name()

    def type_name(self):
        self.expect_ident("type name")
        while self.accept_op("."):
            self.expect_ident("type name")
        if self.at_op("["):
            self.type_args()

    def type_args(self):
        self.expect_op("[")
        self.type_expr()
        while self.accept_op(","):
            if self.at_op("]"):
                break
            self.type_expr()
        self.expect_op("]")

    def tuple_or_paren_type(self):
        self.expect_op("(")
        if self.at_op(")"):
            self.err("'()' is not a type; the unit type is spelled 'Void'")
        self.type_expr()
        if self.accept_op(","):
            if not self.at_op(")"):
                self.type_expr()
            while self.accept_op(","):
                if self.at_op(")"):
                    break
                self.type_expr()
            self.expect_op(")")
            return
        self.expect_op(")")

    def fn_type(self):
        self.expect_kw("fn")
        self.expect_op("(")
        if not self.at_op(")"):
            self.type_expr()
            while self.accept_op(","):
                if self.at_op(")"):
                    break
                self.type_expr()
        self.expect_op(")")
        if self.accept_op("->"):
            self.type_expr()


def is_lvalue(node):
    """D1: lvalue = identifier { '.' (ident|index) | '[' expr ']' }."""
    if not node:
        return False
    kind = node[0]
    if kind == "ident":
        return True
    if kind in ("member", "index"):
        return is_lvalue(node[1])
    return False


# ---------------------------------------------------------------------------
# Runner
# ---------------------------------------------------------------------------

def parse_file(path):
    with open(path, "r", encoding="utf-8") as fh:
        src = fh.read()
    parser = Parser(tokenize(src))
    parser.parse_unit_file()


def main():
    here = os.path.dirname(os.path.abspath(__file__))
    tds_root = os.path.dirname(os.path.dirname(here))
    examples = sorted(glob.glob(os.path.join(tds_root, "examples", "*.tds")))
    negatives = sorted(glob.glob(os.path.join(here, "negative", "*.tds")))

    failures = 0

    print("Positive examples (must parse):")
    for path in examples:
        rel = os.path.relpath(path, tds_root)
        try:
            parse_file(path)
            print("  PASS  %s" % rel)
        except TideScriptSyntaxError as e:
            failures += 1
            print("  FAIL  %s\n        %s" % (rel, e))

    print("Negative examples (must be rejected):")
    for path in negatives:
        rel = os.path.relpath(path, tds_root)
        try:
            parse_file(path)
            failures += 1
            print("  FAIL  %s  (accepted, but should be rejected)" % rel)
        except TideScriptSyntaxError as e:
            print("  PASS  %s\n        rejected: %s" % (rel, e))

    total = len(examples) + len(negatives)
    print("\n%d/%d checks passed." % (total - failures, total))
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
