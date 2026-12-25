"""That every format says the same: one document made into PDF by LaTeX and by
Typst, HTML, Word, OpenDocument, EPUB and plain text, and the numbers read back
from the text of each.

    python3 tests/formats.py [--need latex,typst]

Each paragraph `Ref ... end.` of tests/formats/*.md must read the same in
each, and the captions have the same labels. LaTeX, by lualatex, pdflatex or
tectonic, and Typst are left out where they are not installed, unless --need
names them. The PDFs are read with pdftotext.
"""

import argparse
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent


def run(*args, **more):
    done = subprocess.run([str(a) for a in args], capture_output=True, text=True,
                          encoding="utf-8", errors="replace", **more)
    if done.returncode:
        sys.exit(f"{' '.join(map(str, args))}\n{done.stdout[-3000:]}\n{done.stderr[-3000:]}")
    return done.stdout


def says(text):
    """The references, in order, and the labels of the captions."""
    text = re.sub(r"[\s\u00a0\u2028\u200b]+", " ", text)
    references = re.findall(r"Ref (.*?) end\.", text)
    labels = re.findall(r"((?:Figure|Fig\.|Table|Listing|Algorithm|Theorem|Claim) [\dA-Z.]*\d)[:.] ?Cap", text)
    panels = re.findall(r"\(([a-z])\) ?Panel", text)
    return references, sorted(set(labels)), sorted(panels)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--bin", type=pathlib.Path, default=HERE.parent / "target/debug")
    parser.add_argument("--need", default="")
    args = parser.parse_args()
    program = args.bin.resolve() / "pandoc-xref"
    need = set(filter(None, args.need.split(",")))
    engine = next(filter(shutil.which, ("lualatex", "pdflatex", "tectonic")), None)
    typst = shutil.which("typst")
    for name, found in (("latex", engine), ("typst", typst)):
        if not found:
            if name in need:
                sys.exit(f"no {name}")
            print(f"no {name}: left out")
    bad = False
    for source in sorted((HERE / "formats").glob("*.md")):
        texts = {}
        with tempfile.TemporaryDirectory() as directory:
            work = pathlib.Path(directory)
            for file in source.parent.iterdir():
                shutil.copy(file, work)

            def pandoc(output, *more):
                run("pandoc", source.name, "-s", "-N", "-F", program, "-o", output, *more, cwd=work)

            for extension in ("html", "docx", "odt", "epub"):
                pandoc(f"o.{extension}")
                texts[extension] = run("pandoc", f"o.{extension}", "-t", "markdown-raw_html-simple_tables",
                                       "--wrap=none", cwd=work)
            for extension, text in texts.items():
                # links and spans: their text
                text = re.sub(r"\[([^\[\]]*)\](\([^()]*\)|\{[^{}]*\})+", r"\1", text)
                texts[extension] = re.sub(r"\[([^\[\]]*)\](\([^()]*\)|\{[^{}]*\})+", r"\1", text).replace("\\", "").replace("*", "")
            pandoc("o.txt", "-t", "plain")
            texts["plain"] = (work / "o.txt").read_text(encoding="utf-8")
            if engine:
                pandoc("latex.pdf", f"--pdf-engine={engine}")
                texts["latex"] = run("pdftotext", "latex.pdf", "-", cwd=work)
            if typst:
                pandoc("typst.pdf", "--pdf-engine=typst")
                texts["typst"] = run("pdftotext", "typst.pdf", "-", cwd=work)
        found = {k: says(t) for k, t in texts.items()}
        first, want = next(iter(found.items()))
        assert len(want[0]) > 5 and len(want[1]) > 3, (source.name, want)
        for name, got in found.items():
            for what, a, b in zip(("references", "captions", "subfigures"), want, got):
                if a != b:
                    bad = True
                    print(f"{source.name}: {what}\n  {first}: {a}\n  {name}: {b}")
        print(f"{source.name}: {len(want[0])} references, {len(want[1])} captions in {', '.join(found)}")
    return bad


if __name__ == "__main__":
    sys.exit(main())
