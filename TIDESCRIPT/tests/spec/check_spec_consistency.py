#!/usr/bin/env python3
"""
TideScript — Specification consistency checker.

This is a **design-verification tool**, not compiler code. It checks that the
specification set under TIDESCRIPT/ is internally consistent:

  1. Decision IDs  — every D<n> mentioned anywhere is defined exactly once in
                     the master decision log (specification/SYNTAX.md).
  2. Question IDs  — every U<n> mentioned anywhere is defined exactly once in
                     the open-questions table (specification/SYNTAX.md).
  3. Diagnostics   — every TDS-<family><nnnn> code mentioned anywhere is
                     defined in its family catalog, each catalog has no
                     duplicate codes, and each family is contiguous from 0001.
  4. Links         — every relative Markdown link inside TIDESCRIPT/ resolves
                     to a file that exists.
  5. Keywords      — the keyword registry in specification/SYNTAX.md matches
                     the frozen Rust registry (compiler/crates/tds-lexer/
                     src/keyword.rs), and the declared
                     "Count: N active keywords, M reserved" line is correct.

Exit code 0 = all checks passed; 1 = at least one check failed.

Run from TIDESCRIPT/:  python3 tests/spec/check_spec_consistency.py
"""

import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SPEC_DIR = os.path.join(ROOT, "specification")
SYNTAX = os.path.join(SPEC_DIR, "SYNTAX.md")
KEYWORD_REGISTRY = os.path.join(
    ROOT, "compiler", "crates", "tds-lexer", "src", "keyword.rs"
)

# Which file defines which diagnostic family.
CATALOGS = {
    "L": "SYNTAX.md",
    "P": "SYNTAX.md",
    "T": "TYPE_SYSTEM.md",
    "B": "MEMORY_MODEL.md",
    "S": "SECURITY_MODEL.md",
    "R": "EXECUTION_MODEL.md",
}

failures = []


def fail(check, message):
    failures.append((check, message))


def read(path):
    with open(path, "r", encoding="utf-8") as fh:
        return fh.read()


def markdown_files():
    out = []
    for dirpath, dirnames, filenames in os.walk(ROOT):
        dirnames[:] = [d for d in dirnames if d not in (".git", "__pycache__")]
        for name in sorted(filenames):
            if name.endswith(".md"):
                out.append(os.path.join(dirpath, name))
    return sorted(out)


def rel(path):
    return os.path.relpath(path, ROOT)


# --------------------------------------------------------------------------
# 1 + 2: decision and question identifiers
# --------------------------------------------------------------------------
def table_rows(text):
    """Yield the cells of Markdown table rows (a row starts with '|')."""
    for line in text.splitlines():
        stripped = line.strip()
        if stripped.startswith("|") and stripped.endswith("|"):
            cells = stripped.split("|")[1:-1]
            yield [c.strip() for c in cells]


def check_identifiers(files):
    syntax = read(SYNTAX)

    defined_d = []
    defined_u = []
    for cells in table_rows(syntax):
        if not cells:
            continue
        first = cells[0]
        m = re.fullmatch(r"D(\d+)", first)
        if m:
            defined_d.append((int(m.group(1)), first))
            continue
        m = re.fullmatch(r"U(\d+)", first)
        if m:
            defined_u.append((int(m.group(1)), first))

    dup_d = sorted({n for n, _ in defined_d if [x for x, _ in defined_d].count(n) > 1})
    dup_u = sorted({n for n, _ in defined_u if [x for x, _ in defined_u].count(n) > 1})
    for n in dup_d:
        fail("decisions", f"D{n} is defined more than once in the master decision log")
    for n in dup_u:
        fail("questions", f"U{n} is defined more than once in the open-questions table")

    known_d = {n for n, _ in defined_d}
    known_u = {n for n, _ in defined_u}

    for path in files:
        text = read(path)
        for m in re.finditer(r"\bD(\d+)\b", text):
            n = int(m.group(1))
            if n not in known_d:
                line = text[: m.start()].count("\n") + 1
                fail("decisions", f"{rel(path)}:{line} references D{n}, which is not in the decision log")
        for m in re.finditer(r"\bU(\d+)\b", text):
            n = int(m.group(1))
            if n not in known_u:
                line = text[: m.start()].count("\n") + 1
                fail("questions", f"{rel(path)}:{line} references U{n}, which is not in the open-questions table")

    # The decision log must be contiguous from D1.
    if defined_d:
        nums = sorted(n for n, _ in defined_d)
        expected = list(range(1, nums[-1] + 1))
        missing = sorted(set(expected) - set(nums))
        for n in missing:
            fail("decisions", f"D{n} is missing from the master decision log")
    if defined_u:
        nums = sorted(n for n, _ in defined_u)
        expected = list(range(1, nums[-1] + 1))
        missing = sorted(set(expected) - set(nums))
        for n in missing:
            fail("questions", f"U{n} is missing from the open-questions table")

    return len(defined_d), len(defined_u)


