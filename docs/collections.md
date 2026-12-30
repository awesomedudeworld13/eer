# Lists, sorting and counting

`ArrayList`, `HashMap`, `PriorityQueue` and the others work as in Java. Common things take fewer words.

## Sort by a value

Where Java needs a `Comparator`, a lambda with one parameter says what to sort by:

```java
record Person(String name, int age, double height) {}

void main() {
    var people = new ArrayList<Person>(List.of(new Person("Ann", 30, 1.62), new Person("Bo", 25, 1.95)));

    sort(people, p -> p.age());                             // youngest first
    sort(people, p -> -p.height());                         // tallest first
    print(max(people, p -> p.age()).name());                // Ann

    var queue = new PriorityQueue<Person>(p -> p.age());    // anything that takes a Comparator
    queue.addAll(people);
    print(queue.poll().name());                             // Bo
}
```

With two parameters it compares two items, and may return any kind of number. Java only allows `int`, and `(int) (a - b)` sorts wrongly if the difference is below 1:

```java
void main() {
    var pq = new PriorityQueue<double[]>((a, b) -> a[1] - b[1]);
    pq.add(new double[] {1, 0.5});
    pq.add(new double[] {2, 0.2});
    print(pq.poll()[0]);                                    // 2.0
}
```

`sort` works on lists and arrays, also written as `people.sort(p -> p.age())`, and never takes more than about n log n steps, whatever the input is. Numbers are sorted like in C++'s `std::sort`: quicksort, which changes to heapsort if it goes badly. Everything else is sorted by merging, so items that are equal keep their order.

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

## Streams

Streams work as in Java. If the compiler sees the whole chain and its lambdas, it turns the chain into one loop, so it costs no more than a loop written by hand:

```java
void main() {
    int[] numbers = {1, 2, 3, 4};
    print(IntStream.of(numbers).filter(x -> x % 2 == 0).map(x -> x * 3).sum());    // 18
}
```

This works for arrays, collections, `range` and `of`, with `filter`, the kinds of `map`, `peek`, `limit`, `skip`, `distinct`, `takeWhile` and `boxed`, up to `sum`, `count`, `average`, `min()`, `max()`, `reduce`, `forEach`, `anyMatch` and its like, `findFirst`, `collect`, `toList` and `toArray()`. Other steps, such as `sorted()`, run as before, and what follows them becomes a loop. A stream in a variable and a parallel one are left as they are.

## Lists that never change

As in Java, `List.of(...)`, `Set.of(...)`, `Map.of(...)` and the `toList()` of a stream never change. A program that ends because it tried says what to do:

```
UnsupportedOperationException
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

    var words = List.of("sun", "moon", "star");
    print(words.map(w -> w.length()));                      // [3, 4, 4]
    print(words.filter(w -> w.length() > 3));               // [moon, star]
    print(count(words, w -> w.length() == 4));              // 2, how many pass the test
    print(join(words, ", "), indexOf(numbers, 2));          // sun, moon, star 2
    print(max(2, 5), sqrt(16), abs(-3), round(2.6));        // 5 4.0 3 3
    print(max(2, 5, 3), min(4, 1.5, 3, 8));                 // 5 1.5
}
```

All of these can also stand after the list or the array, whichever you find easier to read. The names are `sort`, `sorted`, `reverse`, `rotate`, `shuffle`, `swap`, `fill`, `replace`, `slice`, `resized`, `equal`, `binarySearch`, `sum`, `mean`, `max`, `min`, `count`, `any`, `all`, `groupBy`, `join`, `indexOf`, `contains`, and for lists `toIntArray`, `toLongArray` and `toDoubleArray`:

```java
void main() {
    int[] a = {3, 1, 2};
    a.sort();
    a.swap(0, 2);
    print(a, a.sum(), a.max(), a.contains(2));      // [3, 2, 1] 6 3 true

    var names = new HashSet<String>(List.of("Cy", "Al", "Bo"));
    for (String name : names.sorted()) print(name); // Al, Bo, Cy; sorted() makes a copy
    print(names.sorted().join(" < "));              // Al < Bo < Cy

    var groups = names.groupBy(name -> name.length());
    print(groups, names.any(n -> n == "Bo"));       // {2=[Cy, Al, Bo]} true
    var list = new ArrayList<Integer>(List.of(4, 5));
    int[] plain = list.toIntArray();

    int[][] distance = new int[3][3];
    distance.fill(-1);                              // in all rows
    print(gcd(12, 18), lcm(4, 6));                  // 6 12
    print("stressed".reversed());                   // desserts
}
```

If a class has a method of that name itself, the call means that one.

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
| `Comparator.comparing(Person::age).thenComparing(Person::name)` | `by(p -> p.age).then(p -> p.name)` |
| `Collections.max(x)`, `frequency(x, v)`, `replaceAll(x, a, b)` | `max(x)`, `count(x, v)`, `replace(x, a, b)` |
| `Collections.nCopies(3, v)` | `copies(v, 3)`, a list that can change |
| `Collections.unmodifiableList(x)`, `synchronizedMap(x)` | `readOnly(x)`, `threadSafe(x)` |
| `Arrays.toString(a)`, `Arrays.deepToString(a)` | `print(a)`, `a.toString()` |
| `Arrays.equals(a, b)`, `deepEquals`, `hashCode`, `mismatch` | `equal(a, b)`, `hash(a)`, `firstDifference(a, b)` |
| `Arrays.copyOf(a, n)`, `copyOfRange(a, i, j)` | `resized(a, n)`, `slice(a, i, j)` |
| `Arrays.fill(a, v)`, `Arrays.setAll(a, i -> ...)` | `fill(a, v)`, `fill(a, i -> ...)` |
| `Arrays.asList(1, 2)`, `Arrays.stream(a).sum()` | `List.of(1, 2)`, `sum(a)` |

`sum` never gives a wrong number. The sum of `int`s is a `long`, where it always fits. If you need another type, the variable decides, as with `input()`:

```java
void main() {
    int[] numbers = {1, 2, 3};
    var total = sum(numbers);                       // a long
    int small = sum(numbers);                       // an int; an ArithmeticException if it does not fit
    long[] large = {long.max, 1};
    bigint exact = sum(large);                      // always right; as a long, this one would be an error
    print(total, small, exact);                     // 6 6 9223372036854775808
}
```

The `sum()` of a stream goes past the largest number without a word, as in Java.

`map` and `filter` give a new list. For longer chains, `stream()` is there as in Java.

A function of your own with the same name always comes first. In `.java` files, sorting and counting follow Java's rules.
