//! What stands in place of Java's helper classes. `Arrays`, `Math`, `System` and the like do the
//! work inside the library and in `.java` files, but programs in Eer use short names.

use super::*;

/// The names of exceptions in Eer, and in Java.
const EXCEPTIONS: &[(&str, &str)] = &[
    ("ArgumentException", "IllegalArgumentException"),
    ("StateException", "IllegalStateException"),
    ("IndexException", "IndexOutOfBoundsException"),
    ("IndexException", "ArrayIndexOutOfBoundsException"),
    ("IndexException", "StringIndexOutOfBoundsException"),
    ("NullException", "NullPointerException"),
    ("NumberException", "NumberFormatException"),
    ("MissingException", "NoSuchElementException"),
    ("InputException", "InputMismatchException"),
    ("UnsupportedException", "UnsupportedOperationException"),
    ("CastException", "ClassCastException"),
    ("MathException", "ArithmeticException"),
    ("ChangedException", "ConcurrentModificationException"),
    ("SizeException", "NegativeArraySizeException"),
    ("FileException", "IOException"),
    ("Exception", "RuntimeException"),
];

/// The class of Java behind a short name.
pub(crate) fn long_exception(name: &str) -> Option<&'static str> {
    EXCEPTIONS.iter().find(|(short, _)| *short == name && *short != "Exception").map(|e| e.1)
}

pub(crate) fn short_exception(name: &str) -> Option<&'static str> {
    EXCEPTIONS.iter().find(|(_, long)| *long == name).map(|e| e.0)
}

/// What to write instead of a function of `Arrays` or `Collections`.
fn of_collections(name: &str) -> Option<&'static str> {
    Some(match name {
        "parallelSort" => "write `parallelSort(items)`; `sort(items)` does the same on one processor",
        "sort" => "write `sort(items)`, `sort(items, x -> x.age)` or `items.sort()`",
        "reverse" => "write `reverse(items)` or `items.reverse()`",
        "rotate" => "write `rotate(items, 2)` or `items.rotate(2)`",
        "shuffle" => "write `shuffle(items)` or `items.shuffle()`",
        "swap" => "write `swap(items, i, j)` or `items.swap(i, j)`",
        "fill" => "write `fill(items, value)` or `items.fill(value)`",
        "setAll" | "parallelSetAll" => "write `fill(items, i -> i * 2)`, where `i` is the position",
        "max" => "write `max(items)` or `items.max()`",
        "min" => "write `min(items)` or `items.min()`",
        "frequency" => "write `count(items, value)` or `items.count(value)`",
        "binarySearch" => "write `binarySearch(items, value)` or `items.binarySearch(value)`",
        "replaceAll" => "write `replace(items, old, new)` or `items.replace(old, new)`",
        "copyOf" => "write `resized(array, length)`, or `array.clone()` for a copy of the same length",
        "copyOfRange" => "write `slice(array, from, to)` or `array.slice(from, to)`",
        "copy" => "write `new ArrayList<>(list)` for a copy",
        "toString" | "deepToString" => "an array shows what is in it: `print(array)`, `\"\" + array` or `array.toString()`",
        "equals" | "deepEquals" => "write `equal(a, b)` or `a.equal(b)`; it looks into inner arrays, too",
        "hashCode" | "deepHashCode" => "write `hash(array)`",
        "compare" => "write `compare(a, b)`",
        "mismatch" => "write `firstDifference(a, b)`",
        "disjoint" => "write `!any(a, x -> b.contains(x))`",
        "asList" => "write `[1, 2]`, or `array.toList()` for what is in an array",
        "stream" => "arrays have `map`, `filter`, `sum`, `max` and the like: `array.filter(x -> x > 0).sum()`",
        "parallelPrefix" => "a loop does this: `for (int i = 1; i < a.length; i++) a[i] += a[i - 1];`",
        "addAll" => "write `items.addAll([1, 2])`",
        "nCopies" => "write `copies(value, count)`",
        "reverseOrder" => "write `descending()`, or `descending(order)` to turn an order around",
        "emptyList" | "singletonList" => "write `[]` or `[item]`",
        "emptySet" | "singleton" => "write `Set.of()` or `Set.of(item)`",
        "emptyMap" | "singletonMap" => "write `Map.of()` or `Map.of(key, value)`",
        "unmodifiableList" | "unmodifiableSet" | "unmodifiableMap" | "unmodifiableCollection" => {
            "write `readOnly(items)`"
        }
        "synchronizedList" | "synchronizedSet" | "synchronizedMap" | "synchronizedCollection" => {
            "write `threadSafe(items)`"
        }
        "newSetFromMap" => "write `new HashSet<>()`",
        "asLifoQueue" => "use an `ArrayDeque` with `push` and `pop`",
        _ => return None,
    })
}

