#!/usr/bin/env python3
"""Times everyday operations in Eer and Java. ../README.md says what is measured."""

import argparse
import math
import os
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
JAVA_OPTIONS = ("JAVA_TOOL_OPTIONS", "JDK_JAVA_OPTIONS", "_JAVA_OPTIONS")
ENVIRONMENT = {name: value for name, value in os.environ.items() if name not in JAVA_OPTIONS}


def measure(command, only):
    """Runs a program and returns the best time and the result of each operation."""
    run = subprocess.run([*command, only], env=ENVIRONMENT, capture_output=True, text=True, check=True)
    return {name: (int(time), result) for name, time, result in (line.split("|") for line in run.stdout.splitlines())}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--only", default="", help="only operations with this in their name, such as 'hash map'")
    parser.add_argument("--rounds", type=int, default=2, help="how often each program runs; the best time counts")
    parser.add_argument("--eer", default=str(HERE.parent.parent / "target/release/eer"), help="the Eer compiler")
    options = parser.parse_args()
    with tempfile.TemporaryDirectory() as folder:
        subprocess.run(["javac", "-d", folder, HERE / "Main.java"], env=ENVIRONMENT, check=True)
        subprocess.run([options.eer, "build", HERE / "Main.java", "-o", f"{folder}/main"], check=True)
        best = {"java": {}, "eer": {}}
        for _ in range(options.rounds):
            for language, command in (("java", ["java", "-cp", folder, "Main"]), ("eer", [f"{folder}/main"])):
                for name, found in measure(command, options.only).items():
                    best[language][name] = min(found, best[language].get(name, found))
    rows, wrong = [], []
    for name, (java, expected) in best["java"].items():
        eer, result = best["eer"][name]
        if result != expected:
            wrong.append(f"{name}: Java says {expected}, Eer says {result}")
        # Java can leave out work whose result nobody needs. Such a time says nothing.
        if java >= 10 and eer >= 10:
            rows.append((eer / java, name, eer, java))
    print("| Operation | Eer | Java | Eer/Java |\n|---|---:|---:|---:|")
    for ratio, name, eer, java in sorted(rows):
        print(f"| {name} | {eer / 1000:.2f} | {java / 1000:.2f} | {ratio:.2f} |")
    if rows:
        mean = math.exp(sum(math.log(row[0]) for row in rows) / len(rows))
        faster = sum(row[0] < 1 for row in rows)
        print(f"\nMilliseconds. Over {len(rows)} operations, Eer needs {mean:.2f} times as long as Java; it is faster in {faster}.")
    sys.exit("\n".join(wrong) or None)


if __name__ == "__main__":
    main()
