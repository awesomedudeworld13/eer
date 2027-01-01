# Lists, sorting and counting

`ArrayList`, `HashMap`, `PriorityQueue` and the others work as in Java. Common things take fewer words.

## Lists with values

Values in `[ ]` are a list, which can change. Where a set or an array is expected, they are that:

```java
void main() {
    var numbers = [3, 1, 2];                                // a List<int>
    numbers.add(4);
    print(numbers, [1, 2, 3].sum());                        // [3, 1, 2, 4] 6

    Set<String> names = ["Al", "Bo", "Al"];
    int[][] grid = [[1, 2], [3, 4]];
    List<double> none = [];                                 // an empty one needs a type
    print(names, grid[1][0], none.size());                  // [Al, Bo] 3 0

    var groups = new HashMap<String, List<int>>();
    groups["even"] = [2, 4];
    print(groups["odd"] ?? []);                             // []
    for (String s : ["a", "b"]) print(s);
    Queue<int> queue = [1, 2];                              // also Deque, TreeSet and PriorityQueue
    var linked = new LinkedList<int>([1, 2]);               // the same for all other collections
}
```

## Maps with values

With a `:` between key and value, `[ ]` is a map, which can change and keeps the order in which the keys came:

```java
void main() {
    var ages = ["Al": 30, "Bo": 12];                        // a HashMap<String, int>
    ages["Cy"] = 41;
    print(ages, ages["Di"] ?? 0);                           // {Al=30, Bo=12, Cy=41} 0

    TreeMap<String, int> sorted = ["b": 2, "a": 1];
    Map<String, List<int>> next = ["a": [1, 2], "b": []];
    Map<String, Object> person = ["name": "Al", "age": 30]; // values of different types need a type
    Map<int, int> none = [];                                // so does an empty map
    print(sorted, next["a"], toJson(person), none.size());  // {a=1, b=2} [1, 2] {"name":"Al","age":30} 0
}
```

If two keys turn out to be equal, the later value counts. Writing the same text or number twice is an error.

## Records from values

Where a record or a struct of yours is expected, `[ ]` makes one, so its name does not have to be repeated:

```java
record Way(int to, int length) {}

Way shorter(Way a, Way b) { return a.length < b.length ? a : b; }

void main() {
    List<Way> ways = [[1, 9], [2, 4]];                      // two objects of Way
    print(shorter(ways[0], [3, 7]).to);                     // 3

    var queue = new PriorityQueue<Way>(w -> w.length);
    queue.add([5, 2]);                                      // queue.add(new Way(5, 2));
    queue.addAll(ways);
    while (auto way = queue.poll()) print(way.to);          // 5, 2, 1

    Cell start = [0, 3];
    var steps = new HashMap<Cell, int>();
    steps[start] = 1;
    print(steps[[0, 3]]);                                   // 1
}
```

A function can give back several values this way: `return [low, high];` with a record as its result. The values go to the constructor, so their number and types are checked as with `new`. Where no type is known, as in `var a = [1, 2];`, it stays a list, and ordinary classes always need `new`.

## Sort by a value

Where Java needs a `Comparator`, a lambda with one parameter says what to sort by:

```java
record Person(String name, int age, double height) {}

void main() {
    var people = [new Person("Ann", 30, 1.62), new Person("Bo", 25, 1.95)];

    sort(people, p -> p.age);                               // youngest first
    sort(people, p -> -p.height);                           // tallest first
    print(max(people, p -> p.age).name);                    // Ann

    var queue = new PriorityQueue<Person>(p -> p.age);      // anything that takes a Comparator
    queue.addAll(people);
    print(queue.poll().name);                               // Bo
}
```

To sort by several values, put them in a list. Each one only counts if all before it are equal:

```java
record Person(String name, int age) {}

void main() {
    var people = [new Person("Cy", 30), new Person("Bo", 25), new Person("Ann", 30)];
    sort(people, p -> [-p.age, p.name]);                    // oldest first, then by name
    print(people.map(p -> p.name));                         // [Ann, Cy, Bo]

    Comparator<Person> order = p -> [p.name.length(), p.name];
    sort(people, order.reversed());
    print(people.map(p -> p.name));                         // [Ann, Cy, Bo]
}
```

No list is created for this, and it is as fast as a comparison written by hand. The values can have different types, and `false` comes before `true`.

