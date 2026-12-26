"""The guide for LaTeX users says what the filter does.

Each LaTeX block of docs/latex.md is checked against what pandoc and the filter
make of the Markdown (or metadata) block after it: every label, caption,
environment and declaration in it has to be there. Each row of the references'
table is checked in plain text, in a document of all the Markdown blocks.

    python tests/guide.py [PAGE [PANDOC-ARGUMENT ...]]
"""

import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).parent.parent
EXE = ".exe" if sys.platform == "win32" else ""
PAGE = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "docs/latex.md"
FILTER = sys.argv[2:] or ["--filter", str(ROOT / f"target/debug/pandoc-xref{EXE}")]

BLOCK = re.compile(r"^(`{3,})(latex|markdown|yaml)\n(.*?)^\1$", re.M | re.S)
# what a LaTeX block says that the filter's LaTeX has to say too
SAYS = re.compile(
    r"\\(?:label|caption|tag|theoremstyle|section\*?)\{[^}]*\}"
    r"|\\newtheorem\*?\{[^}]*\}(?:\[[^]]*\])?\{[^}]*\}"
    r"|\\begin\{\w+\}|\\qedhere|\\notag"
)
# pandoc's tables are longtables
SKIP = {r"\begin{table}", r"\begin{tabular}"}


def pandoc(text, to, *args):
    run = subprocess.run(
        ["pandoc", *FILTER, "--number-sections", "--wrap=none", "-t", to, *args],
        input=text, capture_output=True, encoding="utf-8", check=True,
    )
    return run.stdout


def main():
    page = PAGE.read_text(encoding="utf-8")
    blocks = [(m[2], m[3]) for m in BLOCK.finditer(page)]
    settings = next(text for kind, text in blocks if kind == "yaml")
    meta = f"---\n{settings}---\n\n"
    failed = checked = 0
    for (kind, latex), (other, text) in zip(blocks, blocks[1:]):
        if kind != "latex":
            continue
        assert other != "latex", f"no Markdown after:\n{latex}"
        # (settings are of a document with something in it)
        made = pandoc(meta + (text if other == "markdown" else "::: Case\nA.\n:::\n"), "latex", "-s")
        for said in SAYS.findall(latex):
            if said in SKIP:
                continue
            checked += 1
            if said not in made:
                failed += 1
                print(f"not in the filter's LaTeX: {said}\nof:\n{text}")
    # the table of references: LaTeX | Markdown | Gives
    document = meta + "\n".join(text for kind, text in blocks if kind == "markdown")
    rows = re.findall(r"^\| `.*` \| `([^|]*)` \| ([^|`]*) \|$", page, re.M)
    assert rows, "no table of references"
    lines = "".join(f"\n\nROW {write}\n" for write, _ in rows)
    given = re.findall(r"^ROW (.*)$", pandoc(document + lines, "plain"), re.M)
    assert len(given) == len(rows), given
    for (write, says), gives in zip(rows, given):
        checked += 1
        if gives.replace("\N{NO-BREAK SPACE}", " ") != says:
            failed += 1
            print(f"{write} gives {gives}, not {says}")
    print(f"guide: {checked - failed} of {checked} are so")
    sys.exit(failed > 0)


main()
