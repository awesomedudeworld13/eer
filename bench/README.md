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

Seconds; smaller is better. Over all 22 programs, Eer needs 0.76 times as long as Java (geometric mean).

| Benchmark | Eer | Java | C++ | Python | Eer/Java |
|---|---:|---:|---:|---:|---:|
| `binary_trees` | 1.26 | 1.26 | 2.74 | 76.73 | 1.00 |
| `collatz` | 0.44 | 0.78 | 0.45 | 24.64 | 0.57 |
| `fannkuch` | 2.34 | 2.34 | 2.02 | 39.99 | 1.00 |
| `fib` | 0.97 | 0.94 | 0.74 | 22.23 | 1.04 |
| `game_of_life` | 0.61 | 0.91 | 0.51 | 33.71 | 0.67 |
| `int_map` | 0.30 | 0.89 | 0.90 | 2.21 | 0.34 |
| `kmeans` | 0.60 | 0.86 | 0.47 | 38.91 | 0.69 |
| `lambdas` | 0.93 | 1.37 | 0.28 | 28.77 | 0.68 |
| `lcs` | 0.75 | 0.92 | 0.76 | 33.92 | 0.82 |
| `linked_list` | 1.28 | 1.29 | 1.39 | 10.84 | 0.99 |
| `list_sort` | 0.50 | 1.11 | 0.17 | 2.96 | 0.45 |
| `mandelbrot` | 0.75 | 0.88 | 0.77 | 26.54 | 0.85 |
| `matmul` | 0.80 | 0.71 | 0.83 | (n=100) 18.67 | 1.13 |
| `nbody` | 0.99 | 1.21 | 0.86 | 57.33 | 0.82 |
| `nqueens` | 1.71 | 2.14 | 1.77 | 19.61 | 0.80 |
| `prefix_dp` | 0.85 | 0.92 | 0.85 | 41.90 | 0.92 |
| `quicksort` | 0.89 | 1.12 | 0.85 | 32.81 | 0.79 |
| `shapes` | 0.69 | 0.97 | 0.66 | 6.01 | 0.71 |
| `sieve` | 0.68 | 0.88 | 0.66 | 19.85 | 0.77 |
| `spectral_norm` | 0.38 | 0.79 | 0.38 | 52.42 | 0.48 |
| `string_build` | 0.66 | 0.74 | 0.42 | 14.63 | 0.89 |
| `word_count` | 0.72 | 0.86 | 0.54 | 4.29 | 0.84 |

Best of 4 runs, including start-up; 12 runs for `matmul`, whose times varied most. The Python times are from one earlier run. OpenJDK 21.0.13, clang 18.1.3 and Python 3.13.18 on 4 cores of an Intel Xeon at 2.30 GHz, December 2026.

Eer is slowest compared with Java in `matmul`, for the reason given above. A `for` loop that only calculates and counts to a fixed limit checks its array indexes once, before it starts, so that the processor can work on several elements at a time. If an index may be wrong, a second version of the loop checks each one and reports it at the right moment.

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
