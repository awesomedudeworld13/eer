"""Runs random programs with Java and with Eer and shows where they differ. See README.md."""
import argparse, os, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.dont_write_bytecode = True
import make
import make_eer

ROOT = Path(__file__).resolve().parents[2]


def call(command, seconds=20, **more):
    try:
        done = subprocess.run([str(c) for c in command], capture_output=True, timeout=seconds, **more)
        return done.returncode, done.stdout.decode("utf-8", "replace"), done.stderr.decode("utf-8", "replace")
    except subprocess.TimeoutExpired:
        return -99, "", "took too long"


def first_difference(java, eer):
    for i, (a, b) in enumerate(zip(java.splitlines(), eer.splitlines())):
        if a != b:
            return f"line {i + 1}\n  java: {a[:200]}\n  eer:  {b[:200]}"
    return f"{len(java.splitlines())} lines in Java, {len(eer.splitlines())} in Eer"


def compile_java(files, folder):
    """The programs that javac does not take, and why."""
    code, _, error = call(["javac", "-nowarn", "-Xmaxerrs", "100000", "-d", folder / "classes", *files], 600, cwd=folder)
    if code == 0:
        return {}
    if len(files) == 1:
        at = max(error.find(": error"), 0)
        return {files[0].stem: error[error.rfind("\n", 0, at) + 1:][:500]}
    middle = len(files) // 2
    return compile_java(files[:middle], folder) | compile_java(files[middle:], folder)


BROKEN = "javac wrote a broken class"


def check(seed, folder, eer, kind):
    """None if all is well, else what is wrong."""
    source = folder / f"F{seed}.{kind}"
    code, expected, error = call(["java", "-Xss8m", "-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-cp", folder / "classes", f"F{seed}"])
    if "java.lang.VerifyError" in error:
        return BROKEN
    if code != 0:
        return f"java: {error[:300]}"
    for level in ("-O0", "-O2"):
        program = folder / f"F{seed}{level}"
        code, out, error = call([eer, "build", level, source, "-o", program], 120)
        if code != 0:
            return "does not compile: " + (error or out)[:700]
        code, out, error = call([program])
        program.unlink()
        if code != 0:
            return f"{level}: ended with {code}: {error[:300]}"
        if out != expected:
            return f"{level}: {first_difference(expected, out)}"
    return None


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--short", action="store_true", help="programs with Eer's short forms, and what they mean in Java")
    parser.add_argument("--first", type=int, default=1, help="the number of the first program")
    parser.add_argument("--count", type=int, default=200, help="how many programs")
    parser.add_argument("--folder", type=Path, default=ROOT / "target/fuzz", help="where the programs go")
    parser.add_argument("--eer", type=Path, default=ROOT / "target/release/eer", help="the Eer compiler")
    args = parser.parse_args()
    os.environ.pop("JAVA_TOOL_OPTIONS", None)
    os.environ["LC_ALL"] = "C.UTF-8"
    (args.folder / "classes").mkdir(parents=True, exist_ok=True)
    seeds = range(args.first, args.first + args.count)
    for seed in seeds:
        if args.short:
            eer, java = make_eer.make(seed, f"F{seed}")
            (args.folder / f"F{seed}.eer").write_text(eer)
        else:
            java = make.make(seed, f"F{seed}")
        (args.folder / f"F{seed}.java").write_text(java)
    files = [args.folder / f"F{seed}.java" for seed in seeds]
    with ThreadPoolExecutor(os.cpu_count()) as pool:
        batches = [files[i:i + 20] for i in range(0, len(files), 20)]
        refused = {name: why for found in pool.map(lambda b: compile_java(b, args.folder), batches) for name, why in found.items()}
    if refused:                                                 # mistakes of make.py, or of javac
        print(f"javac refuses {len(refused)} programs, such as:\n{next(iter(refused.values()))}")
    bad = broken = 0
    kind = "eer" if args.short else "java"
    with ThreadPoolExecutor(os.cpu_count()) as pool:
        todo = [s for s in seeds if f"F{s}" not in refused]
        for seed, problem in zip(todo, pool.map(lambda s: check(s, args.folder, args.eer, kind), todo)):
            if problem == BROKEN:
                broken += 1
            elif problem:
                bad += 1
                print(f"F{seed}: {problem}", flush=True)
    if broken:
        print(f"javac made broken classes from {broken} programs")
    print(f"{len(todo) - broken} programs, {bad} differ")
    return bad > 0


if __name__ == "__main__":
    sys.exit(main())
