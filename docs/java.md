# From Java 26 to Eer

What became of the parts of Java, package by package, after going through the [documentation of Java 26](https://docs.oracle.com/en/java/javase/26/docs/api/java.base/module-summary.html). Each is one of these:

- **Replaced:** something shorter does the same. The old form is an error in `.eer` files, and the error says what to write.
- **Left out:** nobody needs it in Eer, or Java itself advises against it.
- **Kept:** it works as in Java.
- **Missing:** Eer has nothing for it yet.

Files that end in `.java` keep the old forms, because they are Java. An old form in a comment or a class of your own with such a name is no problem.

## The language

| Java | Eer | |
|---|---|---|
| `public class Main { public static void main(String[] args) {` | `void main() {` | Replaced |
| `System.out.println(x)`, `System.out.print(x)`, `IO.println(x)` | `print(x)`, `printf(x)` | Replaced |
| `public` | everything is public that is not `private` | Left out |
| `static` before functions outside of classes | nothing | Left out |
| `throws IOException`, `catch (IOException e)` | nothing, and `catch (e)` or `catch (FileException e)` | Replaced |
| `import java.util.*;` | nothing | Left out |
| `@FunctionalInterface`, `@SuppressWarnings`, `@SafeVarargs`, `@Deprecated` | nothing | Left out |
| `@Stable`, `@ForceInline`, `@AOTRuntimeSetup` and others from inside the JDK | nothing; `@Inline` for a function that is called very often | Left out |
| `@Override` | the same; it catches typing mistakes | Kept |
| `new int[] {1, 2}` as an argument | `{1, 2}` | Kept, but not needed |
| `BigInteger`, `BigDecimal`, `short`, `float` | `bigint`, `decimal`, `int`, `double` | Replaced |
| `for (int i = 0; i < n; i++)` | the same, or `for (int i < n)` | Kept |
| `case 1 -> { return "one"; }` | `case 1 -> return "one";`, and the same with `continue` | Kept, but not needed |
| records, enums, sealed types, patterns, `switch`, text blocks, `var` | the same | Kept |

## `java.lang`

| Java | Eer | |
|---|---|---|
| `Integer.MAX_VALUE`, `Double.POSITIVE_INFINITY`, `Double.NaN` | `int.max`, `double.infinity`, `double.nan` | Replaced |
| `Integer.parseInt(s)`, `Integer.parseInt(s, 2)` | `s.toInt()`, `int.parse(s, 2)` | Replaced |
| `Integer.toString(n, 2)`, `Integer.bitCount(n)`, `Character.isDigit(c)` | `n.toString(2)`, `n.bitCount()`, `c.isDigit()` | Replaced |
| `new Integer(5)`, `Integer.valueOf(5)` | `5` | Left out |
| `Math.max(a, b)`, `StrictMath.sqrt(x)`, `Math.PI` | `max(a, b)`, `sqrt(x)`, `PI` | Replaced |
| `String.valueOf(x)`, `String.format(...)`, `String.join(", ", list)` | `"" + x`, `format(...)`, `join(list, ", ")` | Replaced |
| `StringBuilder`, `StringBuffer` | `string` ([more](text.md)) | Replaced |
| `text.chars()`, `text.lines()` | `for (char c : text)`, `text.split("\n")` | Replaced |
| `System.nanoTime()`, `currentTimeMillis()`, `getenv`, `exit`, `arraycopy` | `nanos()`, `millis()`, `env(name)`, `exit()`, `copy(a, i, b, j, n)` | Replaced |
| `Runnable` | `() -> void` | Replaced |
| `Thread.sleep(500)`, `Thread.startVirtualThread(f)` | `sleep(500)`, `start(f)` ([more](threads.md)) | Replaced |
| `Runtime.getRuntime().availableProcessors()` | `processors()` | Replaced |
| `ThreadLocal`, `ScopedValue` | a variable around the lambda | Replaced |
| `LazyConstant` (preview) | `static final`, which is worked out when it is first needed | Replaced |
| `SecurityManager`, `ThreadGroup`, `finalize()`, `Runtime.runFinalization()` | nothing; Java has given them up | Left out |
| `Object`, `Comparable`, `Iterable`, `AutoCloseable`, `CharSequence`, `Number`, `Class`, `Thread`, all exceptions | the same | Kept |
| `Process`, `ProcessBuilder`, `ProcessHandle`, `StackWalker`, `ClassLoader`, `Module`, `System.Logger` | | Missing |

## `java.util`

| Java | Eer | |
|---|---|---|
| `Collections.sort(list)`, `reverse`, `shuffle`, `max`, … | `sort(list)` or `list.sort()`, … ([all of them](collections.md#instead-of-arrays-and-collections)) | Replaced |
| `Arrays.sort(a)`, `fill`, `equals`, `copyOf`, `toString`, … | `sort(a)`, `fill(a, 0)`, `equal(a, b)`, `resized(a, 5)`, `print(a)`, … | Replaced |
| `Objects.equals(a, b)`, `Objects.hash(a, b)`, `requireNonNull` | `equal(a, b)`, `hash(a, b)`, nothing | Replaced |
| `Comparator.comparing(f).thenComparing(g)` | `p -> [p.age, p.name]`, or `by(f).then(g)` | Replaced |
| `Scanner` | `input()` ([more](input.md)) | Replaced |
| `StringTokenizer`, `StringJoiner`, `Formatter`, `HexFormat` | `split`, `join`, `format`, `n.toString(16)` | Replaced |
| `Vector`, `Hashtable`, `Dictionary`, `Enumeration` | `ArrayList`, `HashMap`, `HashMap`, `for` | Replaced |
| `OptionalInt`, `OptionalLong`, `OptionalDouble` | `int?`, `long?`, `double?` | Replaced |
| `TimerTask`, `timer.schedule(...)` | `after(500, f)`, `every(500, f)`, which give a `Timer` to stop them | Replaced |
| `Date`, `Calendar`, `TimeZone` | `today()`, `now()` ([more](dates.md)) | Replaced |
| `Observable`, `Observer` | a list of functions | Left out |
| `SplittableRandom` | `random(1, 6)`, or `new Random(5)` | Replaced |
| `ArrayList`, `ArrayDeque`, `HashMap`, `HashSet`, `TreeMap`, `TreeSet`, `PriorityQueue`, `BitSet`, `EnumMap`, `EnumSet`, `Stack`, `Iterator`, `Optional`, `Random`, `UUID`, `Properties`, `Base64` and their interfaces | the same | Kept |
| `LinkedHashMap`, `LinkedHashSet` | the same, but hardly needed: `HashMap` and `HashSet` keep the order, too | Kept |
| `LinkedList` | the same; `ArrayList` and `ArrayDeque` are faster | Kept |
| `WeakHashMap`, `ResourceBundle`, `ServiceLoader`, `Currency`, most of `Locale` | | Missing |

## `java.util.function`

All 43 interfaces are replaced by function types. `Function<String, Integer>` is `(String) -> int`, `BiConsumer<A, B>` is `(A, B) -> void`, and `IntBinaryOperator` is `(int, int) -> int`. You call them like any function: `f(x)`, not `f.apply(x)`.

## `java.util.stream`

| Java | Eer | |
|---|---|---|
| `list.stream().map(f).toList()`, `Arrays.stream(a).sum()` | `list.map(f)`, `a.sum()` ([more](collections.md#chains)) | Replaced |
| `IntStream.range(0, n)`, `rangeClosed(1, n)` | `range(n)`, `range(1, n + 1)` | Replaced |
| `Collectors.toMap`, `groupingBy`, `counting`, `joining` | `toMap(key, value)`, `groupBy(key)`, `countBy(key)`, `join(", ")` | Replaced |
| `parallelStream()` | `multithread(list, x -> ...)` | Replaced |
| `Gatherers.fold`, `Gatherers.mapConcurrent` | `reduce(start, f)`, `multithread(list, f)` | Replaced |
| `Stream.iterate`, `Stream.generate`, `Spliterator`, `Gatherers.windowFixed` | a loop | Left out |

## `java.util.concurrent`

| Java | Eer | |
|---|---|---|
| `ExecutorService`, `Executors.newFixedThreadPool(4)`, `ThreadPoolExecutor` | `new Pool(4)` | Replaced |
| `Callable`, `FutureTask`, `CompletableFuture.supplyAsync(f)` | `start(f)`, which gives a `Future` | Replaced |
| `ScheduledExecutorService` | `after(500, f)`, `every(500, f)` | Replaced |
| `ForkJoinPool`, `RecursiveTask`, `StructuredTaskScope` (preview) | `multithread(() -> left(), () -> right())` | Replaced |
| `ThreadLocalRandom` | `random(1, 6)` | Replaced |
| `ThreadFactory`, `RejectedExecutionHandler` | nothing | Left out |
| `Phaser`, `Exchanger`, `Flow` | `CyclicBarrier`, a queue | Left out |
| `Future`, `CompletableFuture`, `ConcurrentHashMap` and the other collections, blocking queues, `CountDownLatch`, `CyclicBarrier`, `Semaphore`, `atomic`, `locks` | the same | Kept |

## Files and streams of bytes: `java.io`, `java.nio`

| Java | Eer | |
|---|---|---|
| `Files.readString(Path.of(p))`, `BufferedReader`, `FileReader` | `readFile(p)`, `readLines(p)`, `input.readFile(p)` ([more](files.md)) | Replaced |
| `Files.writeString`, `FileWriter`, `PrintWriter` | `writeFile(p, text)`, `appendFile(p, text)` | Replaced |
| `File`, `Files.exists`, `copy`, `move`, `createDirectories`, `list` | `fileExists(p)`, `copyFile`, `moveFile`, `makeFolder`, `listFiles` | Replaced |
| `InputStream`, `OutputStream` and all that wrap them | `readBytes(p)`, `writeFile(p, bytes)` | Replaced |
| `IOException`, `UncheckedIOException` | `FileException` ([all names](#exceptions)) | Replaced |
| `Serializable`, `ObjectOutputStream` | `toJson(x)`, `fromJson(text)` ([more](json.md)) | Replaced |
| `Console` | `input("Your name: ")` | Replaced |
| `ByteBuffer`, `java.lang.foreign`, `sun.misc.Unsafe` | pointers in `unsafe { }` ([more](hardware.md)) | Replaced |
| `Path`, `StandardCharsets` | the same | Kept |
| `java.nio.channels`, `WatchService`, `FileVisitor`, attributes of files | | Missing |

## Exceptions

They have shorter names, also in the message when a program stops. None has to be declared, `catch (e)` takes any, and an own one is `class BankException extends Exception {}`. If the kind does not matter, a text is enough:

```java
int withdraw(int balance, int amount) {
    if (amount > balance) throw "only " + balance + " left";      // new Exception("only ... left")
    return balance - amount;
}
```

| Java | Eer |
|---|---|
| `RuntimeException` | `Exception` |
| `IllegalArgumentException` | `ArgumentException` |
| `IllegalStateException` | `StateException` |
| `IndexOutOfBoundsException` and those for arrays and text | `IndexException` |
| `NullPointerException` | `NullException` |
| `NumberFormatException` | `NumberException` |
| `ArithmeticException` | `MathException` |
| `NoSuchElementException` | `MissingException` |
| `InputMismatchException` | `InputException` |
| `UnsupportedOperationException` | `UnsupportedException` |
| `ClassCastException` | `CastException` |
| `ConcurrentModificationException` | `ChangedException` |
| `NegativeArraySizeException` | `SizeException` |
| `IOException` | `FileException` |

The others are the same as in Java. Programs in `.java` files use and print Java's names.

## The rest

| Java | Eer | |
|---|---|---|
| `java.math` | `bigint`, `decimal`, `RoundingMode` ([more](numbers.md)) | Replaced |
| `java.time` | `LocalDate`, `LocalDateTime`, `Instant`, `Duration`, `Period` and more, with `<` and `today()` | Kept |
| `ZonedDateTime`, `ZoneId`, other calendars | | Missing |
| `java.text`: `DecimalFormat`, `SimpleDateFormat`, `MessageFormat` | `format("%,.2f", x)`, `date.format("dd.MM.yyyy")` | Replaced |
| `java.util.regex` | the same | Kept |
| `java.net.http`, `URL`, `HttpURLConnection` | `fetch(url)` ([more](web.md)) | Replaced |
| `com.sun.net.httpserver` | `serve(8080, request -> ...)` ([more](web-server.md)) | Replaced |
| `Socket`, `ServerSocket`, `DatagramSocket` | | Missing |
| `java.lang.invoke`, `VarHandle` | function types, `AtomicInteger`, `Atomic.add(&x, 1)` | Replaced |
| `java.lang.reflect`, `java.lang.classfile`, `java.lang.module`, `java.lang.constant` | nothing; programs are compiled before they run | Left out |
| `java.security`, `javax.crypto`, `java.util.zip`, `java.util.jar` | | Missing |
| Swing, AWT, JDBC, logging, XML, RMI and the other modules | | Missing |
