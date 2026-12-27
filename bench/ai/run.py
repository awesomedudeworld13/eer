"""Runs models.eer and models.py on every dataset, one after the other, and prints a table.

    pip install scikit-learn xgboost pandas
    cargo build --release
    python3 bench/ai/run.py [--runs 3] [dataset ...]
"""
import argparse, pathlib, subprocess, sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "bench/ai/out"
NAMES = ["adult", "housing", "letter", "covertype", "digits"]

options = argparse.ArgumentParser()
options.add_argument("datasets", nargs="*", default=NAMES)
options.add_argument("--runs", type=int, default=3, help="the best time of so many runs counts")
options = options.parse_args()

OUT.mkdir(exist_ok=True)
subprocess.run([sys.executable, "bench/ai/prepare.py"], cwd=ROOT, check=True)
subprocess.run(["target/release/eer", "build", "bench/ai/models.eer", "-o", OUT / "models"], cwd=ROOT, check=True)
programs = {"eer": [OUT / "models"], "python": [sys.executable, "bench/ai/models.py"]}

best = {}
for name in options.datasets:
    for _ in range(options.runs):
        for language, command in programs.items():
            lines = subprocess.run([*command, name], cwd=ROOT, check=True, capture_output=True, text=True).stdout
            for line in lines.splitlines():
                _, model, fit, predict, score = line.split(";")
                old = best.get((name, model, language), (1e9, 1e9, 0))
                best[name, model, language] = (min(old[0], float(fit)), min(old[1], float(predict)), float(score))

print("| Data | Model | Eer: score | Python: score | Eer: train | Python: train | Eer: predict | Python: predict |")
print("|---|---|---:|---:|---:|---:|---:|---:|")
for name, model, language in best:
    if language != "eer":
        continue
    a, b = best[name, model, "eer"], best[name, model, "python"]
    if model == "load":
        print(f"| {name} | reading the files | | | {a[0]:.2f} | {b[0]:.2f} | | |")
    else:
        print(f"| {name} | `{model}` | {a[2]:.4f} | {b[2]:.4f} | {a[0]:.2f} | {b[0]:.2f} | {a[1]:.3f} | {b[1]:.3f} |")
