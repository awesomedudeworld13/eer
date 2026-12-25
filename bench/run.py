#!/usr/bin/env python3
"""Times the same programs in Eer, Java, C++ and Python. README.md says what is measured."""

import argparse
import math
import os
import platform
import shutil
import signal
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from itertools import zip_longest
from pathlib import Path

BENCH = Path(__file__).resolve().parent
OUT = BENCH / "out"

LANGUAGES = {"eer": "Eer", "java": "Java", "cpp": "C++", "python": "Python"}

# Python would need more than a minute for these at the size that the other languages use.
PYTHON_SIZES = {"matmul": 100}

# A compiler or program that runs for this many seconds is stopped.
TIMEOUT = 300

# Java must run with its own defaults, not with options set for this machine.
ENVIRONMENT = {
    name: value
    for name, value in os.environ.items()
    if name not in ("JAVA_TOOL_OPTIONS", "JDK_JAVA_OPTIONS", "_JAVA_OPTIONS")
}


class Failure(Exception):
    """The reason why a program has no time."""


class Program:
    """One benchmark in one language."""

    def __init__(self, name, language):
        self.name = name
        self.language = language
        self.size = PYTHON_SIZES.get(name) if language == "python" else None
        self.command = []
        self.times = []
        self.failure = None

    def __str__(self):
        """The best time, as shown in the table."""
        if self.failure:
            return "-"
        best = f"{min(self.times):.2f}"
        return f"(n={self.size}) {best}" if self.size else best


def run(command):
    """Runs a command and returns how many seconds it took and what it printed."""
    start = time.perf_counter()
    try:
        result = subprocess.run(
            command, capture_output=True, encoding="utf-8", errors="replace", timeout=TIMEOUT, env=ENVIRONMENT
        )
    except OSError as error:
        raise Failure(f"cannot run {command[0]}: {error.strerror}")
    except subprocess.TimeoutExpired:
        raise Failure(f"stopped after {TIMEOUT} s")
    seconds = time.perf_counter() - start

    code = result.returncode
    if code != 0:
        # Give the first line that mentions an error, or else the first line.
        lines = [line.strip() for line in result.stderr.splitlines() if line.strip()]
        errors = [line for line in lines if "error" in line.lower()]
        ending = signal.strsignal(-code) if code < 0 else f"exit code {code}"
        raise Failure((errors or lines or [ending])[0])
    return seconds, result.stdout


def build(program, eer, cxx):
    """Compiles a program and sets the command that runs it."""
    java_source = BENCH / "java" / f"{program.name}.java"
    target = OUT / program.language / program.name
    if program.language == "python":
        program.command = [sys.executable, BENCH / "python" / f"{program.name}.py"]
        return
    if program.language == "java":
        compiler = ["javac", "-d", target, java_source]
        program.command = ["java", "-cp", target, "Main"]
    elif program.language == "cpp":
        compiler = [cxx, "-std=c++20", "-O2", "-o", target, BENCH / "cpp" / f"{program.name}.cpp"]
        program.command = [target]
    else:
        compiler = [eer, "build", java_source, "-o", target]
        program.command = [target]

    if shutil.which(compiler[0]) is None:
        program.failure = f"{compiler[0]} not found"
        return
    target.parent.mkdir(parents=True, exist_ok=True)
    try:
        run(compiler)
    except Failure as failure:
        program.failure = f"does not compile: {failure}"


def attempt(program, size, outputs):
    """Runs a program once and returns how many seconds it took, or None if it failed.

    The outputs hold what the first program printed at each size. The others must print the same.
    """
    if program.failure:
        return None
    try:
        seconds, output = run(program.command + ([str(size)] if size else []))
    except Failure as failure:
        program.failure = f"fails: {failure}"
        return None
    expected = outputs.setdefault(size, output)
    for line, wanted in zip_longest(output.split("\n"), expected.split("\n")):
        if line != wanted:
            program.failure = f"prints {quote(line)} instead of {quote(wanted)}"
            return None
    return seconds


def quote(line):
    return "nothing" if line is None else f'"{line}"'


def measure(programs, runs, python_runs):
    """Runs one benchmark in every language, several times.

    The languages take turns, so that a slow moment of the machine does not hit just one of them.
    """
    outputs = {}

    # The first program to run decides what the others must print, so Eer goes last.
    programs = sorted(programs, key=lambda program: program.language == "eer")

    # If Python runs at a smaller size, the others must agree with it at that size too.
    for size in {program.size for program in programs if program.size}:
        for program in programs:
            if program.size != size:
                attempt(program, size, outputs)

    for turn in range(max(runs, python_runs)):
        for program in programs:
            if turn >= (python_runs if program.language == "python" else runs):
                continue
            seconds = attempt(program, program.size, outputs)
            if seconds is not None:
                program.times.append(seconds)


def time_of_others():
    """How many seconds of processor time the other programs on this machine have used.

    Only Linux tells. The result is 0 elsewhere.
    """
    if not os.path.exists("/proc/stat"):
        return 0
    user, nice, system, _, _, irq, softirq, steal = map(int, Path("/proc/stat").read_text().split()[1:9])
    everything = (user + nice + system + irq + softirq + steal) / os.sysconf("SC_CLK_TCK")
    return everything - sum(os.times()[:4])


def print_table(rows, markdown):
    """Prints rows of text. The first row holds the headings."""
    widths = [max(len(row[i]) for row in rows) for i in range(len(rows[0]))]
    if markdown:
        rows.insert(1, ["-" * widths[0]] + ["-" * (width - 1) + ":" for width in widths[1:]])
    else:
        rows.insert(1, ["-" * width for width in widths])
    for row in rows:
        cells = [row[0].ljust(widths[0])] + [cell.rjust(width) for cell, width in zip(row[1:], widths[1:])]
        print("| " + " | ".join(cells) + " |" if markdown else "  ".join(cells))