# --------------------------------------------------------------------------
# 3: diagnostic code catalogs
# --------------------------------------------------------------------------
def check_diagnostics(files):
    families = {fam: set() for fam in CATALOGS}
    for fam, filename in CATALOGS.items():
        path = os.path.join(SPEC_DIR, filename)
        if not os.path.exists(path):
            fail("diagnostics", f"catalog file {filename} for family TDS-{fam} does not exist")
            continue
        seen = []
        for cells in table_rows(read(path)):
            if not cells:
                continue
            # A definition cell holds exactly one code; range/reference cells
            # (e.g. "`TDS-R0001…R0012`") are not definitions.
            cell = cells[0].strip().strip("`").strip()
            m = re.fullmatch(r"TDS-([LTPBSR])(\d{4})", cell)
            if m and m.group(1) == fam:
                seen.append(cell)
        for code in seen:
            if code in families[fam]:
                fail("diagnostics", f"{code} is defined twice in {filename}")
            families[fam].add(code)

    for fam, codes in families.items():
        if not codes:
            continue
        numbers = sorted(int(c.split("-")[1][1:]) for c in codes)
        expected = list(range(1, numbers[-1] + 1))
        missing = sorted(set(expected) - set(numbers))
        for n in missing:
            fail("diagnostics", f"TDS-{fam}{n:04d} is missing — family {fam} is not contiguous")

    for path in files:
        text = read(path)
        for m in re.finditer(r"TDS-([LTPBSR])(\d{4})", text):
            fam, num = m.group(1), m.group(2)
            code = f"TDS-{fam}{num}"
            if code not in families[fam]:
                line = text[: m.start()].count("\n") + 1
                fail("diagnostics", f"{rel(path)}:{line} references {code}, which is not defined in {CATALOGS[fam]}")
    return {fam: len(codes) for fam, codes in families.items()}


# --------------------------------------------------------------------------
# 4: relative Markdown links
# --------------------------------------------------------------------------
def strip_code(text):
    """Blank out fenced code blocks and inline code spans, preserving line numbers.

    Code spans contain illustrative bracket/parenthesis sequences (e.g.
    `f[T, U](…)`) that are not Markdown links and must not be link-checked.
    """
    out = []
    in_fence = False
    for line in text.splitlines():
        if line.strip().startswith("```"):
            in_fence = not in_fence
            out.append("")
            continue
        if in_fence:
            out.append("")
            continue
        out.append(re.sub(r"`[^`]*`", "", line))
    return "\n".join(out)


def check_links(files):
    pattern = re.compile(r"\[[^\]]*\]\(([^)]+)\)")
    for path in files:
        text = strip_code(read(path))
        for m in pattern.finditer(text):
            target = m.group(1).strip()
            if target.startswith(("http://", "https://", "mailto:", "#")):
                continue
            target = target.split("#", 1)[0]
            if not target:
                continue
            resolved = os.path.normpath(os.path.join(os.path.dirname(path), target))
            if not os.path.exists(resolved):
                line = text[: m.start()].count("\n") + 1
                fail("links", f"{rel(path)}:{line} links to missing target '{target}'")


# --------------------------------------------------------------------------
# 5: keyword registry vs the frozen Rust registry
# --------------------------------------------------------------------------
def first_column_keywords(line):
    cells = line.strip().split("|")[1:-1]
    if not cells:
        return []
    return re.findall(r"`([a-z][a-z0-9_]*)`", cells[0])