/// The same for `System`, `Objects`, `Comparator`, `String` and `Boolean`.
fn of_others(class: &str, name: &str) -> Option<&'static str> {
    Some(match (class, name) {
        ("System", "out") => "write `print(x)`, or `printf(x)` to stay on the line",
        ("System", "err") => "write `printError(x)`",
        ("System", "in") => "write `input()`, which gives the type that is needed: `int n = input();`",
        ("System", "currentTimeMillis") => "write `millis()`",
        ("System", "nanoTime") => "write `nanos()`",
        ("System", "arraycopy") => "write `copy(from, i, to, j, count)`, or `slice(array, from, to)` for a new array",
        ("System", "exit") => "write `exit()` or `exit(1)`",
        ("System", "getenv") => "write `env(\"HOME\")`, or `env()` for a map of all",
        ("System", "getProperty") => "write `property(\"os.name\")`",
        ("System", "setProperty" | "clearProperty") => "use a variable or a map of your own",
        ("System", "lineSeparator") => "write `\"\\n\"`",
        ("System", "identityHashCode") => "write `identityHash(x)`",
        ("System", "gc") => "write `collectGarbage()`",
        ("Objects", "equals" | "deepEquals") => "write `equal(a, b)`, which also works for `null` and arrays",
        ("Objects", "hash" | "hashCode") => "write `hash(a, b)`, which also works for `null` and arrays",
        ("Objects", "toString") => "write `\"\" + x`, which also works for `null`",
        ("Objects", "isNull" | "nonNull") => "write `x == null` or `x != null`",
        ("Objects", "requireNonNull") => "leave it out: using `null` is an error anyway, which says what was null",
        ("Objects", "requireNonNullElse" | "requireNonNullElseGet") => "write `x != null ? x : other`",
        ("Objects", "checkIndex" | "checkFromIndexSize" | "checkFromToIndex") => {
            "leave it out: arrays and lists check every index themselves"
        }
        ("Objects", "compare") => "write `order.compare(a, b)`",
        ("Objects", "toIdentityString") => "write `identityHash(x)`",
        ("Comparator", "comparing" | "comparingInt" | "comparingLong" | "comparingDouble") => {
            "write `sort(people, p -> p.age)`, or `sort(people, p -> [p.age, p.name])` for several keys"
        }
        ("Comparator", "naturalOrder") => "`sort(items)` uses it anyway; as a value, it is `ascending()`",
        ("Comparator", "reverseOrder") => "write `descending()`",
        ("Comparator", "nullsFirst") => "write `nullsFirst(order)`",
        ("Comparator", "nullsLast") => "write `nullsLast(order)`",
        ("String", "valueOf") => "write `\"\" + x`, or `new String(chars)` for an array of characters",
        ("String", "copyValueOf") => "write `new String(chars)`",
        ("String", "format") => "write `format(\"%.2f\", x)`",
        ("String", "join") => "write `join(items, \", \")` or `items.join(\", \")`",
        ("String", "CASE_INSENSITIVE_ORDER") => "write `(a, b) -> a.compareToIgnoreCase(b)`",
        ("Boolean", "TRUE") => "write `true`",
        ("Boolean", "FALSE") => "write `false`",
        ("Boolean", "parseBoolean") => "write `text == \"true\"`",
        ("Boolean", "logicalAnd") => "write `a & b`",
        ("Boolean", "logicalOr") => "write `a | b`",
        ("Boolean", "logicalXor") => "write `a ^ b`",
        _ => return None,
    })
}

