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
python3 bench/operations/run.py --rounds 9          # for the table below: single runs vary a lot
python3 bench/operations/run.py --only "hash map"
```

- The best time of many rounds counts. A pause of the garbage collector in between hits neither language.
- Both must get the same results.
- Java can leave out work whose result it knows. Operations that take it less than 0.01 ms are not in the table: a `synchronized` method that only one thread calls takes 20 ns in Eer and nothing in Java.

Over 107 operations, Eer needs 0.80 times as long as Java (geometric mean), and is faster in 65. Its weak spots:

- Entering a `try` takes 2 ns, and nothing in Java. That only shows in loops that do hardly anything else.
- Java moves the nodes of a tree next to each other in memory. Eer never moves objects, so going through a large tree waits for memory more often.
- Very short tasks for other threads, such as adding up an array on all processors in 0.1 ms.
- This is Java code, in which a `List<Integer>` can hold `null`. The `List<int>` of `.eer` files needs half the memory: there, inserting at the front 20,000 times takes 10 ms instead of 26, as in Java.

The table has single operations. Programs that mix them showed more weak spots, which are smaller now but not all gone: walking through the characters of a `StringBuilder` (2 to 6 times as long as in Java), `charAt` at random places of a long text that is not ASCII (10 times), a loop with an iterator of your own (5 times), and reading an unmodifiable list (7 times, 6 ns for each item).

An object that nobody keeps, such as `new Point(x, y)` for one comparison or the iterator of a `for` loop, needs no memory from the garbage collector, and often no memory at all.

| Operation | Eer | Java | Eer/Java |
|---|---:|---:|---:|
| exceptions: through 20 calls | 0.12 | 2.43 | 0.05 |
| exceptions: throw and catch | 0.23 | 3.71 | 0.06 |
| objects: boxed numbers | 0.05 | 0.65 | 0.08 |
| array: maximum | 0.03 | 0.26 | 0.11 |
| numbers: Random | 1.55 | 9.32 | 0.17 |
| list: get and set | 0.41 | 1.75 | 0.23 |
| objects: equals and hashCode | 0.05 | 0.22 | 0.25 |
| numbers: Math.sin and cos | 1.95 | 7.75 | 0.25 |
| big: toString | 0.28 | 1.05 | 0.27 |
| big: factorial of 2000 | 0.32 | 0.91 | 0.36 |
| linked list: add and remove | 0.78 | 2.07 | 0.37 |
| stream: distinct, count | 0.70 | 1.71 | 0.41 |
| numbers: Math.exp and log | 1.41 | 3.38 | 0.42 |
| big: fibonacci | 0.52 | 1.21 | 0.43 |
| text: parseDouble | 0.31 | 0.71 | 0.43 |
| list: sort numbers | 12.82 | 29.45 | 0.44 |
| text: format | 2.27 | 4.83 | 0.47 |
| array: prefix sums | 0.40 | 0.84 | 0.47 |
| numbers: Math.pow | 2.06 | 4.36 | 0.47 |
| hash map: records as keys | 15.00 | 31.06 | 0.48 |
| tree map: put | 25.41 | 50.00 | 0.51 |
| tree set: first and remove | 27.29 | 50.45 | 0.54 |
| text: upper case | 0.10 | 0.19 | 0.55 |
| files: Scanner | 31.25 | 55.39 | 0.56 |
| big: decimals | 0.10 | 0.18 | 0.58 |
| priority queue | 25.95 | 44.24 | 0.59 |
| stream: joining | 2.35 | 3.93 | 0.60 |
| array: fill and copy | 7.45 | 12.15 | 0.61 |
| numbers: Math.floorMod, max, min | 0.89 | 1.38 | 0.64 |
| tree map: floor and ceiling | 42.67 | 65.24 | 0.65 |
| hash map: get | 1.33 | 1.99 | 0.67 |
| threads: start and join | 0.85 | 1.27 | 0.67 |
| hash set: add and contains | 5.52 | 8.04 | 0.69 |
| regex: replaceAll | 1.28 | 1.79 | 0.71 |
| regex: find | 1.74 | 2.43 | 0.71 |
| files: write a text | 0.66 | 0.91 | 0.72 |
| hash map: computeIfAbsent lists | 2.49 | 3.33 | 0.75 |
| list: add | 0.96 | 1.26 | 0.76 |
| array: sort sorted ints | 0.40 | 0.52 | 0.77 |
| array: sort arrays by lambda | 13.81 | 17.63 | 0.78 |
| text: StringBuilder doubles | 0.87 | 1.08 | 0.81 |
| text: replace | 0.06 | 0.07 | 0.81 |
| stream: filter, map, sum | 0.31 | 0.38 | 0.82 |
| hash map: put | 6.11 | 7.30 | 0.84 |
| regex: matches | 1.30 | 1.53 | 0.85 |
| list: removeIf | 1.61 | 1.90 | 0.85 |
| text: compareTo | 0.08 | 0.09 | 0.85 |
| array: grid by columns | 0.81 | 0.95 | 0.85 |
| objects: kept in an array | 0.55 | 0.65 | 0.85 |
| array: equals and hashCode | 0.85 | 0.99 | 0.85 |
| list: sort texts | 11.64 | 13.42 | 0.87 |
| array: binarySearch | 20.27 | 23.31 | 0.87 |
| list: sort by a key | 12.62 | 14.49 | 0.87 |
| objects: short-lived records | 0.24 | 0.28 | 0.88 |
| objects: interface calls | 2.15 | 2.43 | 0.88 |
| numbers: int division | 3.67 | 4.01 | 0.92 |
| enum map | 0.84 | 0.91 | 0.93 |
| text: substring | 1.49 | 1.61 | 0.93 |
| text: indexOf | 0.02 | 0.02 | 0.95 |
| list: indexOf | 6.62 | 6.81 | 0.97 |
| priority queue: arrays and lambda | 52.37 | 53.45 | 0.98 |
| hash map: texts get | 4.88 | 4.96 | 0.98 |
| numbers: Math.sqrt and abs | 5.12 | 5.17 | 0.99 |
| threads: AtomicInteger | 4.68 | 4.71 | 0.99 |
| numbers: bit counts | 0.77 | 0.77 | 1.00 |
| array: sort longs | 33.93 | 32.57 | 1.04 |
| numbers: int arithmetic | 9.39 | 9.01 | 1.04 |
| hash map: texts put | 9.81 | 9.33 | 1.05 |
| array: grid by rows | 0.27 | 0.26 | 1.05 |
| numbers: long remainder | 4.29 | 4.03 | 1.06 |
| stream: groupingBy | 2.85 | 2.68 | 1.07 |
| big: modPow | 1.47 | 1.37 | 1.07 |
| deque: loop | 2.50 | 2.34 | 1.07 |
| array: sort ints | 33.26 | 30.71 | 1.08 |
| text: parseInt | 1.32 | 1.22 | 1.08 |
| bit set | 0.95 | 0.87 | 1.09 |
| files: read all lines | 3.37 | 3.09 | 1.09 |
| array: sort doubles | 37.27 | 34.11 | 1.09 |
| deque: queue | 0.93 | 0.84 | 1.10 |
| array: breadth-first search | 3.45 | 3.12 | 1.10 |
| files: BufferedReader and StringTokenizer | 9.59 | 8.55 | 1.12 |
| text: StringBuilder numbers | 2.29 | 2.00 | 1.15 |
| text: split with a regex | 1.59 | 1.39 | 1.15 |
| text: split at a character | 0.77 | 0.65 | 1.18 |
| text: + in a loop | 1.92 | 1.62 | 1.19 |
| hash map: merge | 7.10 | 5.90 | 1.20 |
| objects: pattern switch | 0.21 | 0.17 | 1.22 |
| text: charAt loop | 0.05 | 0.04 | 1.23 |
| text: + of parts | 0.78 | 0.63 | 1.24 |
| text: StringBuilder reverse | 0.17 | 0.13 | 1.25 |
| objects: search tree | 11.83 | 9.31 | 1.27 |
| text: join | 0.39 | 0.31 | 1.28 |
| stream: map, toList | 1.04 | 0.81 | 1.29 |
| text: trim and equals | 0.12 | 0.09 | 1.33 |
| hash map: loop | 0.50 | 0.37 | 1.34 |
| text: toCharArray and new String | 1.62 | 1.15 | 1.41 |
| objects: lambdas | 3.51 | 2.34 | 1.50 |
| threads: ConcurrentHashMap | 6.14 | 3.87 | 1.59 |
| array: grid neighbours | 2.38 | 1.45 | 1.64 |
| stream: sorted | 12.49 | 7.32 | 1.71 |
| text: contains | 0.22 | 0.12 | 1.78 |
| threads: pool of small tasks | 1.19 | 0.55 | 2.14 |
| stream: flatMap | 1.06 | 0.42 | 2.56 |
| list: insert at the front | 26.01 | 10.02 | 2.59 |
| tree map: loop | 2.03 | 0.66 | 3.10 |
| stream: parallel sum | 0.79 | 0.10 | 7.88 |
| exceptions: try without any | 2.33 | 0.24 | 9.71 |

Milliseconds; OpenJDK 21 and clang 18 on 4 cores of an Intel Xeon at 2.30 GHz, January 2027.
