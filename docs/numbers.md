# Numbers in Eer

| Type | Holds | Can be `null` as |
|---|---|---|
| `byte` | -128 to 127 | `byte?` |
| `int` | whole numbers up to about 2 billion | `int?` |
| `long` | whole numbers up to about 9 * 10^18 | `long?` |
| `bigint` | whole numbers of any size | `bigint?` |
| `double` | numbers with a fraction, to about 16 digits | `double?` |
| `decimal` | numbers with a fraction, exactly | `decimal?` |

Use `int` and `double` unless you have a reason not to. They work as in Java. `ubyte`, `uint` and `ulong` are the same sizes without negative numbers.

## bigint

A `bigint` never overflows. It is used like an `int`: there is no `new` and no `add`, and it starts at 0.

```java
void main() {
    bigint factorial = 1;
    for (1 <= int i <= 25) factorial *= i;
    print(factorial);                              // 15511210043330985984000000

    bigint p = 170141183460469231731687303715884105727;     // a literal of any length
    print(p.isPrime(), p % 1000, p > factorial);   // true 727 true
    print(((bigint) 3).modPow(p - 1, p));          // 1
}
```

An `int` or a `long` turns into a `bigint` by itself. The other way round takes a cast, `(int) big`, which keeps the lowest bits, or `big.intValueExact()`, which fails if the number is too large.

Numbers that fit in a `long` are stored as one, so small ones cost little.

## decimal

A `double` can only be close to a number like 0.1. A `decimal` is exactly what you write, which is what you want for money:

```java
void main() {
    print(0.1 + 0.2);                              // 0.30000000000000004
    decimal a = 0.1, b = 0.2;
    print(a + b, a + b == 0.3);                    // 0.3 true

    decimal price = 19.99, total = price * 3;
    print(total, (total * 1.19).round(2));         // 59.97 71.36
    print(total / 7);                              // 8.567142857142857142857142857142857
}
```

`+`, `-` and `*` are always exact. `/` is rounded to 34 digits if it needs more. `round(2)` rounds a half up, and `round(2, RoundingMode.HALF_EVEN)` and the other modes work as in Java.

A `decimal` and a `double` do not mix by accident: `price * someDouble` is an error, and you say which one you want with `(decimal) x` or `(double) price`. A number written in the program, like the 1.19 above, is taken as it is written.

## short and float

These two only exist for code that has to match hardware or C, where the exact size matters: in structs, behind pointers, in `native` functions and in `unsafe` code. Everywhere else, `int` and `double` are as fast and hold more.

```java
struct Sample {                                    // 8 bytes, as a C library expects them
    short left, right;
    float gain;
}

void main() {
    Sample s = new Sample(1000, -1000, 0.5);
    double loud = s.left * s.gain;
    print(loud, sizeof(Sample));                   // 500.0 8
}
```

## Java code

Files that end in `.java` have all of Java's types: `short` and `float` everywhere, and `BigInteger` and `BigDecimal` with their methods. The methods exist for `bigint` and `decimal`, too. One thing is different: `equals` says that 1.5 and 1.50 are the same `decimal`, while in Java they are not.

## Numbers that may be missing

An `int` always holds a number. An `int?` holds a number or `null`, and `a ?? b` is `a`, or `b` if `a` is `null`:

```java
int? find(List<String> names, String name) {
    for (int i, String n : names) if (n == name) return i;
    return null;
}

void main() {
    var names = ["Ann", "Bo"];
    int? at = find(names, "Bo"), none = find(names, "Cy");
    print(at, none, none == null);                 // 1 null true
    print(at + 1, none ?? -1);                     // 2 -1

    var ages = new HashMap<String, int>();
    int age = ages["Ann"] ?? 18;                   // there is no such key
    String? city = null;                           // for a class, the `?` only says so: every object can be `null`
    print(age, city ?? "nowhere");                 // 18 nowhere
}
```

`b` only runs if it is needed. Calculating with an `int?` that is `null` ends the program with a message that names it. `int?` is the same type as Java's `Integer`.

