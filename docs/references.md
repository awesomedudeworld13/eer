# auto and references

`auto` takes the type from the value, as in C++. It is the same as Java's `var`.

```java
void main() {
    auto name = "Ann";
    auto numbers = new int[] {1, 2, 3};
    for (auto n : numbers) print(n);
    print(name, numbers.length);      // Ann 3
}
```

## Another name for the same thing

With `&`, the new name is no copy. It stands for the variable, field or element itself, and changing one changes the other:

```java
struct Point { double x; double y; void move(double by) { x += by; y += by; } }

void main() {
    auto numbers = new int[] {1, 2, 3};
    for (auto& n : numbers) n *= 10;
    print(numbers[2]);                // 30

    List<Point> points = [new Point(1, 2), new Point(3, 4)];
    for (auto& p : points) p.move(1);
    points[0].x = 7;                  // works without a reference, too
    print(points);                    // [Point[x=7.0, y=3.0], Point[x=4.0, y=5.0]]

    Map<String, int> counts = new HashMap<>();
    auto& count = counts["word"];     // looks up the place, not the value
    count++;
    count += 5;
    print(counts);                    // {word=6}
}
```

- The type can be written as well: `int& n = numbers[0];`. It has to be exactly that of the variable.
- The list and the index are worked out once. If `numbers` gets another array later, `n` stays in the old one.
- A reference never points at memory that is gone, even if the list grows, so it needs no `unsafe`. If the element is removed, using the reference throws the usual exception.
- `final auto& n` can only be read.
- In a `for` loop, `auto&` can change arrays, lists and the characters of a `string`. Sets and other collections can only be read that way.

Objects of a class are never copied anyway, so `auto p = people.get(0); p.age++;` needs no `&`.

## Functions that change the variables of their caller

```java
void swap(int& a, int& b) {
    int old = a;
    a = b;
    b = old;
}

boolean parse(String text, int& result) {
    if (!text.matches("[0-9]+")) return false;
    result = text.toInt();
    return true;
}

void main() {
    int a = 1, b = 2;
    swap(a, b);
    print(a, b);                      // 2 1

    int[] numbers = {5, 6};
    swap(numbers[0], numbers[1]);
    print(numbers[0]);                // 6

    int value = 0;
    if (parse("42", value)) print(value);      // 42
}
```

- The caller has to give a variable, field or element of exactly that type. `swap(1, 2)` is an error.
- `final Point& p` takes any value and only reads it, which saves copying a large struct.
- Lambdas and classes inside the function cannot use such a parameter, because they may run after the variable is gone.
- Constructors, generic functions, methods, operators and interfaces can have such parameters. In a function from C, `double& x` is what C calls `double* x`.

## Functions as values

Where a function is needed, its name is enough. `&&`, `||` and `!` join tests:

```java
record Person(String name, int age) {}

boolean isAdult(Person p) { return p.age >= 18; }
boolean isBanned(Person p) { return p.name == "Bo"; }
int twice(int x) { return x * 2; }

void main() {
    List<Person> people = [new Person("Al", 30), new Person("Bo", 40), new Person("Cy", 9)];
    print(people.filter(isAdult).map(p -> p.name));                  // [Al, Bo]
    print(people.filter(isAdult && !isBanned).map(p -> p.name));     // [Al]
    print([1, 2, 3].map(twice), [4.0, 9].map(sqrt));                 // [2, 4, 6] [2.0, 3.0]
    ["a", "b"].forEach(print);

    (Person) -> boolean welcome = isAdult && !isBanned;
    print(welcome(people.get(0)));                                   // true
}
```

`isAdult && !isBanned` is short for `p -> isAdult(p) && !isBanned(p)`, and just as fast. All parts have to be names of functions or variables with functions. If a variable has the same name as a function, the variable comes first.

## Cases for certain values

A value in place of a parameter says what a function does for exactly that value:

```java
long ways(0, int c) { return 1; }
long ways(int r, 0) { return 1; }
long ways(int r, int c) { return ways(r - 1, c) + ways(r, c - 1); }

int fib(0) -> 0;
int fib(1) -> 1;
int fib(int n) -> fib(n - 1) + fib(n - 2);

void main() {
    print(ways(3, 4), fib(20));    // 35 6765
}
```

The cases are tried from top to bottom, and the function for all other values comes right after them. The other parameters have the same types and names everywhere. It is still one function, as if it began with `if (r == 0) { ... }`, and just as fast.

The values can be numbers, texts, characters, `true`, `false` and `null`. Methods can have cases, too; constructors cannot.

## Lambdas that remember

With `memo` in front, a lambda works out the result for the same values only once. That turns plain recursion into dynamic programming:

```java
void main() {
    memo (int) -> long fib = n -> n < 2 ? n : fib(n - 1) + fib(n - 2);
    print(fib(90));                                       // 2880067194370816120

    int[] weight = [3, 4, 5, 9, 4], value = [3, 4, 4, 10, 4];
    memo (int, int) -> int best = (i, room) -> {
        if (i == weight.length) return 0;
        int skip = best(i + 1, room);
        return weight[i] > room ? skip : max(skip, value[i] + best(i + 1, room - weight[i]));
    };
    print(best(0, 11));                                   // 11
}
```

It works for variables in functions, in classes and in files, with one to four parameters of any type. One to three `int` parameters lead straight to a place in a table, which grows as needed and has no fixed size. Everything else goes into a map, which is slower: use `int` where you can.

- The result may only depend on the parameters, and on variables that no longer change. A `memo` inside a loop or a function starts empty each time.
- Lists, records and texts are compared by what is in them, but arrays are not. Don't change a list after passing it.
- The results stay in memory as long as the lambda does.
- Only one thread at a time may use it.

## Shortest ways

`search` takes a start and a function that says where one can go from a place. It finds the shortest way to every place that can be reached:

```java
void main() {
    int[][] next = [[1, 2], [3], [3], [4], [], [0]];
    var steps = search(0, v -> next[v]);
    print(steps[4]);                       // 3
    print(steps[5]);                       // null: no way leads there
    print(steps[5] ?? -1);                 // -1
    print(steps.path(4));                  // [0, 1, 3, 4]
}
```

A place can be anything that works as a key of a map: a number, a text, a record such as `new Place(row, column)`. The function can work out the next places as it goes, so no list of them is needed beforehand:

```java
void main() {
    print(search(1, x -> x > 1000 ? new int[0] : [x + 1, x * 2])[1000]);   // 14
}
```

If the steps have costs, one more function gives the cost of going from one place to another. For roads that know where they lead, there are two: where it ends, and what it costs.

```java
record Road(int end, int length) {}

void main() {
    int[][] cost = [[0, 5, 1], [5, 0, 1], [1, 1, 0]];
    print(search(0, v -> range(3), (a, b) -> cost[a][b]));                 // {0=0, 2=1, 1=2}

    Road[][] roads = [[new Road(1, 5), new Road(2, 1)], [], [new Road(1, 1)]];
    var far = search(0, v -> roads[v], road -> road.end, road -> road.length);
    print(far[1], far.path(1));                                           // 2 [0, 2, 1]
}
```

- Without costs the distances are `int`, with whole costs `long`, with others `double`. Costs below zero are not allowed.
- `found.contains(place)` tells whether a way leads there, `found.places()` lists all places, the nearest first, and `found.size()` counts them.
- For mazes and maps there are [`Cell` and `around`](collections.md#grids).
- The search only ends if the number of places that can be reached is limited.
- `int` places are fastest. With a million of them, `search` takes about 1.5 times as long as the same loop written by hand without costs, and 1.2 times as long with costs.
