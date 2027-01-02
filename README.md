# Eer

Eer is a Java-like programming language that compiles to native code. If you know Java, you already know most of it, and you write less of it. What it is about:

- **Speed.** Programs start at once and need no virtual machine. Over 22 [benchmarks](bench/README.md#results), Eer takes 0.76 times as long as Java.
- **Shorter code.** `sort(people, p -> p.age)`, `map[word]++`, `reverse(list)`, `readFile("a.txt")`: what takes a helper class or a chain of calls in Java is [one call](#where-it-differs-from-java) here.
- **Hardware access.** Inside an `unsafe` block you get raw pointers, inline assembly and direct calls into C.
- **Better lambdas.** Functions have their own types, and lambdas can do more than in Java.
- **`print()` and `input()`.** They work with any type, and as many values as you like.

> **Status: early.** Functions, classes, generics, lambdas, enums, records, `switch`, exceptions with stack traces, collections, streams, numbers of any size, files, regular expressions, garbage collection, hardware access and threads work today. The [roadmap](#roadmap) shows how far along Eer is.

## Install

On Linux, with an x86-64 processor from 2009 or later or an ARM64 one, or in WSL:

```sh
curl -fsSL https://raw.githubusercontent.com/awesomedudeworld13/eer/main/install.sh | sh
```

This puts `eer` into `~/.local/bin`. It needs clang or gcc; if there is none, the installer says how to get one.

On Windows 10 or 11, in PowerShell:

```powershell
irm https://raw.githubusercontent.com/awesomedudeworld13/eer/main/install.ps1 | iex
```

This puts Eer into `%LOCALAPPDATA%\Eer`, together with the C compiler that it needs ([llvm-mingw](https://github.com/mstorsjo/llvm-mingw), a download of 190 MB). Programs made with `eer build` run on any Windows 10 or 11, without Eer.

No administrator rights are needed on either system, and the same command brings Eer up to date later. To build it yourself, get [Rust](https://rustup.rs) and clone the repository. Then run `./install.sh` in it, or on Windows `cargo build --release`.

Now put this into `hello.eer`, and run `eer hello.eer`:

```java
void main() {
    print("Hello!");
}
```

Then go on with one of these:

- **New to programming?** [Learn Eer step by step](docs/tutorial.md)
- **You know Java?** [Cheat sheet](docs/cheat-sheet.md): everything that is new, on one page

### VS Code

The [extension](editors/vscode/README.md) suggests what you can write next, underlines mistakes while you type, explains names under the mouse, finds all uses of a name (Shift+F12), changes it everywhere (F2), and has a Run button and a [debugger](docs/debugger.md): stop at any line, go on step by step, and look at all variables. Download `eer.vsix` from the [newest version](https://github.com/awesomedudeworld13/eer/releases/tag/latest), and install it with "Extensions: Install from VSIX..." in the command palette, or in a terminal:

```sh
curl -fLO https://github.com/awesomedudeworld13/eer/releases/download/latest/eer.vsix
code --install-extension eer.vsix
```

### Other commands

`eer build` makes an executable, `eer check` only looks for mistakes, and `eer emit-c` shows the generated C. To remove Eer, delete `~/.local/bin/eer` and `~/.cache/eer`, or on Windows `%LOCALAPPDATA%\Eer`.

## What it looks like

```java
void main() {
    print("fib(30) =", fib(30));

    Animal pet = new Dog("Rex");
    print(pet.speak());
}

int fib(int n) {
    if (n < 2) return n;
    return fib(n - 1) + fib(n - 2);
}

class Animal {
    protected String name;

    Animal(String name) { this.name = name; }

    String speak() { return "..."; }
}

class Dog extends Animal {
    Dog(String name) { super(name); }

    @Override
    String speak() { return name + " says woof"; }
}
```

`input()` reads what someone types, as whatever type you need:

```java
int age = input("How old are you? ");           // asks again if it is no number
String name = input("And your name? ");         // a whole line
double[] sizes = input("Three sizes: ");        // "1.5 2 3" on one line
input.readFile("data.txt");                    // from now on, all of this comes from a file
```

Lambdas go further than Java's. A function type is written like the lambda itself, and you call it directly:

```java
(double, double) -> double loss = (y, p) -> (y - p) * (y - p);
print(loss(3.0, 2.5));

int calls = 0;
(int) -> int fact = n -> {
    calls++;                                // may change captured variables
    return n <= 1 ? 1 : n * fact(n - 1);    // may call itself
};
```

[`multithread(images, image -> resize(image))`](docs/threads.md) runs a lambda on all processors.

Hardware access goes in an `unsafe` block (see the [guide](docs/hardware.md)):

```java
struct Uart {
    volatile uint data;
    volatile uint status;
}

void send(char c) {
    unsafe {
        Uart* uart = (Uart*) 0x1000_0000;
        while ((uart.status & 1) == 0) { }
        uart.data = c;
    }
}
```

`unsafe` code can also contain assembly, call C functions, and manage memory by itself:

```java
@Link("m") native double cbrt(double x);        // a C function

unsafe {
    int* squares = (int*) Memory.allocate(10 * sizeof(int));
    for (int i < 10) squares[i] = i * i;
    Atomic.add(&squares[3], 1);
    Memory.free(squares);
    asm("cpuid" : "=a"(id) : "a"(0) : "ebx", "ecx", "edx");
}
```

## Where it differs from Java

This is the short list. [From Java 26 to Eer](docs/java.md) goes through all packages: what is replaced, what is left out, and what works as before.

| | Java | Eer |
|---|---|---|
| A program starts with | `public static void main(String[] args)` in a class | `void main()` |
| Words before a declaration | `public`, `static`, `throws`, `@SuppressWarnings` | None of them: everything is public that is not `private` |
| Imports | `import java.util.*;` | None: the library is always there |
| Compiles to | Bytecode for a virtual machine | Native code |
| Numbers | `byte short int long float double`, and classes for large ones | `byte int long double bigint decimal`, all with `+ - * /` ([more](docs/numbers.md)) |
| Generics | `List<Integer>` stores objects | `List<int>` stores plain integers |
| Arrays of a type parameter | Need a cast | `new T[10]`; and `default(T)` is what its elements start with |
| `HashMap` and `HashSet` | Any order | The order in which things were added |
| Text | `String`, and `StringBuilder` for changes | `String`, and `string` that can change: `s += "!"; s[0] = 'J';` ([more](docs/text.md)) |
| The characters of a text | `for (char c : s.toCharArray())` | `for (char c : s)` ([more](docs/text.md)) |
| Parts of a record | `p.score()`; `p.score` only in the same outer class | `p.score` or `p.score()` |
| Input | `new Scanner(System.in).nextInt()` | `int n = input();` ([more](docs/input.md)) |
| Input of many values | a loop with `nextInt()` for each part of each object | `Planet[] planets = input(n);`, `String[] maze = input(rows);` ([more](docs/input.md#many-at-once)) |
| Files | `Files.readString(Path.of("a.txt"))` | `readFile("a.txt")` ([more](docs/files.md)) |
| JSON | a library such as Gson or Jackson | `toJson(player)`, `Player p = fromJson(text)` ([more](docs/json.md)) |
| Web requests | `HttpClient`, `HttpRequest.newBuilder()`, `BodyHandlers` | `fetch("https://...").text()` ([more](docs/web.md)) |
| A web server | `HttpServer`, `HttpExchange`, streams, or a framework | `serve(8080, request -> "Hello!")` ([more](docs/web-server.md)) |
| Numbers from text | `Integer.parseInt(text)` | `text.toInt()`, or `text.toInt(0)` in case it is none ([more](docs/numbers.md#numbers-from-text)) |
| Random numbers | `new Random().nextInt(6) + 1` | `random(1, 6)` ([more](docs/numbers.md#random-numbers)) |
| In the background | `Executors.newFixedThreadPool(4)`, `CompletableFuture.supplyAsync(...)` | `start(() -> load())`, `new Pool(4)` ([more](docs/threads.md#in-the-background)) |
| All processors | `ForkJoinPool`, `parallelStream()` | `multithread(images, i -> resize(i));` ([more](docs/threads.md)) |
| Lists and maps | `list.get(0)`, `map.put(key, 1)` | Also `list[0]` and `map[key] = 1` |
| Sorting | `list.sort(Comparator.comparing(p -> p.age()))` | `list.sort(p -> p.age())` or `sort(list, p -> p.age())`; `list.sort()` for the usual order ([more](docs/collections.md)) |
| A new record where its type is known | `queue.add(new Way(to, length));` | `queue.add([to, length]);` ([more](docs/collections.md#records-from-values)) |
| A list with values | `new ArrayList<>(List.of(1, 2, 3))` | `[1, 2, 3]`; also for sets and arrays: `int[] a = [1, 2];` ([more](docs/collections.md#lists-with-values)) |
| An array as an argument | `queue.add(new int[] {r, c})` | `queue.add([r, c])` |
| Changing a variable with a function | `name = name.trim();`, `best = Math.max(best, x);` | `name .= trim();`, `best .= max(x);` ([more](docs/text.md#keep-the-result)) |
| Comparing several values | `a > 0 && b > 0 && c > 0`, `x == left \|\| x == right` | `all(a, b, c) > 0`, `x == any(left, right)` ([more](docs/numbers.md#comparing-several-values)) |
| Passing a function on | `people.filter(p -> isAdult(p) && !isBanned(p))` | `people.filter(isAdult && !isBanned)` ([more](docs/references.md#functions-as-values)) |
| Dynamic programming | a recursive method, an array for the results, and a check in front | `memo (int) -> long fib = n -> n < 2 ? n : fib(n - 1) + fib(n - 2);` ([more](docs/references.md#lambdas-that-remember)) |
| Shortest ways | a queue, an array of distances and a loop; with costs a `PriorityQueue` | `var steps = search(start, v -> next[v]);` ([more](docs/references.md#shortest-ways)) |
| Neighbours in a grid | arrays of directions, and `if (r >= 0 && r < rows && c >= 0 && c < columns)` | `for (Cell next : around(grid, cell))`, `grid[next]` ([more](docs/collections.md#grids)) |
| Lists in a map | `roads.computeIfAbsent(a, k -> new ArrayList<>()).add(b)` | `roads[a].add(b)` ([more](docs/collections.md#count)) |
| Arrays that start with something | `int[] far = new int[n]; Arrays.fill(far, -1);`, a loop for an array of lists | `new int[n](-1)`, `new ArrayList<int>[n]()` ([more](docs/collections.md#arrays)) |
| Two lists together | a loop over positions, or `IntStream.range(0, n).map(i -> a[i] * b[i]).sum()` | `sum(each a * each b)` ([more](docs/collections.md#calculate-with-whole-lists)) |
| Maps with values | `Map.of("a", 1, "b", 2)`, which cannot change | `["a": 1, "b": 2]` ([more](docs/collections.md#maps-with-values)) |
| Certain values | `int fib(int n) { if (n == 0) return 0; ... }` | `int fib(0) -> 0;` above `int fib(int n) -> ...;` ([more](docs/references.md#cases-for-certain-values)) |
| Calculated numbers | `Math.abs(total - 0.3) <= 1e-9` | `total == 0.3 within 1e-9` ([more](docs/numbers.md#nearly-equal)) |
| Assigning and testing in one step | `if (d < dist[v]) { dist[v] = d; queue.add(v); }` | `if (changed(dist[v] .= min(d))) queue.add(v);` ([more](docs/text.md#did-it-change)) |
| A number that may be missing | `Integer age = null;` | `int? age = null;` ([more](docs/numbers.md#numbers-that-may-be-missing)) |
| What to use instead of `null` | `name != null ? name : "nobody"` | `name ?? "nobody"`; `name ??= "nobody"` keeps it ([more](docs/numbers.md#null)) |
| Going on only if there is something | `user != null ? user.boss : null`, `if (user != null) user.save();` | `user?.boss`, `user?.save();` |
| Until nothing is left | `while (!queue.isEmpty()) { int x = queue.poll(); ... }`, `while ((line = in.readLine()) != null)` | `while (int x = queue.poll())`, `while (String line = input())` ([more](docs/numbers.md#null)) |
| Going through a map | `for (var e : map.entrySet())` with `e.getKey()` and `e.getValue()` | `for (String key, int value : map)` ([more](docs/collections.md)) |
| Counting with a loop | `for (int i = 0; i < n; i++)`, `for (int i = n - 1; i >= 0; i--)` | `for (int i < n)`, `for (n > int i >= 0)` ([more](docs/numbers.md#counting-loops)) |
| Going through a list with the position | A `for` loop with `get(i)` | `for (int i, String name : names)` |
| Something n times | `while (n-- > 0) { ... }` | `repeat (n) { ... }` ([more](docs/numbers.md#counting-loops)) |
| Counting | `map.merge(word, 1, Integer::sum)` | `map[word]++` |
| Chains | `list.stream().filter(f).map(g).toList()`, `IntStream.range(0, n)` | `list.filter(f).map(g)`, `range(n)`; also `take`, `distinct`, `flatten`, `find` and more, all in one loop ([more](docs/collections.md#chains)) |
| Grouping | `list.stream().collect(Collectors.groupingBy(p -> p.city()))` | `list.groupBy(p -> p.city)`; also `list.any(...)`, `list.all(...)`, `list.toIntArray()` |
| The largest `int` | `Integer.MAX_VALUE` | `int.max`; also `int.min`, `double.infinity`, `double.nan` ([more](docs/numbers.md#limits-and-functions)) |
| What a value is | `Character.isDigit(c)`, `Integer.toString(n, 2)` | `c.isDigit()`, `n.toString(2)` |
| Sorting by several keys | `Comparator.comparing(Person::age).thenComparing(Person::name)` | `sort(people, p -> [p.age, p.name])` ([more](docs/collections.md#sort-by-a-value)) |
| Time, environment | `System.nanoTime()`, `System.getenv("HOME")` | `nanos()`, `millis()`, `env("HOME")` |
| Everyday functions | `Math.max(a, b)`, `Arrays.stream(a).sum()`, `Collections.reverse(list)`, `Arrays.equals(a, b)` | `max(a, b)`, `sum(a)`, `reverse(list)`, `equal(a, b)` ([more](docs/collections.md)) |
| Dates | `LocalDate.now()`, `a.isBefore(b)`, `LocalDate.parse(s, DateTimeFormatter.ofPattern("dd.MM.yyyy"))` | `today()`, `a < b`, `LocalDate.parse(s, "dd.MM.yyyy")` ([more](docs/dates.md)) |
| Timers | `new Timer().schedule(new TimerTask() { public void run() { ... } }, 500)` | `after(500, () -> ...)`, `every(1000, () -> ...)` ([more](docs/threads.md#later-or-again-and-again)) |
| Rounding, Base64 | `Math.round(x * 100) / 100.0`, `Base64.getEncoder().encodeToString(bytes)` | `round(x, 2)`, `Base64.encode(bytes)` |
| Function types | `Runnable`, `Function<A, B>`, `IntUnaryOperator` and 40 more, called as `f.apply(x)` | `(int) -> int`, called as `f(x)` |
| Functions inside functions | Not possible | `int twice(int x) { return 2 * x; }` in the middle of another one; it sees the variables around it |
| Output that stays on the line | `System.out.print(x)` | `printf(x)`; `print(x)` ends the line |
| Formatted output | `System.out.printf("%.2f\n", x)` | `printf("%.2f\n", x)` |
| Captured variables | Must never change | Can change |
| Exceptions | `ArrayIndexOutOfBoundsException`; many must be declared with `throws` | `IndexException` ([more](docs/java.md#exceptions)); none are declared, `throw "no money left";` throws one, and `catch (e)` catches any |
| Changing a variable of the caller | Not possible | `void swap(int& a, int& b)`, and `for (auto& x : list) x *= 2;` ([more](docs/references.md)) |
| Constructors | Never inherited | Inherited by a class that writes none |
| `==` on strings | Compares references | Compares the text |
| Function parameters | By position | Also by name and with defaults: `connect(port = 8080)` |
| Fields of a new object | Set one by one after `new` | Also in one go: `new Player(score = 10)` sets the field `score` |
| Operators | Fixed | A class can define its own, such as `a + b` for vectors |
| Value types | Primitives only | Also `struct`, with a fixed memory layout, and arrays stored in place: `int data[16]` ([more](docs/hardware.md)) |

## Design

| Question | Decision | Reason |
|---|---|---|
| What is the compiler written in? | Rust, with no dependencies | Safe, fast, and its enums and pattern matching suit compilers |
| How does it reach Java's speed? | It emits C and calls clang or gcc | Decades of optimiser work for free, and assembly and C calls come naturally |
| How do generics work? | A specialised copy per type | No boxing and no casts at run time |
| How do wildcards work? | A `List<?>` can be a `List<int>` or a `List<String>`; calls convert values as needed | Only code that uses `?` pays for it |
| Who frees memory? | A garbage collector, unless you use `unsafe` | Easy by default, manual control when you need it |
| What happens on a mistake? | Exceptions for bad indexes, `null` and division by zero | A clear error with a line number instead of silent corruption |

```
Hello.eer ──> eer compiler (Rust) ──> C ──> clang/gcc ──> native program
                    ▲                              ▲
          standard library (Eer)            runtime (C): GC, strings, I/O
```

## Roadmap

- [x] 1. Design
- [x] 2. Compiler core: hello world, variables, loops, functions
- [x] 3. Classes: inheritance, interfaces, generics, garbage collection
- [x] 4. Hardware access: structs, pointers, assembly, C calls
- [x] 5. Lambdas and the standard library: collections, streams, strings, math, files
- [x] 6. Speed: over 22 [benchmarks](bench/README.md#results), Eer takes 0.76 times as long as Java
- [x] 7. Threads: `synchronized`, pools, futures and concurrent collections
- [x] 8. Wildcard types: `List<?>`, `Map<String, ? extends Shape>`, `instanceof Map<?, ?>`
- [x] 9. `input()`, fewer and better number types: `bigint` and `decimal`; `short` and `float` only for hardware
- [x] 10. Arrays stored in place: `byte name[16]` in structs, objects and variables
- [x] 11. `string`: text that can change, and that copies like a number
- [x] 12. `multithread(...)`: any work on all processors with one call
- [x] 13. `readFile`, `writeFile` and others: [files](docs/files.md) with one call each
- [x] 14. `text.toInt()` and `random(1, 6)`
- [x] 15. Shorter ways to [sort, count and calculate](docs/collections.md)
- [x] 16. [Dates and times](docs/dates.md)
- [x] 17. Timers, `round(x, 2)`, `Base64`, `UUID`, `Properties`, `DecimalFormat` and many rarer methods of Java
- [x] 18. `parallelStream()` on all processors, faster `bigint` and `decimal`
- [x] 19. `auto`, `auto&` and [references](docs/references.md) as in C++
- [x] 20. [Programs with several files](docs/projects.md): classes of the same folder without an import, `import shapes.*;`, `import static`, and whole Java projects with packages
- [x] 21. [JSON](docs/json.md): `toJson(player)` and `Player p = fromJson(text)`, for any class
- [x] 22. [Web requests](docs/web.md): `fetch("https://...")`, which also sends and reads JSON
- [x] 23. [A web server](docs/web-server.md): `serve(8080, request -> players)`, or a `WebServer` with several addresses
- [x] 24. [Installing](#install) with one command, and tests on GitHub for every push
- [x] 25. [An extension for VS Code](editors/vscode/README.md): colors, mistakes while you type, and a Run button
- [x] 26. Suggestions, explanations and help with calls while you type
- [x] 27. [A debugger](docs/debugger.md): breakpoints with conditions, single steps, and all variables, also in lambdas and threads
- [x] 28. [Contest problems](examples/contests/README.md): 81 from USACO, ICPC and UIL, with two whole seasons of USACO Platinum and two whole ICPC regionals, with times and how each was checked
- [x] 29. Larger programs: [questions in SQL about CSV files](examples/query/README.md), [a game in the terminal](examples/dungeon/README.md), [an interpreter for a small JavaScript](examples/script/README.md), and [a board for tasks in the browser](examples/board/README.md)
- [x] 30. Finding all uses of a name, and changing it in all files without breaking anything
- [x] 31. `input.readFile("data.txt")`: then `input()` reads a file, as fast as `cin` in C++
- [x] 32. [Windows](#install): everything works as on Linux, without WSL
- [x] 33. Streams and loops over lists that become plain loops
- [x] 34. [Short functions](docs/collections.md#instead-of-arrays-and-collections) instead of `Arrays` and `Collections`
- [x] 35. The same for streams: `numbers.filter(...).sum()` without `stream()`, just as fast
- [x] 36. [108 single operations](bench/README.md#operations) timed against Java
- [x] 37. Faster where Eer was behind: short-lived objects, sorted numbers, searching in texts, collections shared by threads
- [x] 38. `int?`, `a ?? b`, `a?.b`, `a ??= b` and `[1, 2, 3]`
- [x] 39. A [tutorial](docs/tutorial.md), a [cheat sheet](docs/cheat-sheet.md), and messages that help beginners