/// What to use instead of a whole class.
fn of_types(name: &str) -> Option<&'static str> {
    Some(match name {
        // Functions have types of their own.
        "Runnable" => "write `() -> void`, and call it with `work()`",
        "Callable" | "Supplier" => "write `() -> T`, such as `() -> String`, and call it with `make()`",
        "Function" => "write `(A) -> B`, such as `(String) -> int`, and call it with `f(x)`",
        "BiFunction" => "write `(A, B) -> C`, such as `(String, int) -> String`, and call it with `f(a, b)`",
        "UnaryOperator" => "write `(T) -> T`, such as `(String) -> String`, and call it with `f(x)`",
        "BinaryOperator" => "write `(T, T) -> T`, such as `(String, String) -> String`, and call it with `f(a, b)`",
        "Consumer" => "write `(T) -> void`, such as `(String) -> void`, and call it with `f(x)`",
        "BiConsumer" => "write `(A, B) -> void`, such as `(String, int) -> void`, and call it with `f(a, b)`",
        "Predicate" => "write `(T) -> boolean`, such as `(String) -> boolean`, and call it with `test(x)`",
        "BiPredicate" => "write `(A, B) -> boolean`, such as `(String, int) -> boolean`, and call it with `test(a, b)`",
        "IntFunction" => "write `(int) -> T`",
        "LongFunction" => "write `(long) -> T`",
        "DoubleFunction" => "write `(double) -> T`",
        "ToIntFunction" => "write `(T) -> int`",
        "ToLongFunction" => "write `(T) -> long`",
        "ToDoubleFunction" => "write `(T) -> double`",
        "ToIntBiFunction" => "write `(A, B) -> int`",
        "ToLongBiFunction" => "write `(A, B) -> long`",
        "ToDoubleBiFunction" => "write `(A, B) -> double`",
        "IntToLongFunction" => "write `(int) -> long`",
        "IntToDoubleFunction" => "write `(int) -> double`",
        "LongToIntFunction" => "write `(long) -> int`",
        "LongToDoubleFunction" => "write `(long) -> double`",
        "DoubleToIntFunction" => "write `(double) -> int`",
        "DoubleToLongFunction" => "write `(double) -> long`",
        "IntUnaryOperator" => "write `(int) -> int`",
        "LongUnaryOperator" => "write `(long) -> long`",
        "DoubleUnaryOperator" => "write `(double) -> double`",
        "IntBinaryOperator" => "write `(int, int) -> int`",
        "LongBinaryOperator" => "write `(long, long) -> long`",
        "DoubleBinaryOperator" => "write `(double, double) -> double`",
        "IntPredicate" => "write `(int) -> boolean`",
        "LongPredicate" => "write `(long) -> boolean`",
        "DoublePredicate" => "write `(double) -> boolean`",
        "IntSupplier" => "write `() -> int`",
        "LongSupplier" => "write `() -> long`",
        "DoubleSupplier" => "write `() -> double`",
        "BooleanSupplier" => "write `() -> boolean`",
        "IntConsumer" => "write `(int) -> void`",
        "LongConsumer" => "write `(long) -> void`",
        "DoubleConsumer" => "write `(double) -> void`",
        "ObjIntConsumer" => "write `(T, int) -> void`",
        "ObjLongConsumer" => "write `(T, long) -> void`",
        "ObjDoubleConsumer" => "write `(T, double) -> void`",
        // Threads.
        "Executor" | "ExecutorService" | "AbstractExecutorService" | "ThreadPoolExecutor"
        | "ExecutorCompletionService" | "ForkJoinPool" => {
            "write `new Pool(4)` for four threads that wait for work, or `multithread(items, x -> ...)` to do it all now"
        }
        "ScheduledExecutorService" | "ScheduledThreadPoolExecutor" | "ScheduledFuture" | "TimerTask" => {
            "write `after(500, () -> ...)` or `every(500, () -> ...)`, with the time in milliseconds"
        }
        "ForkJoinTask" | "RecursiveTask" | "RecursiveAction" => {
            "write `multithread(() -> left(), () -> right())`, also inside of another one"
        }
        "FutureTask" | "RunnableFuture" => "write `Future<int> answer = start(() -> 6 * 7);`",
        "ThreadFactory" | "ThreadGroup" | "RejectedExecutionHandler" => "leave it out: `start` and `new Pool(4)` make their threads themselves",
        "ThreadLocalRandom" => "write `random()`, `random(1, 6)` or `random(list)`, which work in every thread",
        // Collections and text that better ones have replaced.
        "Vector" => "write `ArrayList`, or `threadSafe(new ArrayList<int>())` for several threads",
        "Hashtable" => "write `HashMap`, or `ConcurrentHashMap` for several threads",
        "Enumeration" => "write a `for` loop: `for (var x : items)`",
        "StringBuilder" | "StringBuffer" | "StringWriter" => {
            "write `string`: `string s = \"\"; s += 5;`; it also has `insert`, `reverse` and so on"
        }
        "StringTokenizer" => "write `text.split(\" \")`",
        "StringJoiner" => "write `join(items, \", \")`",
        "Formatter" | "DecimalFormat" => "write `format(\"%.2f\", x)`",
        // Files.
        "File" | "Paths" => "a path is a `String`: `readFile(\"a.txt\")`, `fileExists(path)`, `listFiles(folder)`",
        "Scanner" | "BufferedReader" | "InputStreamReader" | "Reader" => {
            "write `int n = input();` or `for (String line : readLines(path))`; `input.readFile(path)` reads large files"
        }
        "FileReader" | "StringReader" => "write `readFile(path)` or `readLines(path)`",
        "FileInputStream" | "BufferedInputStream" => "write `readBytes(path)`",
        "FileWriter" | "BufferedWriter" | "OutputStreamWriter" | "PrintWriter" | "Writer" | "PrintStream" => {
            "write `print(x)`, `writeFile(path, text)` or `appendFile(path, text)`"
        }
        "FileOutputStream" | "BufferedOutputStream" => "write `writeFile(path, bytes)`",
        // Chains.
        "Stream" | "IntStream" | "LongStream" | "DoubleStream" | "StreamSupport" => {
            "arrays, lists and `range(1, 10)` have `map`, `filter`, `take`, `sum` and so on themselves"
        }
        "Collectors" | "Collector" => {
            "write `toList()`, `toSet()`, `toMap(key, value)`, `groupBy(key)`, `countBy(key)` or `join(\", \")`"
        }
        "IntSummaryStatistics" | "LongSummaryStatistics" | "DoubleSummaryStatistics" => {
            "write `sum(items)`, `mean(items)`, `min(items)` and `max(items)`"
        }
        "IllegalArgumentException" => "write `ArgumentException`",
        "IllegalStateException" => "write `StateException`",
        "IndexOutOfBoundsException" | "ArrayIndexOutOfBoundsException" | "StringIndexOutOfBoundsException" => {
            "write `IndexException`"
        }
        "NullPointerException" => "write `NullException`",
        "NumberFormatException" => "write `NumberException`",
        "NoSuchElementException" => "write `MissingException`",
        "InputMismatchException" => "write `InputException`",
        "UnsupportedOperationException" => "write `UnsupportedException`",
        "ClassCastException" => "write `CastException`",
        "ArithmeticException" => "write `MathException`",
        "ConcurrentModificationException" => "write `ChangedException`",
        "NegativeArraySizeException" => "write `SizeException`",
        "RuntimeException" => "write `Exception`; nobody has to catch or declare any",
        "IOException" => "write `catch (e)`, or `FileException` for files only; nobody has to catch or declare it",
        "UncheckedIOException" | "FileNotFoundException" => "write `catch (e)`, or `FileException` for files only",
        "InputStream" | "ByteArrayInputStream" | "DataInputStream" | "FileChannel" | "RandomAccessFile" => {
            "write `readBytes(path)`, which gives a `byte[]`"
        }
        "OutputStream" | "ByteArrayOutputStream" | "DataOutputStream" => {
            "collect the bytes in an `ArrayList<byte>` or a `byte[]`, and write `writeFile(path, bytes)`"
        }
        "Closeable" => "write `AutoCloseable`",
        "Console" | "IO" => "write `print(x)` and `String name = input(\"Your name: \");`",
        "Serializable" | "Externalizable" | "ObjectOutputStream" | "ObjectInputStream" => {
            "write `toJson(x)` and `fromJson(text)`; they work with every class as it is"
        }
        // Dates.
        "Date" | "Calendar" | "GregorianCalendar" | "SimpleDateFormat" | "DateFormat" | "TimeZone" => {
            "write `today()` or `now()`, which give a `LocalDate` or a `LocalDateTime`"
        }
        // The web.
        "URL" | "URI" | "URLConnection" | "HttpURLConnection" | "HttpClient" | "HttpRequest" | "HttpResponse" => {
            "write `fetch(\"https://...\")`"
        }
        "HttpServer" | "ServerSocket" => "write `serve(8080, request -> \"Hello!\")`",
        // What the language or another class does.
        "Dictionary" => "write `HashMap`",
        "OptionalInt" | "OptionalLong" | "OptionalDouble" => "write `int?`, `long?` or `double?`, which can be `null`",
        "StrictMath" => "write `sqrt(x)` and so on; they give the same results everywhere",
        "Void" => "a function without a result is a `() -> void`",
        "CompletionStage" => "write `CompletableFuture`",
        "StructuredTaskScope" => "write `multithread(() -> left(), () -> right())`",
        "ThreadLocal" | "InheritableThreadLocal" | "ScopedValue" => {
            "pass the value on to the lambda, which can use every variable around it"
        }
        "Phaser" | "Exchanger" => "write `CyclicBarrier`, or use a `LinkedBlockingQueue`",
        "LazyConstant" => "write a `static final` field, which is worked out when it is first needed",
        "Observable" | "Observer" | "PropertyChangeListener" => {
            "keep a list of functions, such as `ArrayList<(String) -> void>`, and call each one"
        }
        "SplittableRandom" => "write `random(1, 6)`, or `new Random(5)` for the same numbers every time",
        "NumberFormat" | "MessageFormat" | "CompactNumberFormat" => "write `format(\"%,.2f\", x)`",
        "HexFormat" => "write `n.toString(16)` or `format(\"%02x\", b)`",
        "Spliterator" | "Spliterators" | "Gatherer" | "Gatherers" => {
            "write a loop, or `multithread(list, x -> ...)` for all processors"
        }
        "Unsafe" | "MemorySegment" | "Arena" | "ByteBuffer" | "IntBuffer" | "DoubleBuffer" => {
            "write `unsafe { ... }`, where pointers such as `int* p` lead to any memory"
        }
        "MethodHandle" | "MethodHandles" | "VarHandle" => "write a function type such as `(int) -> int`, or an `AtomicInteger`",
        "SecurityManager" | "AccessController" => "leave it out: Java itself has given it up",
        "Runtime" => "`multithread` uses all processors by itself; `processors()` counts them",
        _ => return None,
    })
}

