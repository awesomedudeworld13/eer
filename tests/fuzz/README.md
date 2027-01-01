# Random programs

Eer's rule is: if it looks like Java, it acts like Java. These scripts write random programs, run them with both, and show where the output differs. They need Python 3 and a JDK of version 21 or later, and use all processors.

```sh
python3 tests/fuzz/run.py --count 200               # Java programs, compiled by both
python3 tests/fuzz/run.py --count 200 --short       # Eer's short forms, and the plain Java they stand for
python3 tests/fuzz/run.py --short --first 42 --count 1      # only program number 42
```

The same number always gives the same program. The programs stay in `target/fuzz`. Each one is built with `-O0` and `-O2`, which also finds C code that only works by luck.

- `make.py` writes Java: numbers of all kinds with their limits, text, arrays, collections, streams, classes, switches, exceptions.
- `make_eer.py` writes each piece of code twice, such as `best .= max(x)` and `best = Math.max(best, x)`. The function `t` leaves a trace of its calls in both, so anything that runs too early, twice or not at all shows.

If a program differs, first look whether `make_eer.py` says the right thing about Eer: `sum()` of numbers that do not fit an `int` is an error, for example. `javac` has mistakes of its own in large expressions with patterns, so a few programs cannot run in Java. They are counted separately.

A mistake that is fixed gets a small program in `tests/run` or `tests/java`. `cargo test` does not run the random ones.