def first_line(command):
    try:
        return run(command)[1].splitlines()[0]
    except Failure:
        return f"{command[0]} (unknown version)"


def describe_machine(languages, cxx):
    """The versions and the processor that the times belong to."""
    parts = []
    if "java" in languages:
        parts.append(first_line(["java", "--version"]))
    if "cpp" in languages:
        parts.append(first_line([cxx, "--version"]))
    if "python" in languages:
        parts.append(f"Python {platform.python_version()}")
    processor = platform.machine()
    if os.path.exists("/proc/cpuinfo"):
        for line in Path("/proc/cpuinfo").read_text().splitlines():
            if line.startswith("model name"):
                processor = line.split(":", 1)[1].strip()
                break
    parts.append(f"{processor}, {os.cpu_count()} cores")
    return "; ".join(parts)


def print_times(benchmarks, languages, markdown):
    """Prints the table and the mean ratio."""
    compare = "eer" in languages and "java" in languages
    rows = [["Benchmark"] + [LANGUAGES[language] for language in languages] + (["Eer/Java"] if compare else [])]
    ratios = []
    for name, programs in benchmarks.items():
        row = [name] + [str(program) for program in programs.values()]
        if compare:
            eer = programs["eer"]
            java = programs["java"]
            if eer.failure or java.failure:
                row.append("-")
            else:
                ratios.append(min(eer.times) / min(java.times))
                row.append(f"{ratios[-1]:.2f}")
        rows.append(row)
    print_table(rows, markdown)

    if ratios:
        mean = math.exp(sum(math.log(ratio) for ratio in ratios) / len(ratios))
        print(f"\nGeometric mean of Eer/Java over {len(ratios)} benchmarks: {mean:.2f} (below 1, Eer is faster)")
    elif compare:
        print("\nGeometric mean of Eer/Java: -")


def print_failures(programs, count, markdown):
    """Prints why some times are missing. The count is the number of benchmarks."""
    reasons = {}
    for program in programs:
        if program.failure:
            reasons.setdefault((program.language, program.failure), []).append(program.name)
    if reasons:
        print("\nMissing times:\n" if markdown else "\nMissing times:")
    for (language, reason), names in reasons.items():
        which = "all benchmarks" if len(names) == count else ", ".join(names)
        print(f"- {LANGUAGES[language]}, {which}: {reason}")


def names_from(allowed):
    """A parser for a comma-separated list of these names."""

    def parse(text):
        chosen = text.split(",")
        for name in chosen:
            if name not in allowed:
                raise argparse.ArgumentTypeError(f"unknown name '{name}', choose from {','.join(allowed)}")
        return chosen

    return parse


def main():
    names = sorted(path.stem for path in (BENCH / "java").glob("*.java"))
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--only", type=names_from(names), default=names, metavar="A,B", help="only these benchmarks")
    parser.add_argument(
        "--langs", type=names_from(LANGUAGES), default=list(LANGUAGES), metavar="A,B",
        help=f"only these languages, out of {','.join(LANGUAGES)}",
    )
    parser.add_argument("--runs", type=int, default=5, metavar="N", help="how often to run each program (default 5)")
    parser.add_argument(
        "--python-runs", type=int, metavar="N", help="how often to run the slow Python programs (default: like --runs)"
    )
    parser.add_argument(
        "--eer", type=Path, default=BENCH.parent / "target/release/eer", metavar="PATH", help="the Eer compiler"
    )
    parser.add_argument("--markdown", action="store_true", help="print a Markdown table")
    options = parser.parse_args()
    python_runs = options.runs if options.python_runs is None else options.python_runs
    if options.runs < 1 or python_runs < 1:
        parser.error("programs must run at least once")

    languages = [language for language in LANGUAGES if language in options.langs]
    benchmarks = {
        name: {language: Program(name, language) for language in languages} for name in names if name in options.only
    }
    programs = [program for row in benchmarks.values() for program in row.values()]
    cxx = os.environ.get("CXX") or ("clang++" if shutil.which("clang++") else "g++")

    print(f"Building {len(programs)} programs...", file=sys.stderr)
    shutil.rmtree(OUT, ignore_errors=True)
    with ThreadPoolExecutor(os.cpu_count()) as pool:
        list(pool.map(lambda program: build(program, options.eer.resolve(), cxx), programs))

    # Progress goes to stderr, with the fastest and slowest time of each program.
    start = time.perf_counter()
    others = time_of_others()
    for name, row in benchmarks.items():
        print(f"{name}:", end="", file=sys.stderr, flush=True)
        measure(row.values(), options.runs, python_runs)
        for program in row.values():
            spread = "-" if program.failure else f"{min(program.times):.3f}..{max(program.times):.3f}"
            print(f"  {LANGUAGES[program.language]} {spread}", end="", file=sys.stderr)
        print(file=sys.stderr)
    print(file=sys.stderr)
    busy = (time_of_others() - others) / (time.perf_counter() - start)

    print_times(benchmarks, languages, options.markdown)
    fewer = f" ({python_runs} for Python)" if "python" in languages and python_runs != options.runs else ""
    print(f"\nBest of {options.runs} {'run' if options.runs == 1 else 'runs'}{fewer}, in seconds, including start-up.")
    if any(program.size and not program.failure for program in programs):
        print("Where Python shows a size (n=...), it ran a smaller problem than the other languages.")
    print(f"Measured with {describe_machine(languages, cxx)}.")
    if busy > 0.5:
        print(f"Other programs kept {busy:.1f} cores busy meanwhile, so some times may be too high.")
    print_failures(programs, len(benchmarks), options.markdown)


if __name__ == "__main__":
    main()