/// Instead of a method that gives a stream.
fn of_streams(name: &str) -> Option<&'static str> {
    Some(match name {
        "stream" => "leave it out: `list.filter(x -> x > 0).map(x -> x * 2).sum()` is a single loop",
        "parallelStream" => "write `multithread(list, x -> ...)`, which gives a list of the results",
        "chars" | "codePoints" => "write `for (char c : text)`, or `text.toCharArray().map(...)`",
        "lines" => "write `text.split(\"\\n\")`",
        "ints" | "longs" | "doubles" => "write `range(10).map(i -> random(1, 6))`",
        "splitAsStream" => "write `text.split(\",\")`",
        "results" => "write a loop with `find()`",
        _ => return None,
    })
}

/// Instead of the functions of `Files`, `Executors`, `Thread` and `CompletableFuture`.
fn of_tasks(class: &str, name: &str) -> Option<&'static str> {
    Some(match (class, name) {
        ("Files", "readString") => "write `readFile(path)`",
        ("Files", "readAllLines" | "lines" | "newBufferedReader") => {
            "write `readLines(path)`; for large files, `input.readFile(path)` and then `input()`"
        }
        ("Files", "readAllBytes" | "newInputStream") => "write `readBytes(path)`",
        ("Files", "write" | "writeString" | "newBufferedWriter" | "newOutputStream" | "createFile") => {
            "write `writeFile(path, text)` or `appendFile(path, text)`"
        }
        ("Files", "exists" | "notExists" | "isRegularFile") => "write `fileExists(path)`",
        ("Files", "isDirectory") => "write `isFolder(path)`",
        ("Files", "delete" | "deleteIfExists") => "write `deleteFile(path)`",
        ("Files", "createDirectory" | "createDirectories") => "write `makeFolder(path)`",
        ("Files", "copy") => "write `copyFile(from, to)`",
        ("Files", "move") => "write `moveFile(from, to)`",
        ("Files", "size") => "write `fileSize(path)`",
        ("Files", "list" | "walk") => "write `listFiles(folder)`",
        ("Files", "createTempFile") => "write `tempFile(\".txt\")`",
        ("Files", "createTempDirectory") => "write `tempFolder()`",
        ("Files", _) => "write `readFile(path)`, `writeFile(path, text)` and so on",
        ("Executors", _) => of_types(if name.contains("chedule") { "TimerTask" } else { "Executor" })?,
        ("Thread", "sleep") => "write `sleep(500)`",
        ("Thread", "startVirtualThread" | "ofVirtual" | "ofPlatform") => "write `start(() -> ...)`",
        ("CompletableFuture", "supplyAsync" | "runAsync") => "write `start(() -> ...)`",
        ("Thread" | "CompletableFuture", _) => return None,
        _ => return None,
    })
}

