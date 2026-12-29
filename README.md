# Eer

Eer is a Java-like programming language that compiles to native code. If you know Java, you already know most of it. It adds four things:

- **Hardware access.** Inside an `unsafe` block you get raw pointers, inline assembly and direct calls into C.
- **Built-in AI.** `RandomForest`, `GradientBoost`, `XGBoost` and others are part of the language. One can extend them by subclassing.
- **Better lambdas.** Functions have their own types, lambdas can do more than in Java, and every part of model training accepts one.
- **`print()` and `input()`.** They work with any type, and as many values as you like.

> **Status: early.** Functions, classes, generics, lambdas, enums, records, `switch`, exceptions with stack traces, collections, streams, numbers of any size, files, regular expressions, garbage collection, hardware access, threads and machine learning work today. The [roadmap](#roadmap) shows how far along Eer is.

## Install

On Linux, with an x86-64 or ARM64 processor, or in WSL:

```sh
curl -fsSL https://raw.githubusercontent.com/awesomedudeworld13/eer/main/install.sh | sh
```

As long as this repository is private, GitHub asks who you are. Then use [`gh`](https://cli.github.com), logged in with `gh auth login`:

```sh
gh api repos/awesomedudeworld13/eer/contents/install.sh -H "Accept: application/vnd.github.raw" | sh
```

This puts `eer` into `~/.local/bin`. It needs clang or gcc; if there is none, the installer says how to get one.

On Windows 10 or 11, in PowerShell:

```powershell
irm https://raw.githubusercontent.com/awesomedudeworld13/eer/main/install.ps1 | iex
```

Or, as long as this repository is private:

```powershell
winget install GitHub.cli          # then open a new terminal
gh auth login
gh api repos/awesomedudeworld13/eer/contents/install.ps1 -H "Accept: application/vnd.github.raw" | Out-String | iex
```

This puts Eer into `%LOCALAPPDATA%\Eer`, together with the C compiler that it needs ([llvm-mingw](https://github.com/mstorsjo/llvm-mingw), a download of 190 MB). Programs made with `eer build` run on any Windows 10 or 11, without Eer.

No administrator rights are needed on either system, and the same command brings Eer up to date later. To build it yourself, get [Rust](https://rustup.rs) and clone the repository. Then run `./install.sh` in it, or on Windows `cargo build --release`.

Now put this into `hello.eer`, and run `eer hello.eer`:

```java
void main() {
    print("Hello!");
}
```

### VS Code

The [extension](editors/vscode/README.md) suggests what you can write next, underlines mistakes while you type, explains names under the mouse, finds all uses of a name (Shift+F12), changes it everywhere (F2), and has a Run button and a [debugger](docs/debugger.md): stop at any line, go on step by step, and look at all variables. Download `eer.vsix` from the [newest version](https://github.com/awesomedudeworld13/eer/releases/tag/latest), and install it with "Extensions: Install from VSIX..." in the command palette, or in a terminal:

```sh
gh release download latest -R awesomedudeworld13/eer -p eer.vsix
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

Machine learning needs no imports or packages:

```java
void main() {
    var data = Dataset.load("churn.csv", target="churned").split(0.8);

    var model = new XGBoost(rounds=200, maxDepth=6, learningRate=0.1);
    model.fit(data.train);
    print("accuracy:", model.score(data.test));
}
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

They give you precise control over training. Eer works out the exact gradients of your loss itself:

```java
var model = new XGBoost(
    rounds=500,
    learningRate=round -> 0.1 * Math.pow(0.995, round),
    loss=(y, p) -> Math.log(Math.cosh(p - y)),
    weight=row -> row.get("age") > 60 ? 2.0 : 1.0,
    onRound=(round, error) -> print(round, error));
```

Or replace a rule for good, in a class of your own:

```java
class CautiousBoost extends XGBoost {
    double leafOutput(double g, double h) { return -g / (h + lambda + 10); }
}
```

There are `DecisionTree`, `RandomForest`, `GradientBoost`, `XGBoost`, `LinearRegression`, `Lasso`, `LogisticRegression`, `KNearest`, `NaiveBayes`, `KMeans`, `PCA` and `NeuralNet`, together with `Dataset`, `Matrix`, `Metrics`, `CrossValidation` and `GridSearch`. The tests compare them with scikit-learn and the original XGBoost, and on [real data](bench/ai/README.md) they are as good and mostly as fast or faster. The [guide](docs/machine-learning.md) shows how to use, change and save them. Training uses all processors, and with [`multithread(images, image -> resize(image))`](docs/threads.md), so does your own code.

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
    for (int i = 0; i < 10; i++) squares[i] = i * i;
    Atomic.add(&squares[3], 1);
    Memory.free(squares);
    asm("cpuid" : "=a"(id) : "a"(0) : "ebx", "ecx", "edx");
}
```

## Where it differs from Java

| | Java | Eer |
|---|---|---|
| Compiles to | Bytecode for a virtual machine | Native code |
| Numbers | `byte short int long float double`, and classes for large ones | `byte int long double bigint decimal`, all with `+ - * /` ([more](docs/numbers.md)) |
| Generics | `List<Integer>` stores objects | `List<int>` stores plain integers |
| Arrays of a type parameter | Need a cast | `new T[10]`; and `default(T)` is what its elements start with |
| `HashMap` and `HashSet` | Any order | The order in which things were added |
| Text | `String`, and `StringBuilder` for changes | `String`, and `string` that can change: `s += "!"; s[0] = 'J';` ([more](docs/text.md)) |
| The characters of a text | `for (char c : s.toCharArray())` | `for (char c : s)` ([more](docs/text.md)) |
| Parts of a record | `p.score()`; `p.score` only in the same outer class | `p.score` or `p.score()` |
| Input | `new Scanner(System.in).nextInt()` | `int n = input();` ([more](docs/input.md)) |
| Files | `Files.readString(Path.of("a.txt"))` | `readFile("a.txt")` ([more](docs/files.md)) |
| JSON | a library such as Gson or Jackson | `toJson(player)`, `Player p = fromJson(text)` ([more](docs/json.md)) |
| Web requests | `HttpClient`, `HttpRequest.newBuilder()`, `BodyHandlers` | `fetch("https://...").text()` ([more](docs/web.md)) |
| A web server | `HttpServer`, `HttpExchange`, streams, or a framework | `serve(8080, request -> "Hello!")` ([more](docs/web-server.md)) |
| Numbers from text | `Integer.parseInt(text)` | `text.toInt()`, or `text.toInt(0)` in case it is none ([more](docs/numbers.md#numbers-from-text)) |
| Random numbers | `new Random().nextInt(6) + 1` | `random(1, 6)` ([more](docs/numbers.md#random-numbers)) |
| All processors | `ExecutorService`, `parallelStream()` | `multithread(images, i -> resize(i));` ([more](docs/threads.md)) |
| Lists and maps | `list.get(0)`, `map.put(key, 1)` | Also `list[0]` and `map[key] = 1` |
| Sorting | `list.sort(Comparator.comparing(p -> p.age()))` | `list.sort(p -> p.age())` or `sort(list, p -> p.age())`; `list.sort()` for the usual order ([more](docs/collections.md)) |
| Counting | `map.merge(word, 1, Integer::sum)` | `map[word]++` |
| Grouping | `list.stream().collect(Collectors.groupingBy(p -> p.city()))` | `list.groupBy(p -> p.city)`; also `list.any(...)`, `list.all(...)`, `list.toIntArray()` |
| Everyday functions | `Math.max(a, b)`, `Arrays.stream(a).sum()` | `max(a, b)`, `sum(a)` |
| Dates | `LocalDate.now()`, `a.isBefore(b)`, `LocalDate.parse(s, DateTimeFormatter.ofPattern("dd.MM.yyyy"))` | `today()`, `a < b`, `LocalDate.parse(s, "dd.MM.yyyy")` ([more](docs/dates.md)) |
| Timers | `new Timer().schedule(new TimerTask() { public void run() { ... } }, 500)` | `after(500, () -> ...)`, `every(1000, () -> ...)` ([more](docs/threads.md#later-or-again-and-again)) |
| Rounding, Base64 | `Math.round(x * 100) / 100.0`, `Base64.getEncoder().encodeToString(bytes)` | `round(x, 2)`, `Base64.encode(bytes)` |
| Function types | An interface for each shape, called as `f.apply(x)` | `(int) -> int`, called as `f(x)`; Java's interfaces work too |
| Functions inside functions | Not possible | `int twice(int x) { return 2 * x; }` in the middle of another one; it sees the variables around it |
| Formatted output | `System.out.printf("%.2f\n", x)` | `printf("%.2f\n", x)` |
| Captured variables | Must never change | Can change |
| Exceptions | Many must be declared with `throws` | None have to be |
| Changing a variable of the caller | Not possible | `void swap(int& a, int& b)`, and `for (auto& x : list) x *= 2;` ([more](docs/references.md)) |
| Constructors | Never inherited | Inherited by a class that writes none |
| `==` on strings | Compares references | Compares the text |
| Function parameters | By position | Also by name and with defaults, so models are easy to configure |
| Fields of a new object | Set one by one after `new` | Also in one go: `new XGBoost(rounds = 200)` sets the field `rounds` |
| Operators | Fixed | A class can define its own, so matrices support `a * b + c` |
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
| Where do the AI classes live? | In the standard library, written in Eer | You can read them, copy them and override any part |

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
- [x] 6. Machine learning: matrices, trees, `RandomForest`, `GradientBoost`, `XGBoost`
- [x] 7. Speed: over 22 [benchmarks](bench/README.md#results), Eer takes 0.76 times as long as Java
- [x] 8. Threads: `synchronized`, pools, futures, concurrent collections, and training on all processors
- [x] 9. Wildcard types: `List<?>`, `Map<String, ? extends Shape>`, `instanceof Map<?, ?>`
- [x] 10. `input()`, fewer and better number types: `bigint` and `decimal`; `short` and `float` only for hardware
- [x] 11. Arrays stored in place: `byte name[16]` in structs, objects and variables
- [x] 12. `string`: text that can change, and that copies like a number
- [x] 13. `multithread(...)`: any work on all processors with one call
- [x] 14. `readFile`, `writeFile` and others: [files](docs/files.md) with one call each
- [x] 15. `text.toInt()` and `random(1, 6)`
- [x] 16. Shorter ways to [sort, count and calculate](docs/collections.md)
- [x] 17. [Dates and times](docs/dates.md)
- [x] 18. Timers, `round(x, 2)`, `Base64`, `UUID`, `Properties`, `DecimalFormat` and many rarer methods of Java
- [x] 19. `parallelStream()` on all processors, faster `bigint` and `decimal`
- [x] 20. `auto`, `auto&` and [references](docs/references.md) as in C++
- [x] 21. [Saving models](docs/machine-learning.md#save-models-and-keep-the-best-one): `expModel(forest)`, `loadModel("forest")`, and `expBest(forest, test)`, which keeps only the best one
- [x] 22. [Programs with several files](docs/projects.md): classes of the same folder without an import, `import shapes.*;`, `import static`, and whole Java projects with packages
- [x] 23. [JSON](docs/json.md): `toJson(player)` and `Player p = fromJson(text)`, for any class
- [x] 24. [Web requests](docs/web.md): `fetch("https://...")`, which also sends and reads JSON
- [x] 25. [A web server](docs/web-server.md): `serve(8080, request -> players)`, or a `WebServer` with several addresses
- [x] 26. [Installing](#install) with one command, and tests on GitHub for every push
- [x] 27. [An extension for VS Code](editors/vscode/README.md): colors, mistakes while you type, and a Run button
- [x] 28. Suggestions, explanations and help with calls while you type
- [x] 29. [A debugger](docs/debugger.md): breakpoints with conditions, single steps, and all variables, also in lambdas and threads
- [x] 30. [Contest problems](examples/contests/README.md): 57 from USACO, ICPC and UIL, up to a whole season of USACO Platinum and a whole ICPC regional, with times and how each was checked
- [x] 31. Finding all uses of a name, and changing it in all files without breaking anything
- [x] 32. [AI on real data](bench/ai/README.md): the same scores as scikit-learn and XGBoost
- [x] 33. Matrix math with the vectors of the processor
- [x] 34. Several threads for a single tree: `XGBoost` keeps up with the original on small data, too, and all models together take 0.50 times as long as those of Python
- [x] 35. Predicting many rows at once: `XGBoost` answers about three times as fast, forests up to twice as fast
- [x] 36. CSV files are read by several threads, about seven times as fast, and faster than with pandas
- [x] 37. `input.readFile("data.txt")`: then `input()` reads a file, as fast as `cin` in C++
- [x] 38. [Windows](#install): everything works as on Linux, without WSL
