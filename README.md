# Eer

Eer is a programming language with three goals:

- **Run about as fast as Java.** Programs compile to native machine code.
- **Control hardware like C and C++.** Fixed-layout structs, raw pointers, inline assembly and direct calls into C libraries.
- **Make AI work as easy as Python does.** `RandomForest`, `GradientBoost`, `XGBoost` and friends are built in, and you extend them by subclassing.

> **Status: design.** Nothing runs yet. The code below is the target, and the [roadmap](#roadmap) shows what works today.

## What it looks like

Write types out as in Java and C++, or leave them out as in Python. Both compile to the same machine code. Semicolons are optional.

```java
int fib(int n) {
    if (n < 2) return n;
    return fib(n - 1) + fib(n - 2);
}

def mean(xs) {
    var total = 0.0
    for x in xs { total += x }
    return total / len(xs)
}

class Animal {
    str name
    str speak() { return "..." }
}

class Dog extends Animal {
    override str speak() { return f"{name} says woof" }
}

print(fib(30), mean([1.0, 2.5, 4.0]))
print(Dog("Rex").speak())
```

Machine learning needs no imports or packages:

```java
var (train, test) = load_csv("churn.csv", target="churned").split(0.8)

var model = XGBoost(rounds=200, max_depth=6, learning_rate=0.1)
model.fit(train)
print(f"accuracy: {model.score(test):.3f}")
```

Low-level code goes in an `unsafe` block:

```java
struct Uart { u32 data; u32 status }

unsafe {
    var uart = 0x1000_0000 as Uart*
    while (volatile_read(&uart.status) & 1) == 0 { }
    volatile_write(&uart.data, 65)
}
```

## Design

| Question | Decision | Reason |
|---|---|---|
| What is the compiler written in? | Rust, with no dependencies | Safe, fast, and its enums and pattern matching suit compilers |
| How does it reach native speed? | It emits C and calls clang or gcc | Decades of optimiser work for free, and inline assembly and C calls come naturally |
| How are types handled? | Static, with inference | Errors show up before the program runs, and no type checks are left at run time |
| How do generics work? | A specialised copy per type | `List<int>` stores plain integers, where Java's `ArrayList<Integer>` stores objects |
| Who frees memory? | A garbage collector, unless you use `unsafe` | Easy by default, manual control when you need it |
| What happens on a mistake? | Checked indexing, checked null, exceptions | A clear error with a line number instead of silent corruption |
| Where do the ML classes live? | In the standard library, written in Eer | You can read them, copy them and override any part |

```
hello.eer ──> eer compiler (Rust) ──> C ──> clang/gcc ──> native program
                    ▲                              ▲
          standard library (Eer)            runtime (C): GC, strings, I/O
```

## Roadmap

- [x] 1. Design
- [ ] 2. Compiler core: hello world, variables, loops, functions
- [ ] 3. Classes: inheritance, interfaces, generics, garbage collection
- [ ] 4. Low-level control: structs, pointers, assembly, C calls
- [ ] 5. Standard library: collections, strings, math, files
- [ ] 6. Machine learning: matrices, trees, `RandomForest`, `GradientBoost`, `XGBoost`
- [ ] 7. Speed: benchmarks against Java, C++ and Python
