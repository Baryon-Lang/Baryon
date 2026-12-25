#!/usr/bin/env python3
"""Runs every example in the Baryon Basics book, `docs/guide/basics/`, and checks what it prints.

    python3 crates/driver/tests/basics/check.py [--write] [--baryon PATH] [PAGE.md ...]

The guide test (`crates/driver/tests/build/guide.rs`) runs the book's Baryon programs in CI. This
script runs those and the comparisons with Python and Rust too, which need `python3` with NumPy,
Matplotlib and pandas, and `rustc`, so it is run by hand when a page changes. With `--write` it
puts the real output into the page instead of checking it, so no output in the book is typed by a
person.

A page marks its examples as a guide page does, with two additions:

- A line ``File `ball/main.byn`:`` followed by a fenced block writes that file.
- A `text` block whose first line is `$ baryon ...`, or `$ ./program ...` for a program that an
  earlier `baryon build` made, runs that command. A line ending in a colon that
  starts ``Type `Ada` `` just before it names what the reader types at the keyboard, in backticks;
  the page shows it where the terminal does, after the program's question.
- A `python` or `rust` block inside a quoted box (lines that start with `> `) followed by a `text`
  block in the same box is run as `example.py` or `example.rs`, and the `text` block is its output:
  what it prints, or what `rustc` says when it refuses the program.
- An image `![...](images/heat.svg)` is the file `heat.svg` that a program on the page wrote.

Exits with status 1 when a page differs from what its programs print.
"""

import argparse
import difflib
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[4]
"""The repository."""

BACKTRACE = "backtrace, most recent call last:\n"
"""The line a panic prints before the calls that led to it, which name the reader's directory."""


def without_frames(text: str) -> str:
    """`text` with the calls under each backtrace header cut to one line `  ...`."""
    kept, cutting = [], False
    for line in text.splitlines(keepends=True):
        if cutting and line.startswith("  "):
            continue
        kept.append(line)
        # A question at the keyboard has no newline, so the header may follow it on its line.
        cutting = line.endswith(BACKTRACE)
        if cutting:
            kept.append("  ...\n")
    return "".join(kept)


def run(command: list[str], folder: pathlib.Path, typed: str = "") -> str:
    """What `command` prints in `folder`, standard output then standard error."""
    done = subprocess.run(command, cwd=folder, input=typed, capture_output=True, text=True)
    return (done.stdout + done.stderr).replace(f"{folder}/", "")


def run_baryon(baryon: str, line: str, folder: pathlib.Path, typed: list[str]) -> str:
    """What the command `line`, `$ baryon run ball`, prints, with `typed` after each question.

    A program that asks two questions prints them with nothing between when its input is not a
    terminal, so each reply is put back after the prompt that ends in `? ` or `: `.
    """
    text = "".join(reply + "\n" for reply in typed)
    program, *arguments = line.split()[1:]
    program = baryon if program == "baryon" else str(folder / program)
    printed = without_frames(run([program, *arguments], folder, text))
    position = 0
    for reply in typed:
        prompt = re.compile(r"[?:] ").search(printed, position)
        if prompt is None:
            raise SystemExit(f"`{line}` asks no question for the reply {reply!r}")
        printed = printed[: prompt.end()] + reply + "\n" + printed[prompt.end() :]
        position = prompt.end() + len(reply) + 1
    return printed


def run_box(language: str, code: str, folder: pathlib.Path) -> str:
    """What the comparison program `code` prints, or what `rustc` says when it refuses it."""
    if language == "python":
        (folder / "example.py").write_text(code)
        return run(["python3", "example.py"], folder)
    (folder / "example.rs").write_text(code)
    built = run(["rustc", "--edition", "2024", "-A", "warnings", "example.rs"], folder)
    if built:
        return built
    # A newer standard library names the thread's number, which changes on every run.
    return re.sub(r"thread 'main' \(\d+\)", "thread 'main'", run(["./example"], folder))


def block(lines: list[str], fence: int, prefix: str) -> tuple[str, int]:
    """The text of the fenced block that opens at `lines[fence]`, and the index of its end."""
    end = next(i for i in range(fence + 1, len(lines)) if lines[i].rstrip() == f"{prefix}```")
    body = [line[len(prefix) :] if line.startswith(prefix) else "" for line in lines[fence + 1 : end]]
    return "".join(line + "\n" for line in body), end


def rewritten(page: pathlib.Path, baryon: str, folder: pathlib.Path) -> str:
    """The text of `page` with every output replaced by what its program prints now."""
    lines = page.read_text().split("\n")
    result: list[str] = []
    path = box = None
    typed: list[str] = []
    index = 0
    while index < len(lines):
        line = lines[index]
        prefix = "> " if line.startswith("> ") else ""
        opening = re.fullmatch(r"```(\w+)", line[len(prefix) :])
        if named := re.fullmatch(r"File `(.+)`:", line):
            path = folder / named[1]
        elif line.startswith("Type `") and line.endswith(":"):
            typed = re.findall(r"`([^`]*)`", line)
        if opening is None:
            result.append(line)
            index += 1
            continue
        language = opening[1]
        body, end = block(lines, index, prefix)
        shown = body
        if path is not None:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(body)
            path = None
        elif not prefix and language == "text" and body.startswith(("$ baryon ", "$ ./")):
            command = body.split("\n")[0]
            shown = command + "\n" + run_baryon(baryon, command, folder, typed)
            typed = []
        elif prefix and language in ("python", "rust"):
            box = run_box(language, body, folder)
        elif prefix and language == "text" and box is not None:
            shown, box = box, None
        result.append(line)
        result += [prefix + text if text else prefix.rstrip() for text in shown.removesuffix("\n").split("\n")]
        result.append(f"{prefix}```")
        index = end + 1
    return "\n".join(result)


def images(page: pathlib.Path, folder: pathlib.Path, write: bool) -> list[str]:
    """Every image of `page` that differs from the one its program wrote, which `write` replaces."""
    wrong = []
    for name in re.findall(r"!\[[^\]]*\]\(images/([^)]+)\)", page.read_text()):
        made, kept = folder / name, page.parent / "images" / name
        if not made.exists():
            wrong.append(f"{page.name}: no program writes {name}")
        elif not kept.exists() or kept.read_bytes() != made.read_bytes():
            if write:
                shutil.copy(made, kept)
            else:
                wrong.append(f"{page.name}: images/{name} is not what its program draws")
    return wrong


def main() -> int:
    """Checks or rewrites the pages named on the command line, or every page of the book."""
    parser = argparse.ArgumentParser(description="Run every example in the Baryon Basics book.")
    parser.add_argument("pages", nargs="*", type=pathlib.Path, help="the pages, or all of them")
    parser.add_argument("--write", action="store_true", help="put the real output into the pages")
    default = ROOT / "target/release/baryon"
    parser.add_argument("--baryon", default=str(default), help="the compiler to run")
    options = parser.parse_args()
    wrong = []
    for page in options.pages or sorted((ROOT / "docs/guide/basics").glob("*.md")):
        with tempfile.TemporaryDirectory(prefix="baryon-basics-") as name:
            folder = pathlib.Path(name)
            old = page.read_text()
            new = rewritten(page, options.baryon, folder)
            if new != old and options.write:
                page.write_text(new)
            elif new != old:
                changes = difflib.unified_diff(
                    old.split("\n"), new.split("\n"), f"{page.name}, the page", "what it prints",
                    lineterm="",
                )
                wrong.append("\n".join(changes))
            wrong += images(page, folder, options.write)
    print("\n\n".join(wrong) or "every example prints what the book says")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
