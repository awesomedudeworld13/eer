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

# Operations

The programs above include Java's start-up. `operations/Main.java` leaves it out: it times 108 everyday operations one by one, in the same process, after Java had time to compile each of them. This shows where Eer is slow.

```
python3 bench/operations/run.py                     # about five minutes
python3 bench/operations/run.py --only "hash map"
```

- The best time of many rounds counts. A pause of the garbage collector in between hits neither language.
- Both must get the same results.
- Java can leave out work whose result it knows. Operations that take it less than 0.01 ms are not in the table: a `synchronized` method that only one thread calls takes 20 ns in Eer and nothing in Java.

Over 107 operations, Eer needs 0.92 times as long as Java (geometric mean), and is faster in 55. Its weak spots:

- Entering a `try` takes 2 ns, and nothing in Java. That only shows in loops that do hardly anything else.
- Java moves the nodes of a tree next to each other in memory. Eer never moves objects, so going through a large tree waits for memory more often.
- Very short tasks for other threads, such as adding up an array on all processors in 0.1 ms.
- This is Java code, in which a `List<Integer>` can hold `null`. The `List<int>` of `.eer` files needs half the memory: there, inserting at the front 20,000 times takes 10 ms instead of 26, as in Java.

An object that nobody keeps, such as `new Point(x, y)` for one comparison or the iterator of a `for` loop, needs no memory from the garbage collector, and often no memory at all.

