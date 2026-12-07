#!/usr/bin/env python3
"""Code measures for one entry (SPEC §10): tokens, formatted characters, gzip bytes, files.

  code-measures.py <entry-dir>            reads <entry-dir>/code.json, writes <entry-dir>/code-measures.json
  code-measures.py <entry-dir> --print    only prints

<entry-dir>/code.json lists what is counted, the hand-written source of the app
and nothing else (no generated code, corpus, lock files or vendored libraries):

  {"files": ["src/main.rs", "ui/app.slint"], "note": "build.rs only compiles the .slint"}

An entry whose language is a dialect its standard formatter cannot parse names its own in
"formatters", by key: {"formatters": {"qmlformat": "ljos-fmt"}} formats QML with `ljos fmt`
($LJOS or `ljos`). A Ljós file (`.ljos`) is always formatted with `ljos fmt`, its own formatter,
since Qt's qmlformat rejects typed parameters, t`` and Ljos imports.

For each file the measure is taken on a copy with its comments stripped and
then run through the language's standard formatter, so neither comments nor
dense or loose formatting move a number:

  tokens   lexer tokens (Pygments' lexer for the language), comments and
           whitespace not counted, a string literal is one token
  chars    characters of the formatted copy
  gzip     bytes of the formatted copies, concatenated in file order, gzip -9
  files    how many files

Formatters: rustfmt, clang-format, qmlformat, ljos fmt, dart format ($DART or `dart`),
prettier ($PRETTIER or `prettier`), slint-lsp format ($SLINT_LSP or
`slint-lsp`), Declare's own canon formatter ($DECLARE_FORMAT, else
declare/upstream/tools/format.mjs, the clone declare/build.sh pins). A language whose formatter is missing stops the run: a number
taken without its formatter would not be comparable. The one exception is a language no formatter
parses yet (`.lts`, TypeScript with TC39 pattern matching): its comments are stripped and its
lines kept as written, so its tokens compare and its chars and gzip only roughly.
"""
import argparse
import gzip
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

from pygments.lexers import get_lexer_by_name
from pygments.token import Comment, String, Text, Whitespace

# extension -> (Pygments lexer, formatter key)
LANGS = {
    ".rs": ("rust", "rustfmt"), ".qml": ("qml", "qmlformat"), ".ljos": ("qml", "ljos-fmt"),
    ".js": ("javascript", "prettier"),
    ".mjs": ("javascript", "prettier"), ".ts": ("typescript", "prettier"), ".tsx": ("tsx", "prettier"),
    ".jsx": ("jsx", "prettier"), ".css": ("css", "prettier"), ".html": ("html", "prettier"),
    ".dart": ("dart", "dart"), ".cpp": ("cpp", "clang-format"), ".cc": ("cpp", "clang-format"),
    ".h": ("cpp", "clang-format"), ".hpp": ("cpp", "clang-format"),
    # Pygments has no Slint or Declare lexer; both are C-family in their tokens (identifiers,
    # numbers, strings, punctuation, // and /* */ comments), which the TypeScript lexer splits alike.
    ".slint": ("typescript", "slint"), ".declare": ("typescript", "declare"),
    # TypeScript with TC39 pattern matching (`match`, `is`) and `|>`: the same tokens, but no
    # formatter parses it yet (prettier 3.10 stops at `match`), so it is measured as written.
    ".lts": ("typescript", "as-written"),
}


def lexer_for(path):
    ext = path.suffix
    if ext not in LANGS:
        raise SystemExit(f"{path}: no lexer known for {ext!r}; add it to LANGS")
    return get_lexer_by_name(LANGS[ext][0], stripnl=False, ensurenl=False), LANGS[ext][1]


def is_comment(ttype):
    # Pygments files code under Comment.Preproc: C++'s #include and #define, Rust's #[derive(…)] and a
    # macro's $x. That is code, so it stays and counts.
    return ttype in Comment and ttype not in Comment.Preproc and ttype not in Comment.PreprocFile


def strip_comments(text, lexer):
    out = []
    for ttype, value in lexer.get_tokens(text):
        if is_comment(ttype):
            # Keep the line break a line comment ends with, so code after it stays on its own line.
            out.append("\n" * value.count("\n") if value.count("\n") else " ")
        else:
            out.append(value)
    return "".join(out)


def tool(env, name):
    path = os.environ.get(env) or shutil.which(name)
    if not path:
        raise SystemExit(f"formatter {name} not found (set ${env}); a number taken without it would not be comparable")
    return path


