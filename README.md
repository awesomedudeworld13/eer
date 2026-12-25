# Eer

Eer is a Java-like programming language that compiles to native code. If you know Java, you already know most of it. It adds three things:

- **Hardware access.** Inside an `unsafe` block you get raw pointers, inline assembly and direct calls into C, as in C and C++.
- **Built-in AI.** `RandomForest`, `GradientBoost`, `XGBoost` and friends are part of the language, as easy to use as in Python, and you extend them by subclassing.
- **`print()`.** It takes any number of values, as in Python.

> **Status: design.** Nothing runs yet. The code below is the target, and the [roadmap](#roadmap) shows what works today.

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

Machine learning needs no imports or packages:

```java
void main() {
    var data = Dataset.load("churn.csv", target="churned").split(0.8);

    var model = new XGBoost(rounds=200, maxDepth=6, learningRate=0.1);
    model.fit(data.train);
    print("accuracy:", model.score(data.test));
}
```

Hardware access goes in an `unsafe` block:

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

## Where it differs from Java

| | Java | Eer |
|---|---|---|
| Compiles to | Bytecode for a virtual machine | Native code |
| Generics | `List<Integer>` stores objects | `List<int>` stores plain integers |
| `==` on strings | Compares references | Compares the text |
| Function parameters | By position | Also by name and with defaults, so models are easy to configure |
| Operators | Fixed | A class can define its own, so matrices support `a * b + c` |
| Value types | Primitives only | Also `struct`, with a fixed memory layout |

## Design

| Question | Decision | Reason |
|---|---|---|
| What is the compiler written in? | Rust, with no dependencies | Safe, fast, and its enums and pattern matching suit compilers |
| How does it reach Java's speed? | It emits C and calls clang or gcc | Decades of optimiser work for free, and assembly and C calls come naturally |
| How do generics work? | A specialised copy per type | No boxing and no casts at run time |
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
- [ ] 2. Compiler core: hello world, variables, loops, functions
- [ ] 3. Classes: inheritance, interfaces, generics, garbage collection
- [ ] 4. Hardware access: structs, pointers, assembly, C calls
- [ ] 5. Standard library: collections, strings, math, files
- [ ] 6. Machine learning: matrices, trees, `RandomForest`, `GradientBoost`, `XGBoost`
- [ ] 7. Speed: benchmarks against Java, C++ and Python