| Operation | Eer | Java | Eer/Java |
|---|---:|---:|---:|
| exceptions: through 20 calls | 0.12 | 2.40 | 0.05 |
| exceptions: throw and catch | 0.23 | 3.49 | 0.07 |
| objects: boxed numbers | 0.05 | 0.70 | 0.07 |
| numbers: Random | 1.55 | 9.13 | 0.17 |
| numbers: Math.sin and cos | 1.95 | 7.75 | 0.25 |
| array: maximum | 0.07 | 0.26 | 0.27 |
| big: toString | 0.28 | 0.97 | 0.29 |
| list: get and set | 0.52 | 1.67 | 0.31 |
| linked list: add and remove | 0.78 | 2.10 | 0.37 |
| stream: distinct, count | 0.67 | 1.74 | 0.38 |
| big: factorial of 2000 | 0.30 | 0.75 | 0.40 |
| objects: equals and hashCode | 0.09 | 0.22 | 0.42 |
| numbers: Math.exp and log | 1.46 | 3.36 | 0.43 |
| list: sort numbers | 12.99 | 29.04 | 0.45 |
| text: format | 2.27 | 4.80 | 0.47 |
| big: fibonacci | 0.56 | 1.19 | 0.48 |
| numbers: Math.pow | 2.07 | 4.32 | 0.48 |
| hash map: records as keys | 14.41 | 29.64 | 0.49 |
| tree map: put | 24.49 | 48.58 | 0.50 |
| stream: joining | 2.25 | 4.41 | 0.51 |
| tree set: first and remove | 26.83 | 47.23 | 0.57 |
| priority queue | 25.14 | 43.86 | 0.57 |
| big: decimals | 0.10 | 0.17 | 0.63 |
| files: Scanner | 32.73 | 50.33 | 0.65 |
| list: add | 0.81 | 1.22 | 0.66 |
| tree map: floor and ceiling | 41.82 | 62.31 | 0.67 |
| threads: start and join | 0.91 | 1.26 | 0.72 |
| array: prefix sums | 0.55 | 0.74 | 0.74 |
| hash map: computeIfAbsent lists | 2.43 | 3.22 | 0.75 |
| array: fill and copy | 8.00 | 10.33 | 0.77 |
| array: sort arrays by lambda | 13.58 | 17.21 | 0.79 |
| files: write a text | 0.74 | 0.92 | 0.80 |
| hash map: put | 5.85 | 7.32 | 0.80 |
| text: StringBuilder doubles | 0.86 | 1.06 | 0.81 |
| stream: filter, map, sum | 0.30 | 0.37 | 0.81 |
| hash set: add and contains | 6.25 | 7.62 | 0.82 |
| text: compareTo | 0.08 | 0.10 | 0.83 |
| hash map: get | 1.58 | 1.89 | 0.83 |
| deque: queue | 0.94 | 1.13 | 0.83 |
| list: sort by a key | 12.42 | 14.33 | 0.87 |
| text: parseInt | 0.98 | 1.13 | 0.87 |
| array: grid by columns | 0.82 | 0.94 | 0.87 |
| list: sort texts | 11.32 | 12.96 | 0.87 |
| objects: short-lived records | 0.24 | 0.28 | 0.87 |
| text: substring | 1.42 | 1.62 | 0.88 |
| objects: kept in an array | 0.56 | 0.64 | 0.88 |
| array: binarySearch | 19.53 | 22.11 | 0.88 |
| objects: interface calls | 2.14 | 2.39 | 0.89 |
| array: equals and hashCode | 0.85 | 0.95 | 0.90 |
| priority queue: arrays and lambda | 50.16 | 54.16 | 0.93 |
| array: sort sorted ints | 0.46 | 0.49 | 0.93 |
| numbers: int division | 3.67 | 3.91 | 0.94 |
| hash map: texts get | 4.69 | 4.85 | 0.97 |
| text: upper case | 0.18 | 0.19 | 0.99 |
| threads: AtomicInteger | 4.68 | 4.70 | 1.00 |
| text: indexOf | 0.02 | 0.02 | 1.00 |
| list: removeIf | 1.88 | 1.88 | 1.00 |
| hash map: texts put | 9.33 | 9.30 | 1.00 |
| numbers: Math.sqrt and abs | 5.12 | 4.99 | 1.03 |
| regex: find | 2.42 | 2.35 | 1.03 |
| numbers: Math.floorMod, max, min | 1.43 | 1.38 | 1.04 |
| deque: loop | 2.43 | 2.32 | 1.05 |
| array: sort longs | 33.31 | 31.45 | 1.06 |
| numbers: int arithmetic | 9.36 | 8.77 | 1.07 |
| big: modPow | 1.47 | 1.36 | 1.08 |
| bit set | 0.94 | 0.87 | 1.09 |
| numbers: long remainder | 4.29 | 3.92 | 1.09 |
| array: breadth-first search | 3.35 | 3.04 | 1.10 |
| stream: groupingBy | 2.85 | 2.57 | 1.11 |
| array: sort ints | 32.92 | 29.38 | 1.12 |
| list: indexOf | 7.86 | 7.00 | 1.12 |
| array: sort doubles | 36.84 | 32.45 | 1.14 |
| text: + in a loop | 1.75 | 1.53 | 1.14 |
| array: grid by rows | 0.30 | 0.26 | 1.16 |
| text: StringBuilder numbers | 2.18 | 1.86 | 1.17 |
| text: split at a character | 0.76 | 0.64 | 1.19 |
| hash map: merge | 7.01 | 5.90 | 1.19 |
| files: read all lines | 3.28 | 2.76 | 1.19 |
| text: join | 0.38 | 0.32 | 1.21 |
| regex: matches | 1.81 | 1.49 | 1.21 |
| objects: pattern switch | 0.21 | 0.17 | 1.25 |
| objects: search tree | 11.57 | 8.97 | 1.29 |
| stream: map, toList | 1.06 | 0.79 | 1.36 |
| text: trim and equals | 0.12 | 0.08 | 1.40 |
| hash map: loop | 0.53 | 0.37 | 1.44 |
| text: toCharArray and new String | 1.62 | 1.11 | 1.46 |
| array: grid neighbours | 2.14 | 1.47 | 1.46 |
| objects: lambdas | 3.51 | 2.34 | 1.50 |
| regex: replaceAll | 3.02 | 1.91 | 1.58 |
| text: charAt loop | 0.07 | 0.04 | 1.72 |
| stream: sorted | 12.36 | 7.13 | 1.73 |
| text: parseDouble | 1.27 | 0.69 | 1.84 |
| files: BufferedReader and StringTokenizer | 16.89 | 8.90 | 1.90 |
| enum map | 2.38 | 1.23 | 1.93 |
| text: split with a regex | 2.64 | 1.34 | 1.96 |
| numbers: bit counts | 1.52 | 0.77 | 1.98 |
| text: + of parts | 1.24 | 0.62 | 1.99 |
| text: StringBuilder reverse | 0.29 | 0.12 | 2.31 |
| threads: ConcurrentHashMap | 9.29 | 3.80 | 2.44 |
| stream: flatMap | 1.08 | 0.43 | 2.51 |
| list: insert at the front | 25.90 | 10.02 | 2.59 |
| text: contains | 0.32 | 0.12 | 2.62 |
| text: replace | 0.28 | 0.07 | 3.82 |
| threads: pool of small tasks | 2.18 | 0.54 | 4.01 |
| tree map: loop | 2.82 | 0.65 | 4.31 |
| stream: parallel sum | 1.05 | 0.11 | 9.18 |
| exceptions: try without any | 2.33 | 0.24 | 9.72 |

Milliseconds; OpenJDK 21 and clang 18 on 4 cores of an Intel Xeon at 2.30 GHz, December 2026.