### null

Two more signs help with objects that may be missing:

```java
class User {
    String name;
    User? boss;
    int? age;
    User(String name) { this.name = name; }
    void greet() { print("Hello from " + name); }
}

void main() {
    var tim = new User("Tim");
    print(tim.boss?.name, tim.boss?.boss.name);    // null null
    print(tim.boss?.name ?? "no boss");            // no boss
    tim.boss?.greet();                             // does nothing
    tim.boss?.age = 50;                            // neither does this

    tim.boss ??= new User("Ann");                  // only if it is null
    tim.boss?.greet();                             // Hello from Ann

    var groups = new HashMap<int, List<String>>();
    for (String word : ["to", "be", "not"]) (groups[word.length()] ??= []).add(word);
    print(groups);                                 // {2=[to, be], 3=[not]}
}
```

If the value before `?.` is `null`, everything behind it is left out, up to the end of the chain. With `?.`, a method that gives an `int` gives an `int?`.

A variable as the condition of `if` or `while` asks whether there is a value, and gives it a name:

```java
String find(String name) { return name == "Ann" ? "Ann Lee" : null; }

void main() {
    if (String user = find("Ann")) print(user);             // Ann Lee
    else print("nobody");

    var queue = new ArrayDeque<int>();
    queue.addAll([3, 0, 2]);
    while (int x = queue.poll()) {                          // 3, 0, 2
        print(x);
    }
    queue.addAll([4, 1, 9]);
    int sum = 0;
    while (sum < 5 && int x = queue.poll()) sum += x;       // stops before the 9
    print(sum, queue);                                      // 5 [9]
}
```

With `&&`, such a variable can stand next to other conditions, and those behind it can use it: `if (User u = find(name) && u.isActive)`. The variable only exists inside, where it is never `null`. Instead of the type, `auto` works as well. Only `null` counts as nothing: unlike in C++, 0 is a value like any other, and something that can never be `null` is an error.

## Numbers from text

```java
void main() {
    int n = "42".toInt();
    double d = " 2.5 ".toDouble();          // spaces around it do not matter
    bigint big = "123456789012345678901234567890".toBigint();
    decimal price = "0.10".toDecimal();
    print(n, d, big, price);

    print("abc".toInt(0));                  // 0, because this is no number
}
```

There is `toLong()`, too. Without a number to fall back on, text that is no number throws a `NumberException`. `int.parse("ff", 16)` reads a number in another base than 10, and `n.toString(16)` writes one.

## Random numbers

```java
void main() {
    int die = random(1, 6);                 // 1, 2, 3, 4, 5 or 6
    double height = random(1.5, 2.0);       // anything between the two
    double chance = random();               // from 0 up to 1
    String name = random(["ann", "bo", "cleo"]);            // one of them; arrays work, too
    print(die >= 1, height < 2, chance < 1, name.length() > 1);
}
```

With whole numbers, both ends are possible. In Java's `nextInt(1, 6)`, the 6 is not.

`random` also works inside `multithread`. To get the same numbers in every run, make a generator with a seed: `var numbers = new Random(42);`, and then `numbers.nextInt(6)`.

## Rounding and formatting

```java
void main() {
    print(round(3.14159, 2));                   // 3.14
    print(round(2.6));                          // 3, as a whole number
    print(format("%.1f%% of %d", 12.34, 80));   // 12.3% of 80
    print(format("%,.2f", 1234567.891));        // 1,234,567.89
}
```

`round(x, places)` rounds the number that you see: `round(2.675, 2)` is 2.68, although the nearest `double` to 2.675 is a tiny bit smaller.

## Limits and functions