def rust_keyword_sets():
    """Read the frozen keyword registry out of the Rust source.

    The registry is `compiler/crates/tds-lexer/src/keyword.rs`: a `Keyword`
    enum, an `as_str` mapping from variant to spelling, and two const arrays
    (`ACTIVE_KEYWORDS`, `RESERVED_KEYWORDS`) listing the variants. Parsing
    that source keeps this checker independent of the Rust toolchain.
    """
    source = read(KEYWORD_REGISTRY)

    # variant -> spelling, from the `as_str` match arms.
    spellings = {}
    in_as_str = False
    for line in source.splitlines():
        if "pub fn as_str(self) -> &'static str" in line:
            in_as_str = True
            continue
        if in_as_str:
            m = re.search(r'Keyword::(\w+)\s*=>\s*"([a-z][a-z0-9_]*)"', line)
            if m:
                spellings[m.group(1)] = m.group(2)
                continue
            if line.strip() == "}":
                in_as_str = False

    def const_array(name):
        m = re.search(
            r"pub const " + name + r":\s*\[Keyword;\s*\d+\]\s*=\s*\[(.*?)\];",
            source,
            re.S,
        )
        if not m:
            fail("keywords", f"could not find {name} in {rel(KEYWORD_REGISTRY)}")
            return []
        return re.findall(r"Keyword::(\w+)", m.group(1))

    def to_spellings(variants):
        out = set()
        for variant in variants:
            if variant not in spellings:
                fail(
                    "keywords",
                    f"{variant} in the Rust registry has no `as_str` spelling",
                )
                continue
            out.add(spellings[variant])
        return out

    return (
        to_spellings(const_array("ACTIVE_KEYWORDS")),
        to_spellings(const_array("RESERVED_KEYWORDS")),
    )


def check_keywords():
    syntax = read(SYNTAX)
    lines = syntax.splitlines()

    start = next(i for i, l in enumerate(lines) if l.startswith("## 2. Keyword registry"))
    end = next(i for i, l in enumerate(lines) if l.startswith("Count:"))
    section = lines[start:end]

    reserved_at = next(i for i, l in enumerate(section) if l.startswith("**RESERVED-M0.1**"))

    active = set()
    for line in section[:reserved_at]:
        if line.strip().startswith("|"):
            active.update(first_column_keywords(line))
        elif line.strip().startswith("```") or "  " in line:
            # the baseline code fence lists the ten locked keywords
            stripped = line.strip()
            if re.fullmatch(r"[a-z\s]+", stripped) and stripped:
                active.update(stripped.split())

    reserved = set()
    for line in section[reserved_at:]:
        if line.strip().startswith("|"):
            reserved.update(first_column_keywords(line))

    registry_active, registry_reserved = rust_keyword_sets()

    for kw in sorted(registry_active - active):
        fail("keywords", f"the Rust registry treats '{kw}' as active but the registry does not list it")
    for kw in sorted(active - registry_active):
        fail("keywords", f"registry lists active keyword '{kw}' but the Rust registry does not")
    for kw in sorted(registry_reserved - reserved):
        fail("keywords", f"the Rust registry treats '{kw}' as reserved but the registry does not list it")
    for kw in sorted(reserved - registry_reserved):
        fail("keywords", f"registry lists reserved keyword '{kw}' but the Rust registry does not")
    for kw in sorted(active & reserved):
        fail("keywords", f"'{kw}' is listed as both active and reserved")

    count_line = lines[end]
    m = re.search(r"(\d+)\s+active keywords,\s*(\d+)\s+reserved", count_line)
    if not m:
        fail("keywords", f"cannot parse the keyword count line: {count_line.strip()}")
    else:
        declared_active, declared_reserved = int(m.group(1)), int(m.group(2))
        if declared_active != len(active):
            fail("keywords", f"declared {declared_active} active keywords but the registry lists {len(active)}")
        if declared_reserved != len(reserved):
            fail("keywords", f"declared {declared_reserved} reserved keywords but the registry lists {len(reserved)}")
        if declared_active != len(registry_active):
            fail(
                "keywords",
                f"the specification declares {declared_active} active keywords but the Rust "
                f"registry has {len(registry_active)}",
            )
        if declared_reserved != len(registry_reserved):
            fail(
                "keywords",
                f"the specification declares {declared_reserved} reserved keywords but the Rust "
                f"registry has {len(registry_reserved)}",
            )

    return len(active), len(reserved)


# --------------------------------------------------------------------------
def main():
    files = markdown_files()
    n_dec, n_q = check_identifiers(files)
    diag = check_diagnostics(files)
    check_links(files)
    n_active, n_reserved = check_keywords()

    print("TideScript specification consistency check")
    print(f"  documents scanned      : {len(files)}")
    print(f"  decisions defined      : {n_dec} (D1..D{n_dec})")
    print(f"  open questions defined : {n_q} (U1..U{n_q})")
    print(f"  diagnostic codes       : " + ", ".join(f"TDS-{f}: {c}" for f, c in sorted(diag.items())))
    print(f"  keyword registry       : {n_active} active, {n_reserved} reserved")

    if failures:
        print(f"\nFAILED — {len(failures)} problem(s):")
        for check, message in failures:
            print(f"  [{check}] {message}")
        return 1
    print("\nAll checks passed.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
