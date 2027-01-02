# Cheat sheet

For those who know Java: what is different, on one page. Everything else works as you expect. New to programming? Then start with the [tutorial](tutorial.md).

```java
record Player(String name, int score) {}            // p.name instead of p.name()

int square(int x) -> x * x;                         // no class around it, no `public static`

void main() {
    print("sum:", 1 + 2, square(5));                // any number of values, with spaces between
    printf("no new line ");
    printf("%.2f\n", 3.14159);
    print(max(3, 5), sqrt(2), int.max, random(1, 6) <= 6);
}
```

## Input and files

| | |
|---|---|
| `int n = input();` | the next number |
| `String line = input();`, `String word = inputWord();` | a line, or a word |
| `int age = input("Age? ");` | asks, and asks again if it is no number |
| `int[] a = input(n);`, `String[] maze = input(rows);` | `n` numbers, or `rows` lines |
| `int[] row = input();` | all numbers on the line |
| `Player[] players = input(n);` | `n` records |
| `while (int x = input())` | until the end |
| `input.readFile("a.txt");` | from now on, from a file |
| `readFile(f)`, `readLines(f)`, `writeFile(f, text)`, `appendFile(f, text)` | whole files |

More: [input](input.md), [files](files.md)

## Loops and conditions

```java
void main() {
    int n = 5;
    List<String> names = ["Ann", "Bo"];
    Map<String, int> ages = ["Ann": 31, "Bo": 12];

    for (int i < n) printf(i, "");                  // 0 1 2 3 4
    for (1 <= int i <= n) printf(i, "");            // 1 2 3 4 5
    for (n > int i >= 0) printf(i, "");             // 4 3 2 1 0
    repeat (2) printf("* ");
    print();
    for (int i, String name : names) print(i, name);
    for (String name, int age : ages) print(name, age);

    if (all(n, 7) > 0 && n == any(3, 5)) print("yes");
    if (0.1 + 0.2 == 0.3 within 1e-9) print("nearly");

    switch (n) {
        case 1, 2 -> print("small");
        case 5 -> { }                               // `return` and `continue` can stand here, too
        default -> throw "too large";               // an exception with this message
    }

    try { print(names[9]); }
    catch (e) { print(e.getMessage()); }            // `catch (IndexException e)` for only that kind
}
```

## Numbers and null

| | |
|---|---|
| `byte int long double` | too large results start again from below zero, as in Java; only `sum(a)` throws a `MathException` |
| `bigint`, `decimal` | any size, and exact fractions, with `+ - * /` |
| `int?` | a number or `null` |
| `a ?? b`, `a ??= b` | `b` if `a` is `null` |
| `user?.boss?.name` | `null` if one of them is missing |
| `if (User u = find(name))`, `while (int x = queue.poll())` | as long as it is not `null`; more conditions follow with `&&` |
| `best .= max(x);` | short for `best = max(best, x);` |
| `if (changed(best .= max(x)))` | and whether that changed it |
| `"42".toInt()`, `"x".toInt(0)`, `n.toString(2)` | between text and numbers |
| `round(x, 2)`, `compare(a, b)`, `int.max`, `double.infinity`, `PI` | |

More: [numbers](numbers.md)

## Text

| | |
|---|---|
| `a == b` | compares the text |
| `s[0]`, `for (char c : s)` | characters |
| `string s = "a"; s += "b"; s[0] = 'x';` | a text that can change, in place of `StringBuilder` |
| `s .= trim();` | keeps the result |
| `s.contains('a')`, `s.split(',')`, `s.count('a')`, `s.reversed()`, `s.sorted()` | |
| `words.join(", ")`, `c.isDigit()` | |
| `name.padRight(10)`, `"7".padLeft(3, '0')` | fills it up to a length, with spaces or another character |

More: [text](text.md)

## Arrays, lists and maps

```java
void main() {
    int[] a = [3, 1, 2];
    int[][] table = new int[2][3](-1);              // filled with -1
    List<int> list = [4, 5];                        // can change
    Map<String, List<int>> groups = [];
    groups["even"].add(2);                          // the inner list appears when it is needed
    HashMap<char, int> count = [];
    for (char c : "hello") count[c]++;
    print(list[0], a.sorted(), table[1], groups, count, count['z'] ?? 0);

    List<Player> players = [["Ann", 70], ["Bo", 30]];   // no `new Player` where the type is known
    sort(players, p -> p.score);
    sort(players, p -> [-p.score, p.name]);         // by several keys
    print(players[0].name);

    for (auto& x : a) x *= 10;                      // changes the array
    sort(a);                                        // `sort` and `reverse` change the array itself
    print(a, sum(a), a.lowerBound(20));             // 1: the first place with at least 20
}

record Player(String name, int score) {}
```

| | |
|---|---|
| `list.filter(f).map(g).take(3)` | chains without `stream()`, and in one loop |
| `range(5)`, `range(1, 10)` | 0 to 4, 1 to 9 |
| `sum`, `mean`, `max`, `min`, `count`, `any`, `all`, `find`, `reduce`, `join` | ends of a chain |
| `groupBy(f)`, `countBy(f)`, `toMap(f, g)`, `toSet()`, `toArray()` | to another collection |
| `sum(each price * each count)` | with the items of two lists |
| `sort`, `reverse`, `shuffle`, `swap`, `fill`, `slice`, `equal`, `indexOf` | for arrays and lists |
| `grid[cell]`, `around(grid, cell)` | places in a grid |

`HashMap` and `HashSet` keep the order in which things were added. More: [lists, sorting and counting](collections.md)

## Functions and lambdas

```java
int fib(0) -> 0;                                    // cases for certain values
int fib(1) -> 1;
int fib(int n) -> fib(n - 1) + fib(n - 2);

void swapThem(int& a, int& b) { int t = a; a = b; b = t; }  // changes the variables of the caller

void greet(String name, String greeting = "Hello") { print(greeting, name); }

void main() {
    (int, int) -> int add = (a, b) -> a + b;        // a type for every function
    print(add(2, 3), fib(10));
    greet("Ann");
    greet(greeting = "Bye", name = "Bo");

    int x = 1, y = 2;
    swapThem(x, y);
    x++;                                            // lambdas may use variables that change
    print(x, y);

    memo (int) -> long ways = n -> n < 2 ? 1 : ways(n - 1) + ways(n - 2);
    print(ways(80));                                // remembers its results

    int[][] next = [[1, 2], [3], [3], []];
    print(search(0, v -> next[v])[3]);              // steps of the shortest way
}
```

More: [functions, references, `memo` and `search`](references.md)

## Classes

| | |
|---|---|
| `class A { int x; A(int x) { this.x = x; } }` | as in Java; everything is public that is not `private` |
| `new Player(score = 10)` | sets a field |
| `class B extends A {}` | inherits the constructors, too |
| `struct Point { double x; double y; }` | a value, which is copied and stored in place |
| `Point operator+(Point other)` | operators of your own |

## And also

| | |
|---|---|
| `toJson(x)`, `Player p = fromJson(text);` | [JSON](json.md) |
| `fetch(url).text()`, `serve(8080, r -> "Hello")` | [requests](web.md), [a server](web-server.md) |
| `multithread(list, f)`, `start(() -> ...)`, `after(500, () -> ...)` | [threads](threads.md) |
| `today()`, `a < b` for dates, `millis()` | [dates](dates.md) |
| `unsafe { ... }` | [pointers, assembly and C](hardware.md) |

The [whole list](java.md) goes through all of Java's packages.
