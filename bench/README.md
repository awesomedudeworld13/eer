# Benchmarks

Twenty-two small programs, each written in Java, C++ and Python with the same algorithm and the same data. Eer compiles the very same `.java` files that `javac` does.

## Running them

```
python3 bench/run.py                            # everything
python3 bench/run.py --langs eer,java,cpp       # without Python: a few minutes
python3 bench/run.py --only fib,lambdas --runs 3
```

| Option | Meaning |
|---|---|
| `--only a,b` | only these benchmarks |
| `--langs eer,java,cpp,python` | only these languages |
| `--runs N` | how often to run each program (default 5) |
| `--python-runs N` | how often to run the Python programs (default: like `--runs`) |
| `--eer PATH` | the Eer compiler (default `target/release/eer`) |
| `--markdown` | print a Markdown table |

One round of all Python programs takes about ten minutes, so `--python-runs 1` saves most of the waiting.

You need a JDK, Python 3 and a C++ compiler: `clang++` if there is one, else `g++`, or the one named in `CXX`. The compiled programs go to `bench/out/`.

## What is measured

The table shows the wall-clock time from starting a program to its exit, in seconds, best of all runs. The languages take turns, so that a slow moment of the machine does not hit just one of them.

Close other programs first. They slow Java down the most, because it uses several cores. If they were busy during the run, the lines below the table say so.

All languages must print the same text. A program that prints something else, crashes or does not compile gets a `-`, with the reason below the table.

Keep this in mind when you compare:

- **Java's time includes start-up and warm-up.** The virtual machine takes about 0.04 s to start, and Java compiles hot code while it runs. Together this costs up to 0.2 s here. In a program that runs for hours it no longer counts.
- **Java uses more than one core.** Its compiler and garbage collector work in the background. The table shows wall-clock time, so it does not count that extra work.
- **Java compiles for the processor it runs on.** C++ is built with plain `-O2`, which works on any x86-64 processor and so uses shorter vector instructions. This matters most in `matmul`.
- **The C++ is ordinary C++, not Java in C++ syntax.** It keeps objects inside a vector where Java keeps references (`list_sort`), and it makes a copy of a function for each lambda passed to it (`lambdas`).
- **Python runs `matmul` with n = 100,** because n = 200 would take it about two minutes. The table shows the smaller size next to the time.

## Results

Seconds; smaller is better. Over all 22 programs, Eer needs 0.79 times as long as Java (geometric mean).

| Benchmark | Eer | Java | C++ | Python | Eer/Java |
|---|---:|---:|---:|---:|---:|
| `binary_trees` | 1.04 | 0.98 | 2.25 | 76.73 | 1.06 |
| `collatz` | 0.43 | 0.76 | 0.44 | 24.64 | 0.57 |
| `fannkuch` | 2.32 | 2.27 | 1.98 | 39.99 | 1.02 |
| `fib` | 0.93 | 0.88 | 0.63 | 22.23 | 1.06 |
| `game_of_life` | 0.56 | 0.80 | 0.46 | 33.71 | 0.69 |
| `int_map` | 0.22 | 0.56 | 0.36 | 2.21 | 0.40 |
| `kmeans` | 0.52 | 0.65 | 0.42 | 38.91 | 0.79 |
| `lambdas` | 0.95 | 1.21 | 0.29 | 28.77 | 0.78 |
| `lcs` | 0.55 | 0.75 | 0.53 | 33.92 | 0.74 |
| `linked_list` | 1.26 | 1.28 | 1.43 | 10.84 | 0.98 |
| `list_sort` | 0.33 | 0.68 | 0.15 | 2.96 | 0.48 |
| `mandelbrot` | 0.75 | 0.83 | 0.76 | 26.54 | 0.90 |
| `matmul` | 0.79 | 0.71 | 0.82 | (n=100) 18.67 | 1.12 |
| `nbody` | 0.82 | 1.03 | 0.80 | 57.33 | 0.80 |
| `nqueens` | 1.67 | 2.05 | 1.58 | 19.61 | 0.81 |
| `prefix_dp` | 0.76 | 0.83 | 0.73 | 41.90 | 0.92 |
| `quicksort` | 0.91 | 1.11 | 0.85 | 32.81 | 0.82 |
| `shapes` | 0.71 | 0.96 | 0.66 | 6.01 | 0.74 |
| `sieve` | 0.63 | 0.84 | 0.63 | 19.85 | 0.75 |
| `spectral_norm` | 0.38 | 0.77 | 0.38 | 52.42 | 0.49 |
| `string_build` | 0.84 | 0.70 | 0.42 | 14.63 | 1.20 |
| `word_count` | 0.65 | 0.78 | 0.47 | 4.29 | 0.84 |

Best of 4 runs, for Python one run, including start-up. OpenJDK 21.0.13, clang 18.1.3 and Python 3.13.18 on 4 cores of an Intel Xeon at 2.30 GHz, December 2026.

Eer is slowest compared with Java in `string_build`, and in `matmul` for the reason given above. A `for` loop that only calculates and counts to a fixed limit checks its array indexes once, before it starts, so that the processor can work on several elements at a time. If an index may be wrong, a second version of the loop checks each one and reports it at the right moment.

## The programs

Each program takes its size as an optional argument.

| Name | What it does | Size |
|---|---|---|
| `binary_trees` | builds and walks short-lived trees: allocation and garbage collection | depth 19 |
| `collatz` | longest Collatz chain: `long` arithmetic | 3,000,000 numbers |
| `fannkuch` | flips the front of all permutations: small `int` arrays | 11 cards |
| `fib` | naive recursion | 42 |
| `game_of_life` | counts neighbours on a 500 x 500 `int` grid | 200 generations |
| `int_map` | `HashMap<Integer, Integer>`: inserts, lookups, updates, removals | 1,000,000 inserts |
| `kmeans` | clustering on `double[]`: nested loops as in machine learning | 150,000 points |
| `lambdas` | passes many different lambdas to the same methods: curves, arrays, model training | 20,000 rounds |
| `lcs` | longest common subsequence: `charAt` and a 2-D `int` table | 2000 letters |
| `linked_list` | inserts into and removes from a sorted linked list | 20,000 nodes |
| `list_sort` | sorts an `ArrayList` of objects with comparators, then scans it | 1,000,000 objects |
| `mandelbrot` | counts iterations: a tight loop on `double` | 1600 x 1600 points |
| `matmul` | 500 products of `double[][]` matrices, loops in i-k-j order | 200 x 200 |
| `nbody` | planets pulling on each other: `double` fields of objects | 20,000,000 steps |
| `nqueens` | backtracking with `boolean` arrays | 14 queens |
| `prefix_dp` | knapsack and counting with prefix sums on `int[]` and `long[]` | 150,000 totals |
| `quicksort` | hand-written quicksort on `int[]` | 10,000,000 numbers |
| `shapes` | abstract methods of five subclasses: virtual dispatch | 15,000 rounds |
| `sieve` | sieve of Eratosthenes on `boolean[]`, 20 times | 10,000,000 |
| `spectral_norm` | division and addition of `double` | 3000 x 3000 matrix |
| `string_build` | `StringBuilder`, `indexOf`, `substring`, `hashCode` | 6000 logs |
| `word_count` | counts words in a `HashMap<String, Integer>` | 5,000,000 words |

To add one, put `name.java`, `name.cpp` and `name.py` in the three folders. Its Java class must be called `Main`.