With two parameters it compares two items, and may return any kind of number. Java only allows `int`, and `(int) (a - b)` sorts wrongly if the difference is below 1:

```java
void main() {
    var pq = new PriorityQueue<double[]>((a, b) -> a[1] - b[1]);
    pq.add([1, 0.5]);
    pq.add([2, 0.2]);
    print(pq.poll()[0]);                                    // 2.0
}
```

`sort` works on lists and arrays, also written as `people.sort(p -> p.age)`, and never takes more than about n log n steps, whatever the input is. Numbers are sorted like in C++'s `std::sort`: quicksort, which changes to heapsort if it goes badly. Everything else is sorted by merging, so items that are equal keep their order.

## Arrays

Arrays have `map`, `filter`, `forEach` and `toList`, without a stream in between:

```java
void main() {
    int[] a = {3, 1, 2};
    double[] halves = a.map(x -> x / 2.0);
    print(halves, a.filter(x -> x > 1));                    // [1.5, 0.5, 1.0] [3, 2]
    print(a.map(x -> x * x).join(" "));             // 9 1 4
    var list = a.toList();                                  // an ArrayList, which can grow
    list.add(9);
    print(list);                                            // [3, 1, 2, 9]
}
```

`join` takes lists and arrays of anything, not only of text.

Collections take arrays as they are: `list.addAll(a)`, `new HashSet<int>(a)` and `new PriorityQueue<int>(a)` work like with a list. The same goes for `removeAll`, `retainAll` and `containsAll`. Java needs `Arrays.asList` for this, which does not even work for an `int[]`.

Parentheses behind the length say what each place starts with. For a class they make a new object for each place:

```java
void main() {
    var far = new int[2][3](-1);
    print(far);                                             // [[-1, -1, -1], [-1, -1, -1]]

    var next = new ArrayList<int>[3]();                     // three empty lists
    next[0].add(2);
    next[2].add(1);
    print(next);                                            // [[2], [], [1]]
}
```

Without them, numbers start at 0 and everything else at `null`. This works for up to three dimensions.

A loop can have two variables. For a map they are the key and the value, for everything else the position and the value:

```java
void main() {
    var ages = new TreeMap<String, int>();
    ages["Ann"] = 31;
    ages["Bob"] = 27;
    for (String name, int age : ages) print(name, age);     // Ann 31, then Bob 27

    String[] days = {"Mon", "Tue"};
    for (int i, String day : days) print(i, day);           // 0 Mon, then 1 Tue
}
```

An argument can be written as `{...}` without `new int[]`, because the parameter says what it has to be:

```java
void main() {
    var queue = new ArrayDeque<int[]>();
    queue.add({0, 0});                                      // Java: queue.add(new int[] {0, 0})
    print(queue.poll().length, max({3, 9, 2}));             // 2 9
}
```

## Grids

A `Cell` is a place in a grid, and `grid[cell]` is short for `grid[cell.row][cell.column]`. `around(grid, cell)` gives the cells above, left, right and below, and leaves out those outside the grid. So there is no need for arrays of directions, or for `r < 0 || r >= rows || c < 0 || c >= columns`:

```java
void main() {
    String[] map = ["S.#.",
                    "..#.",
                    "#..G"];
    int[][] steps = new int[3][4];
    var queue = [new Cell(0, 0)];
    for (int i = 0; i < queue.size(); i++) {
        Cell at = queue[i];
        for (Cell next : around(map, at)) {
            if (map[next] == '#' || steps[next] > 0) continue;
            steps[next] = steps[at] + 1;
            queue.add(next);
        }
    }
    print(steps[new Cell(2, 3)]);                           // 5
}
```

