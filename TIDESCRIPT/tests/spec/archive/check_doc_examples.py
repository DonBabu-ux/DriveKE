#!/usr/bin/env python3
"""
TideScript — Documentation example checker (M0.6).

**ARCHIVED AT M2 — DO NOT RUN, DO NOT EXTEND.**

This file is kept as history only. The Rust test
`compiler/crates/tds-parser/tests/doc_examples.rs` does the same job against
the real parser; see `tests/spec/archive/README.md`.

WHAT THIS WAS
  A specification-review tool. It extracted every fenced ```tds block from the
  Markdown documents under TIDESCRIPT/, fed each one to the parser prototype
  from tests/grammar/check_grammar.py, and reported any block that the grammar
  rejects.

WHAT THIS WAS NOT
  * Not the TideScript compiler, and not a type checker.
  * Not a semantic check: a block that parses may still be type-incorrect.
  * A block marked `// EXPECT: PARSE FAILURE` is asserted to FAIL; every other
    block is asserted to PARSE.

USAGE (historical — the paths below no longer resolve)
  python3 tests/spec/archive/check_doc_examples.py        # from TIDESCRIPT/

Exit code 0 = every example behaves as its document claims; 1 = otherwise.
"""

import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(ROOT, "tests", "grammar"))

import check_grammar as proto  # noqa: E402

BLOCK_RE = re.compile(r"^```([A-Za-z0-9_+-]*)\s*$")
FAIL_MARK = "// EXPECT: PARSE FAILURE"
CONCEPTUAL_MARK = "// CONCEPTUAL"


def markdown_files():
    out = []
    for dirpath, dirnames, filenames in os.walk(ROOT):
        dirnames[:] = [d for d in dirnames if d not in (".git", "__pycache__")]
        for name in sorted(filenames):
            if name.endswith(".md"):
                out.append(os.path.join(dirpath, name))
    return sorted(out)


def extract_blocks(path):
    """Yield (start_line, code) for every fenced tds block."""
    with open(path, "r", encoding="utf-8") as fh:
        lines = fh.read().splitlines()
    i = 0
    while i < len(lines):
        m = BLOCK_RE.match(lines[i].strip())
        if not m:
            i += 1
            continue
        lang = m.group(1).lower()
        start = i + 1
        body = []
        i += 1
        while i < len(lines) and not lines[i].strip().startswith("```"):
            body.append(lines[i])
            i += 1
        if lang == "tds":
            yield start + 1, "\n".join(body)
        i += 1


def parse_error(source):
    """Return None if the source parses, else the error message."""
    try:
        parser = proto.Parser(proto.tokenize(source))
        parser.parse_unit_file()
        return None
    except proto.TideScriptSyntaxError as exc:
        return str(exc)
    except Exception as exc:  # pragma: no cover - prototype bug guard
        return "internal parser error: %r" % (exc,)


def contexts(source):
    """Wrapping contexts a documentation fragment may legitimately live in."""
    stripped = source.strip()
    if stripped.startswith("unit "):
        yield "program", source
        return
    yield "unit items", "unit doc.example;\n\n" + source
    indented = "\n".join(("    " + l) if l.strip() else l for l in source.splitlines())
    yield "function body", "unit doc.example;\n\nfn _example() -> Void do\n" + indented + "\nend"
    yield "expression", "unit doc.example;\n\nconst _value: Int64 := " + stripped + ";\n"


def check_block(source):
    """Return (ok, detail). ok may be None for a skipped conceptual block."""
    if CONCEPTUAL_MARK in source:
        return None, "skipped (conceptual prelude shape, not user-writable source)"
    if FAIL_MARK in source:
        err = parse_error(source)
        if err is None:
            return False, "expected a parse failure, but the block parses"
        return True, "rejected as documented"
    errors = []
    for label, wrapped in contexts(source):
        err = parse_error(wrapped)
        if err is None:
            return True, "parses (%s)" % label
        errors.append("%s: %s" % (label, err))
    return False, " | ".join(errors)


def main():
    files = markdown_files()
    total = 0
    skipped = 0
    failures = []

    for path in files:
        rel = os.path.relpath(path, ROOT)
        for line, code in extract_blocks(path):
            if not code.strip():
                continue
            total += 1
            ok, detail = check_block(code)
            if ok is None:
                skipped += 1
            elif not ok:
                failures.append((rel, line, detail))

    print("TideScript documentation example check")
    print(f"  documents scanned  : {len(files)}")
    print(f"  tds blocks checked : {total}")
    print(f"  skipped (conceptual): {skipped}")
    if failures:
        print(f"\nFAILED — {len(failures)} example(s) do not match the grammar:")
        for rel, line, detail in failures:
            print(f"  {rel}:{line}\n        {detail}")
        return 1
    print("\nAll examples behave as documented.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