/// The classes behind the simple types: `Integer.MAX_VALUE` is `int.max`.
fn of_numbers(simple: &str, name: &str) -> Option<String> {
    let is_real = simple == "double";
    Some(match name {
        "MAX_VALUE" => format!("write `{simple}.max`"),
        "MIN_VALUE" if is_real => {
            "write `double.min` for the most negative number; `Double.MIN_VALUE` is the one just above 0, `4.9e-324`".into()
        }
        "MIN_VALUE" => format!("write `{simple}.min`"),
        "POSITIVE_INFINITY" => "write `double.infinity`".into(),
        "NEGATIVE_INFINITY" => "write `-double.infinity`".into(),
        "NaN" => "write `double.nan`".into(),
        "BYTES" => format!("write `sizeof({simple})`"),
        "SIZE" => format!("write `8 * sizeof({simple})`"),
        "parseInt" => "write `text.toInt()`, or `int.parse(text, 2)` for another base than 10".into(),
        "parseLong" => "write `text.toLong()`, or `long.parse(text, 2)` for another base than 10".into(),
        "parseDouble" => "write `text.toDouble()`".into(),
        "valueOf" if simple == "char" || simple == "boolean" => "leave it out: a simple value is enough".into(),
        "valueOf" => {
            let to = format!("{}{}", simple[..1].to_uppercase(), &simple[1..]);
            format!("leave it out: a simple value is enough; a text has `text.to{to}()`")
        }
        "compare" => "write `compare(a, b)`".into(),
        "sum" => "write `a + b`".into(),
        "max" | "min" => format!("write `{name}(a, b)`"),
        "signum" => "write `signum(x)`".into(),
        _ => return None,
    })
}

