"""That a document with an `amsthm:` map comes out as pandoc-amsthm makes it.

    python3 tests/amsthm.py AMSTHM_LUA CASES_DIR... [--filter PROGRAM]

Each `.md` of the directories goes through both filters, with and without
`-N`, to LaTeX, HTML and markdown, and the outputs are compared. (The two warn in
their own words, so warnings are not compared.)
"""

import argparse
import concurrent.futures
import json
import os
import pathlib
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent


def pandoc(args, **env):
    done = subprocess.run(
        ["pandoc", *args], capture_output=True, text=True, encoding="utf-8",
        env={**os.environ, **env},
    )
    return done.stdout if done.returncode == 0 else f"failed: {done.stderr}"


def compare(case, to, number, lua, program):
    args = [str(case), "-s", "-t", to, "--metadata=title:t", *(["-N"] if number else [])]
    want = pandoc([*args, "-L", lua])
    # (what libpandoc tells a JSON filter, and pandoc does not)
    options = json.dumps({"number-sections": number, "top-level-division": "top-level-default"})
    got = pandoc([*args, "-F", program], PANDOC_WRITER_OPTIONS=options)
    return case.name, to, number, want, got


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("lua")
    parser.add_argument("cases", nargs="+", type=pathlib.Path)
    parser.add_argument("--filter", default=str(HERE.parent / "target/debug/pandoc-xref"))
    parser.add_argument("--show", type=int, default=3)
    args = parser.parse_args()
    cases = sorted(p for d in args.cases for p in d.glob("*.md"))
    jobs = [(c, t, n) for c in cases for t in ("latex", "html", "markdown") for n in (False, True)]
    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        results = list(pool.map(lambda j: compare(*j, args.lua, args.filter), jobs))
    bad = [r for r in results if r[3] != r[4]]
    for name, to, number, want, got in bad[: args.show]:
        print(f"--- {name}, {to}{', -N' if number else ''}")
        w, g = want.splitlines(), got.splitlines()
        for a, b in [(a, b) for a, b in zip(w, g) if a != b][:4]:
            print(f"  amsthm: {a}\n  xref:   {b}")
        if len(w) != len(g):
            print(f"  {len(w)} lines, {len(g)} lines")
    print(f"{len(results) - len(bad)} of {len(results)} the same ({len(cases)} documents)")
    if bad:
        print("differ:", ", ".join(sorted({r[0] for r in bad})))
    return bool(bad) or not cases


if __name__ == "__main__":
    sys.exit(main())
