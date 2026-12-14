#!/usr/bin/env python3
"""
TIDESCRIPT SYNTAX CONFORMANCE RUNNER (M0.1)
===========================================

**ARCHIVED AT M2 — DO NOT RUN, DO NOT EXTEND.**

This file is kept as history only. The Rust test
`compiler/crates/tds-parser/tests/conformance.rs` runs the same corpus
against the real parser and asserts a specific diagnostic code for every
invalid case; see `tests/conformance/syntax/archive/README.md`.

CONVENTION
  valid_<name>.tds    MUST parse without a syntax error.
  invalid_<name>.tds  MUST be rejected with a syntax error.
  Every file's header comment states its expectation and the reason.
  A file whose name carries no valid_/invalid_ prefix is a runner error.

HONESTY RULES
  - This runner reports only what actually happened when executed.
  - A PASS means grammar-parse behavior only (accepted/rejected).
    It does NOT mean the program is type-correct or that it can run.

USAGE (historical — the paths below no longer resolve)
  python3 tests/conformance/syntax/archive/run_conformance.py   # from TIDESCRIPT/
"""

import glob
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
TDS_ROOT = os.path.dirname(os.path.dirname(os.path.dirname(HERE)))
sys.path.insert(0, os.path.join(TDS_ROOT, "tests", "grammar"))

from check_grammar import (  # noqa: E402
    Parser,
    TideScriptSyntaxError,
    tokenize,
)


def classify(path):
    name = os.path.basename(path)
    if name.startswith("valid_"):
        return "valid"
    if name.startswith("invalid_"):
        return "invalid"
    return "unknown"


def run():
    files = sorted(glob.glob(os.path.join(HERE, "*.tds")))
    if not files:
        print("NO CONFORMANCE FILES FOUND")
        return 1

    failures = 0
    counts = {"valid": 0, "invalid": 0}

    for path in files:
        kind = classify(path)
        rel = os.path.relpath(path, TDS_ROOT)
        if kind == "unknown":
            failures += 1
            print("  FAIL  %s  (file name must start with valid_ or invalid_)"
                  % rel)
            continue
        counts[kind] += 1

        with open(path, "r", encoding="utf-8") as fh:
            src = fh.read()

        try:
            Parser(tokenize(src)).parse_unit_file()
            parsed = True
            detail = ""
        except TideScriptSyntaxError as exc:
            parsed = False
            detail = str(exc)

        if kind == "valid" and parsed:
            print("  PASS  %s  (parses, as required)" % rel)
        elif kind == "invalid" and not parsed:
            print("  PASS  %s" % rel)
            print("        rejected: %s" % detail)
        else:
            failures += 1
            if kind == "valid":
                print("  FAIL  %s  (should parse but was rejected)" % rel)
                print("        %s" % detail)
            else:
                print("  FAIL  %s  (should be rejected but parsed)" % rel)

    total = len(files)
    print("\n%d/%d conformance checks passed "
          "(%d valid programs, %d invalid programs)."
          % (total - failures, total, counts["valid"], counts["invalid"]))
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(run())