const OLD: [&str; 14] = [
    "Arrays", "Collections", "Math", "StrictMath", "System", "Objects", "Comparator", "String", "Integer", "Long",
    "Double", "Character", "Boolean", "Byte",
];

impl Checker<'_> {
    /// What to write instead of a class of Java that Eer does not even have.
    /// Gives the exceptions of the library their names in Eer, if the program is not one in Java.
    pub(crate) fn shorten_exceptions(&mut self) {
        if self.files.get(STD + 1).is_none_or(|f| f.is_java) {
            return;
        }
        self.has_short_names = true;
        for i in 0..self.class_templates.len() {
            let t = &mut self.class_templates[i];
            if t.env.file == STD {
                if let Some(short) = short_exception(&t.name) {
                    t.name = short.to_string();
                }
            }
        }
        for i in 0..self.classes.len() {
            let id = self.classes[i].template;
            if self.is_library_exception(id) {
                self.classes[i].name = self.class_templates[id.0 as usize].name.clone();
                self.classes[i].package.clear();
            }
        }
    }

    pub(crate) fn is_library_exception(&self, id: ClassTemplateId) -> bool {
        let t = &self.class_templates[id.0 as usize];
        let name = t.ast.name.as_str();
        t.env.file == STD && (name.ends_with("Exception") || name.ends_with("Error"))
    }

    pub(crate) fn help_for_missing(&self, name: Sym) -> Option<&'static str> {
        of_types(name.as_str()).filter(|_| !self.files[self.env.file].is_java)
    }

    /// Reports a method such as `list.stream()`, if it is one of the library.
    pub(crate) fn check_stream(&mut self, found: &[TemplateId], name: Sym, at: Span) {
        if self.env.file == STD || self.files[self.env.file].is_java {
            return;
        }
        let (Some(help), Some(m)) = (of_streams(name.as_str()), found.first()) else { return };
        if self.template(*m).env.file == STD {
            self.report(Diagnostic::error(at, format!("`{name}()` only exists in Java's code")).help(help));
        }
    }

    /// Reports a class such as `Vector` or `Runnable`, for which Eer has something better.
    pub(crate) fn check_old_type(&mut self, path: &[Sym], span: Span) {
        let file = &self.files[self.env.file];
        if self.env.file == STD || file.is_java || self.sources.is_std(span) {
            return;
        }
        let Some(help) = path.last().and_then(|n| of_types(n.as_str())) else { return };
        let name = path[path.len() - 1];
        // Not a class of the program with the same name, and not what the compiler adds.
        let Some(TypeName::Class(id, _)) = self.find_type(path) else { return };
        if self.class_templates[id.0 as usize].env.file != STD || !self.sources.text_of(span).contains(name.as_str()) {
            return;
        }
        self.report(Diagnostic::error(span, format!("`{name}` only exists in Java's code")).help(help));
    }

    /// Reports `Collections.sort(list)`, `Integer.MAX_VALUE` and the like, unless Java's code says it.
    pub(crate) fn check_modern(&mut self, c: ClassId, name: Sym, span: Span) {
        let file = &self.files[self.env.file];
        if self.env.file == STD || file.is_java {
            return;
        }
        let id = self.class(c).template;
        let std = &self.files[STD].classes;
        let known = |n: &&str| std.get(&Sym::new(n)) == Some(&id);
        if let Some(class) = ["Files", "Executors", "Thread", "CompletableFuture"].into_iter().find(known) {
            if let Some(help) = of_tasks(class, name.as_str()).filter(|_| self.sources.text_of(span).contains(class)) {
                self.report(Diagnostic::error(span, format!("`{class}.{name}` only exists in Java's code")).help(help));
            }
            return;
        }
        let class = OLD.into_iter().find(known);
        // The methods that the compiler adds to a class use them, too, and `int.max` is fine.
        let Some(class) = class.filter(|n| self.sources.text_of(span).contains(n)) else { return };
        let text = name.as_str();
        let help = match (class, self.wrapped(c)) {
            ("Arrays" | "Collections", _) => of_collections(text).map(String::from),
            ("Math", _) if text == "random" => Some("write `random()`, or `random(1, 6)` for a whole number".into()),
            ("Math" | "StrictMath", _) => {
                // In a class with a method of the same name, only `Math.` leads to this one.
                if !self.find_callable(name, span).found.is_empty() {
                    return;
                }
                let is_constant = text.starts_with(|c: char| c.is_uppercase());
                Some(if is_constant { format!("write `{text}`") } else { format!("write `{text}(...)`") })
            }
            (_, Some(ty)) => {
                let simple = self.show(ty);
                let found = self.methods_named(c, name).first().copied();
                // `Character.isDigit(c)` is `c.isDigit()`.
                let of_value = found.is_some_and(|m| self.signature(m).params.first() == Some(&ty));
                of_others(class, text).map(String::from).or_else(|| of_numbers(&simple, text)).or_else(|| {
                    Some(match of_value {
                        true => format!("write `x.{text}()`, where `x` is the `{simple}`"),
                        false => format!("write `{simple}.{text}`"),
                    })
                })
            }
            _ => of_others(class, text).map(String::from),
        };
        let is_reference = self.sources.text_of(span).contains("::");
        let dot = if is_reference { "::" } else { "." };
        let mut d = Diagnostic::error(span, format!("`{class}{dot}{name}` only exists in Java's code"));
        if let Some(help) = help {
            d = d.help(if is_reference { format!("use a lambda: {help}") } else { help });
        }
        self.report(d);
    }
}