| Java | Eer |
|---|---|
| `Integer.MAX_VALUE`, `Long.MIN_VALUE` | `int.max`, `long.min`; the same for `byte` and `char` |
| `Double.MAX_VALUE`, `-Double.MAX_VALUE` | `double.max`, `double.min` |
| `Double.POSITIVE_INFINITY`, `Double.NaN` | `double.infinity`, `-double.infinity`, `double.nan` |
| `Math.PI`, `Math.E` | `PI`, `E` |
| `Math.sqrt(x)`, `Math.max(a, b)` and all others | `sqrt(x)`, `max(a, b)` |
| `Integer.toBinaryString(n)`, `Integer.toString(n, 5)` | `n.toBinaryString()`, `n.toString(5)` |
| `Integer.bitCount(n)`, `Character.isDigit(c)` | `n.bitCount()`, `c.isDigit()`, and so on |
| `Integer.compare(a, b)` | `compare(a, b)` |
| `System.nanoTime()`, `System.currentTimeMillis()` | `nanos()`, `millis()` |

The forms on the left only work in `.java` files. In a `.eer` file, the compiler says what to write instead.

```java
void main() {
    int best = int.max;
    for (int x : new int[] {5, 3, 9}) best = min(best, x);
    print(best, best.toString(2));

    int digits = 0;
    for (char c : "Room 101") if (c.isDigit()) digits++;
    print(digits);
}
```

## Comparing several values

`all(...)` and `any(...)` stand for several values in a comparison:

```java
void main() {
    int row = 2, column = 7, size = 8;
    print(all(row, column) >= 0 && all(row, column) < size);     // true
    print(any(row, column) == 7);                                // true

    int vowels = 0;
    for (char c : "education") if (c == any('a', 'e', 'i', 'o', 'u')) vowels++;
    print(vowels);                                               // 5

    print(row != all(1, 3));                                     // true: it is neither
}
```

It means the same as `&&` or `||` between the single comparisons, and is as fast: it stops as soon as the result is clear, and what it compares with is worked out only once. It works with `==`, `!=`, `<`, `<=`, `>` and `>=`.

`x != any(1, 3)` is an error, because it would be true for every number. For the items of a list, write `list.any(x -> x > 3)`.

## Counting loops

A loop that counts only needs the limits:

```java
void main() {
    int n = 5;
    for (int i < n) printf(i, "");                          // 0 1 2 3 4
    for (1 <= int i <= n) printf(i, "");                    // 1 2 3 4 5
    for (n > int i >= 0) printf(i, "");                     // 4 3 2 1 0
    for ('a' <= char c <= 'e') printf(c);                   // abcde
}
```

It reads like the mathematical `1 ≤ i ≤ n`. Without anything in front, it starts at 0. With `<` it counts up and with `>` down, always by 1.

The end is worked out once, before the first round. So `for (int i < list.size()) list.add(i);` ends, while `for (int i = 0; i < list.size(); i++) list.add(i);` does not. The loop with two semicolons is still there, for that and for all other steps, such as `i += 2`.

If the number itself does not matter, `repeat` does something that many times:

```java
void main() {
    repeat (3) printf("ho ");                               // ho ho ho
    print();

    int lives = 2;
    repeat (lives) {
        lives += 5;
        print(lives);                                       // 7, then 12
    }
}
```

It also works out the number only once, and does nothing for 0 or less. `break` and `continue` work as in every loop. With `input()` it reads the number first, so `repeat (input()) { ... }` goes through all cases of a contest problem. `repeat` is not reserved: `text.repeat(3)` and your own `repeat(5);` still work.

## Nearly equal

A `double` can only store most fractions roughly, so calculated numbers are rarely exactly equal. `within` says how far apart they may be:

```java
void main() {
    double total = 0.1 + 0.2;
    print(total == 0.3);                                  // false
    print(total == 0.3 within 1e-9);                      // true
    print(total != 0.3 within 1e-9);                      // false

    double root = 2;
    while (root * root != 2 within 1e-12) root = (root + 2 / root) / 2;
    printf("%.6f\n", root);                               // 1.414214
    print(all(0.99, 1.01) == 1 within 0.02);              // true
}
```

It belongs behind `==` or `!=` and works for all kinds of numbers. A distance of exactly the given size still counts. Where money has to be right to the cent, `decimal` is the better choice.
