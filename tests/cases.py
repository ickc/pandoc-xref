"""The cases: each document of tests/cases through the filter, to each format,
against what is kept beside it; tests/port's through the porter; and
tests/page's as a page that counts for itself is given them.

    python3 tests/cases.py             # compare
    python3 tests/cases.py --update    # keep what comes out now; read the diff

A line `<!-- pandoc: ARGUMENTS -->` that starts a document adds arguments.
What a filter warns of is kept too, at the end.
"""

import argparse
import concurrent.futures
import difflib
import pathlib
import shlex
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
FORMATS = {"latex": "tex", "html": "html", "typst": "typ", "markdown": "out.md", "plain": "txt"}


def run(source, to, program):
    text = source.read_text(encoding="utf-8")
    more = []
    if text.startswith("<!-- pandoc:"):
        # (taken out: YAML has to come first)
        first, _, text = text.partition("\n")
        more = shlex.split(first[12:-3])
    args = ["pandoc", "-t", to, "--wrap=none", "--syntax-highlighting=none",
            "-F", str(program), *more]
    done = subprocess.run(args, capture_output=True, text=True, encoding="utf-8", input=text, cwd=source.parent)
    warnings = [line for line in done.stderr.splitlines() if "[pandoc-xref" in line]
    if done.returncode:
        return f"pandoc failed ({done.returncode}): {done.stderr}"
    return done.stdout + "".join(f"%% {w}\n" for w in warnings)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--update", action="store_true")
    parser.add_argument("--bin", type=pathlib.Path, default=HERE.parent / "target/debug")
    args = parser.parse_args()
    args.bin = args.bin.resolve()
    exe = ".exe" if sys.platform == "win32" else ""
    jobs = []
    for source in sorted((HERE / "cases").glob("*.md")):
        if source.name.endswith(".out.md"):
            continue
        for to, extension in FORMATS.items():
            jobs.append((source, to, args.bin / f"pandoc-xref{exe}", source.with_suffix(f".{extension}")))
    for source in sorted((HERE / "port").glob("*.md")):
        if not source.name.endswith(".out.md"):
            jobs.append((source, "markdown", args.bin / f"pandoc-xref-port{exe}", source.with_suffix(".out.md")))
    for source in sorted((HERE / "page").glob("*.md")):
        jobs.append((source, "html", args.bin / f"examples/page{exe}", source.with_suffix(".html")))
    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        got = list(pool.map(lambda j: run(*j[:3]), jobs))
    bad = 0
    for (_, _, _, kept), text in zip(jobs, got):
        want = kept.read_text(encoding="utf-8") if kept.exists() else ""
        if text == want:
            continue
        bad += 1
        if args.update:
            kept.write_text(text, encoding="utf-8", newline="\n")
        else:
            sys.stdout.writelines(difflib.unified_diff(
                want.splitlines(True), text.splitlines(True), str(kept.relative_to(HERE)), "now"))
    print(f"{len(jobs) - bad} of {len(jobs)} as kept" + (f"; {bad} updated" if args.update else ""))
    return not jobs or (bad and not args.update)


if __name__ == "__main__":
    sys.exit(main())