With [`search`](references.md#shortest-ways), the same is one line:

```java
void main() {
    String[] map = ["S.#.", "..#.", "#..G"];
    var steps = search(new Cell(0, 0), at -> around(map, at).filter(next -> map[next] != '#'));
    print(steps[new Cell(2, 3)]);                           // 5
    print(steps.path(new Cell(2, 3)).take(3));              // [(0, 0), (0, 1), (1, 1)]
}
```

| | |
|---|---|
| `around(grid, cell, diagonal = true)` | all 8 cells around it |
| `inside(grid, cell)` | whether the grid has this cell |
| `cell + new Cell(0, 1)` | the cell to the right; `-` works too |
| `cell.row`, `cell.column` | its parts, which can change |
| `a == b`, `new HashSet<Cell>()` | cells are compared by their row and column |

A grid is an array of arrays or of texts, such as `int[][]`, `char[][]` or `String[]`, and its rows can have different lengths. The cells always come row by row, from the left to the right. They are stored in place, without the garbage collector. The loop with the queue takes about 0.8 times as long as the usual one with an `int[]` for each place, and `search` with cells about 4 times as long. A class or record of your own with the name `Cell` goes first.

## Chains

Arrays, lists, sets and ranges have functions that can stand one after the other. Java needs streams for that; here you just write them down:

```java
void main() {
    int[] a = {5, 3, 8, 1, 9, 2};
    print(a.filter(x -> x > 2).map(x -> x * 10));           // [50, 30, 80, 90]
    print(a.filter(x -> x > 2).map(x -> x * 10).sum());     // 250
    print(range(1, 101).filter(x -> x % 3 == 0).take(4));   // [3, 6, 9, 12]
    print(range(5), range(10, 0, -3));                      // [0, 1, 2, 3, 4] [10, 7, 4, 1]
    for (int i : range(3)) printf(i, "");                   // 0 1 2
    print();

    var lines = ["to be or", "not to be"];
    var words = lines.map(l -> l.split(" ")).flatten();
    print(words.distinct(), words.countBy(w -> w));         // [to, be, or, not] {to=2, be=2, or=1, not=1}
    print(words.find(w -> w.length() > 2));                 // not
    print(words.toMap(w -> w, w -> w.length()));            // {to=2, be=2, or=2, not=3}
}
```

If the compiler sees the whole chain and its lambdas, it makes one loop of it, without the arrays and lists in between. So it costs no more than a loop written by hand, and each item goes through all steps before the next one starts. `range(1, 1_000_000_000).filter(...).take(3)` stops after the third.

| Step | Gives |
|---|---|
| `map(x -> ...)`, `filter(x -> ...)` | the results, or the items that pass the test |
| `take(3)`, `skip(3)`, `takeWhile(...)`, `skipWhile(...)` | the first items, or the rest |
| `distinct()`, `sorted()`, `sorted(p -> p.age)`, `flatten()` | each item once, in order, or what is in the inner lists |

| End | Gives |
|---|---|
| `sum()`, `mean()`, `max()`, `min()`, `count(...)` | a number or an item |
| `any(...)`, `all(...)`, `find(...)` | whether some or all pass, and the first one that does, or `null` |
| `reduce(1, (a, b) -> a * b)` | everything put together |
| `join(", ")`, `groupBy(...)`, `countBy(...)` | a text or a map |
| `toList()`, `toSet()`, `toMap(key, value)`, `toIntArray()` | another collection |
| `forEach(x -> ...)` | nothing; it does something with each item |

An array gives arrays, and every collection gives lists. `multithread(list, x -> ...)` does the work of `map` [on all processors](threads.md).

`Stream`, `IntStream` and `Collectors` only exist in `.java` files, where the compiler turns them into loops in the same way. In Eer, the error says what to write:

| Java | Eer |
|---|---|
| `list.stream().map(f).toList()` | `list.map(f)` |
| `IntStream.range(0, n)`, `rangeClosed(1, n)` | `range(n)`, `range(1, n + 1)` |
| `limit(3)`, `dropWhile(f)`, `anyMatch(f)`, `average()` | `take(3)`, `skipWhile(f)`, `any(f)`, `mean()` |
| `flatMap(x -> x.items().stream())` | `map(x -> x.items).flatten()` |
| `filter(f).findFirst().orElse(null)` | `find(f)` |
| `collect(Collectors.joining(", "))` | `join(", ")` |
| `collect(Collectors.groupingBy(f, Collectors.counting()))` | `countBy(f)` |

## Calculate with whole lists

`each` in front of the name of a list or an array takes its items one after the other. The calculation around it runs for every item:

```java
record Person(String name, int age) {
    void greet() { print("I am " + name); }
}

void main() {
    double[] price = [1.5, 2, 3];
    int[] count = [2, 1, 4];
    print(sum(each price * each count));       // 17.0
    print(each count * 2);                     // [4, 2, 8]

    List<Person> people = [new Person("Ada", 36), new Person("Bo", 12)];
    print(each people.name);                   // [Ada, Bo]
    print(max(each people.age));               // 36
    print(all(each people.age > 17));          // false
    each people.greet();                       // I am Ada, then I am Bo
}
```

- The calculation goes as far as the expression does: to the end of an argument, or of the value after `=` or `return`. Its results are a list, or an array if the first `each` has an array.
- What follows the name belongs to each item: `each words.length()` gives the lengths. For a list that has no name of its own, such as `shop.prices`, write `var prices = shop.prices;` first.
- Several lists go forward together. They need the same length, or else there is an `ArgumentException`.
- `each` reaches through functions for single numbers: `sum(abs(each a - each b))`, `sqrt`, `pow`, `round`, and `max` and `min` with two values. All other functions get the whole list; for your own ones, there is `a.map(f)`.
- It runs as one loop, as fast as one written by hand, and `sum`, `max`, `all` and the like create no list on the way.
- `each` reads items and calls their methods. To set something in each item, write a loop.

## Lists that never change

As in Java, `List.of(...)`, `Set.of(...)` and `Map.of(...)` never change. A program that ends because it tried says what to do:

```
UnsupportedException
    at Globals.sort
    at main(ski.eer:4)
help: this list never changes, like those of `List.of` and the `toList()` of a stream; `new ArrayList<>(list)` makes a copy that can
```

The same goes for a list that changes while a loop goes over it. `list.removeIf(x -> x < 0)` removes items without a loop.

## Count

In a map, `++`, `--`, `+=` and `-=` start at 0, or at an empty text:

```java
void main() {
    var counts = new HashMap<String, int>();
    for (String word : "to be or not to be".split(" ")) counts[word]++;
    print(counts);                                          // {to=2, be=2, or=1, not=1}
}
```

If the values are lists, sets, queues or maps, adding to a missing one creates it:

```java
void main() {
    var roads = new HashMap<String, List<String>>();
    roads["Austin"].add("Dallas");
    roads["Austin"].add("Houston");
    print(roads);                                           // {Austin=[Dallas, Houston]}

    var scores = new TreeMap<String, Map<int, int>>();
    scores["Ada"][1] = 50;
    scores["Ada"][2] += 8;
    print(scores);                                          // {Ada={1=50, 2=8}}

    print(roads["Waco"], roads.size());                     // null 1
}
```

Only methods that add do this, such as `add`, `push`, `put` and `merge`, and `[ ]` with a new value. Reading never creates
anything, so `roads["Waco"]` stays `null`. A `List` becomes an `ArrayList`, a `Set` a `HashSet`, a `Map` a `HashMap`.

## Everyday calls

```java
void main() {
    int[] numbers = {3, 1, 2};
    print(sum(numbers), max(numbers), min(numbers));        // 6 3 1
    print(sum(numbers, x -> x * x));                        // 14, the sum of the squares
    sort(numbers);
    reverse(numbers);
    print(numbers);                                         // [3, 2, 1]
    shuffle(numbers);

    var words = ["sun", "moon", "star"];
    print(words.map(w -> w.length()));                      // [3, 4, 4]
    print(words.filter(w -> w.length() > 3));               // [moon, star]
    print(count(words, w -> w.length() == 4));              // 2, how many pass the test
    print(join(words, ", "), indexOf(numbers, 2));          // sun, moon, star 2
    print(max(2, 5), sqrt(16), abs(-3), round(2.6));        // 5 4.0 3 3
    print(max(2, 5, 3), min(4, 1.5, 3, 8));                 // 5 1.5
}
```

All of these can also stand after the list or the array, whichever you find easier to read. The names are `sort`, `sorted`, `reverse`, `rotate`, `shuffle`, `swap`, `fill`, `replace`, `slice`, `resized`, `equal`, `binarySearch`, `lowerBound`, `upperBound`, `sum`, `mean`, `max`, `min`, `count`, `any`, `all`, `groupBy`, `join`, `indexOf`, `contains`, and for lists `toIntArray`, `toLongArray` and `toDoubleArray`:

```java
void main() {
    int[] a = {3, 1, 2};
    a.sort();
    a.swap(0, 2);
    print(a, a.sum(), a.max(), a.contains(2));      // [3, 2, 1] 6 3 true

    var names = new HashSet<String>(["Cy", "Al", "Bo"]);
    for (String name : names.sorted()) print(name); // Al, Bo, Cy; sorted() makes a copy
    print(names.sorted().join(" < "));              // Al < Bo < Cy

    var groups = names.groupBy(name -> name.length());
    print(groups, names.any(n -> n == "Bo"));       // {2=[Cy, Al, Bo]} true
    var list = [4, 5];
    int[] plain = list.toIntArray();

    int[][] distance = new int[3][3];
    distance.fill(-1);                              // in all rows
    print(gcd(12, 18), lcm(4, 6));                  // 6 12
    print("stressed".reversed());                   // desserts
}
```

If a class has a method of that name itself, the call means that one.

In something sorted, `lowerBound` says how many items are less than a value, which is also the place of the first one that is not. `upperBound` is the place behind the last one that is not greater:

```java
void main() {
    int[] a = {1, 3, 3, 3, 8};
    print(a.lowerBound(3), a.upperBound(3));        // 1 4
    print(a.upperBound(3) - a.lowerBound(3));       // 3, how many there are
    print(a.lowerBound(9));                         // 5, all are less
}
```

They take about log n steps. `binarySearch` is like in Java: it finds any one of several equal items.

### Instead of `Arrays` and `Collections`

Java's `Arrays` and `Collections` only exist in `.java` files. In Eer, short functions do the same for lists and arrays, and if you write `Collections.sort(list)`, the error says which one:

```java
void main() {
    int[] a = {1, 2, 3, 4, 5};
    a.rotate(2);
    print(a, a.slice(1, 3), a.slice(3));            // [4, 5, 1, 2, 3] [5, 1] [2, 3]
    a.fill(i -> i * i);
    print(a, a.resized(3));                         // [0, 1, 4, 9, 16] [0, 1, 4]
    print(equal(a, a.clone()), compare("a", "b"));  // true -1

    String[] names = {"Al", "Cy", "Bo"};
    sort(names, descending());
    print(names);                                   // [Cy, Bo, Al]
}
```

| Java | Eer |
|---|---|
| `Collections.sort(x)`, `Arrays.sort(x)` | `sort(x)`, `sort(x, from, to)`, `sort(x, p -> p.age)` |
| `Collections.reverse(x)`, `rotate`, `shuffle`, `swap` | `reverse(x)`, `rotate(x, 2)`, `shuffle(x)`, `swap(x, i, j)` |
| `Collections.reverseOrder()` | `descending()`, `descending(p -> p.age)` |
| `Comparator.comparing(Person::age).thenComparing(Person::name)` | `p -> [p.age, p.name]`, or `by(p -> p.age).then(p -> p.name)` |
| `Collections.max(x)`, `frequency(x, v)`, `replaceAll(x, a, b)` | `max(x)`, `count(x, v)`, `replace(x, a, b)` |
| `Collections.nCopies(3, v)` | `copies(v, 3)`, a list that can change |
| `Collections.unmodifiableList(x)`, `synchronizedMap(x)` | `readOnly(x)`, `threadSafe(x)` |
| `Arrays.toString(a)`, `Arrays.deepToString(a)` | `print(a)`, `a.toString()` |
| `Arrays.equals(a, b)`, `deepEquals`, `hashCode`, `mismatch` | `equal(a, b)`, `hash(a)`, `firstDifference(a, b)` |
| `Arrays.copyOf(a, n)`, `copyOfRange(a, i, j)` | `resized(a, n)`, `slice(a, i, j)` |
| `Arrays.fill(a, v)`, `Arrays.setAll(a, i -> ...)` | `fill(a, v)`, `fill(a, i -> ...)` |
| `Arrays.asList(1, 2)`, `Arrays.stream(a).sum()` | `[1, 2]`, `sum(a)` |

`sum` never gives a wrong number. The sum of `int`s is a `long`, where it always fits. If you need another type, the variable decides, as with `input()`:

```java
void main() {
    int[] numbers = {1, 2, 3};
    var total = sum(numbers);                       // a long
    int small = sum(numbers);                       // an int; a MathException if it does not fit
    long[] large = {long.max, 1};
    bigint exact = sum(large);                      // always right; as a long, this one would be an error
    print(total, small, exact);                     // 6 6 9223372036854775808
}
```

A function of your own with the same name always comes first. In `.java` files, sorting and counting follow Java's rules.