def fmt(text, key, path):
    def run(cmd, **kw):
        r = subprocess.run(cmd, input=text, capture_output=True, text=True, **kw)
        if r.returncode:
            raise SystemExit(f"{path}: {' '.join(cmd[:2])} failed:\n{r.stderr}")
        return r.stdout

    if key == "rustfmt":
        return run([tool("RUSTFMT", "rustfmt"), "--edition", "2024", "--emit", "stdout", "--quiet"])
    if key == "clang-format":
        return run([tool("CLANG_FORMAT", "clang-format"), f"--assume-filename={path.name}"])
    if key == "qmlformat":
        # qmlformat reads files only; format a temporary copy beside nothing else.
        tmp = Path(os.environ.get("TMPDIR", ".")) / f"code-measures-{os.getpid()}.qml"
        tmp.write_text(text)
        try:
            r = subprocess.run([tool("QMLFORMAT", "qmlformat"), str(tmp)], capture_output=True, text=True)
        finally:
            tmp.unlink()
        if r.returncode:
            raise SystemExit(f"{path}: qmlformat failed:\n{r.stderr}")
        return r.stdout
    if key == "dart":
        return run([tool("DART", "dart"), "format", "--output=show", "--summary=none"])
    if key == "prettier":
        return run([tool("PRETTIER", "prettier"), "--stdin-filepath", path.name])
    if key == "declare":
        # Prettier cannot parse Declare; its own formatter reads a file and prints the canon form.
        formatter = os.environ.get("DECLARE_FORMAT") or str(Path(__file__).resolve().parents[1] / "declare/upstream/tools/format.mjs")
        if not Path(formatter).is_file():
            raise SystemExit(f"Declare's formatter {formatter} not found (run declare/build.sh once, or set $DECLARE_FORMAT)")
        tmp = Path(os.environ.get("TMPDIR", ".")) / f"code-measures-{os.getpid()}.declare"
        tmp.write_text(text)
        try:
            r = subprocess.run([tool("NODE", "node"), formatter, str(tmp)], capture_output=True, text=True)
        finally:
            tmp.unlink()
        if r.returncode:
            raise SystemExit(f"{path}: Declare's formatter failed:\n{r.stderr}")
        return r.stdout
    if key == "as-written":
        return text
    if key == "ljos-fmt":
        return run([tool("LJOS", "ljos"), "fmt", "-"])
    if key == "slint":
        return run([tool("SLINT_LSP", "slint-lsp"), "format", "/dev/stdin"])  # slint-lsp 1.19 formats paths only; "-" prints nothing
    raise ValueError(key)


def tokens(text, lexer):
    n, in_string = 0, False
    for ttype, value in lexer.get_tokens(text):
        if is_comment(ttype) or ttype in Whitespace or (ttype in Text and not value.strip()):
            in_string = False
            continue
        if ttype in String:
            # Pygments splits a literal into delimiter, body and escape parts; it is one token.
            if not in_string:
                n += 1
            in_string = True
            continue
        in_string = False
        n += 1
    return n


def measure(entry):
    spec = json.loads((entry / "code.json").read_text())
    files = [entry / f for f in spec["files"]]
    missing = [str(f) for f in files if not f.is_file()]
    if missing:
        raise SystemExit(f"code.json names missing files: {missing}")
    per_file, formatted_all = [], []
    for f in files:
        lexer, key = lexer_for(f)
        key = spec.get("formatters", {}).get(key, key)
        formatted = fmt(strip_comments(f.read_text(), lexer), key, f)
        formatted_all.append(formatted)
        per_file.append({"file": str(f.relative_to(entry)), "tokens": tokens(formatted, lexer), "chars": len(formatted)})
    blob = "".join(formatted_all).encode()
    return {
        "tokens": sum(p["tokens"] for p in per_file),
        "chars": sum(p["chars"] for p in per_file),
        "gzip": len(gzip.compress(blob, compresslevel=9, mtime=0)),
        "files": len(files),
        "per_file": per_file,
        "note": spec.get("note", ""),
    }


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("entry")
    ap.add_argument("--print", action="store_true", help="print only, write nothing")
    args = ap.parse_args()
    entry = Path(args.entry)
    m = measure(entry)
    text = json.dumps(m, ensure_ascii=False, indent=1) + "\n"
    if not args.print:
        (entry / "code-measures.json").write_text(text)
    print(f"{entry}: {m['tokens']} tokens, {m['chars']} chars, {m['gzip']} gzip bytes, {m['files']} files")


if __name__ == "__main__":
    sys.exit(main())
