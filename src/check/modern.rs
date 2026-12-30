//! What stands in place of Java's helper classes. `Arrays`, `Math`, `System` and the like do the
//! work inside the library and in `.java` files, but programs in Eer use short names.

use super::*;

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
        "asList" => "write `List.of(1, 2)` for a list that never changes, or `array.toList()` for one that can grow",
        "stream" => "arrays have `map`, `filter`, `sum`, `max` and the like: `array.filter(x -> x > 0).sum()`",
        "parallelPrefix" => "a loop does this: `for (int i = 1; i < a.length; i++) a[i] += a[i - 1];`",
        "addAll" => "write `items.addAll(List.of(1, 2))`",
        "nCopies" => "write `copies(value, count)`",
        "reverseOrder" => "write `descending()`, or `descending(order)` to turn an order around",
        "emptyList" | "singletonList" => "write `List.of()` or `List.of(item)`",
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
            "write `sort(people, p -> p.age)`, or `by(p -> p.age).then(p -> p.name)` for several keys"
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
    /// Reports `Collections.sort(list)`, `Integer.MAX_VALUE` and the like, unless Java's code says it.
    pub(crate) fn check_modern(&mut self, c: ClassId, name: Sym, span: Span) {
        let file = &self.files[self.env.file];
        if self.env.file == STD || file.is_java {
            return;
        }
        let id = self.class(c).template;
        let std = &self.files[STD].classes;
        let class = OLD.into_iter().find(|n| std.get(&Sym::new(n)) == Some(&id));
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
