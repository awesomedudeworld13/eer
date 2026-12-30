//! What stands in place of Java's helper classes. `Arrays` and `Collections` do the work inside
//! the library and in `.java` files, but programs in Eer use functions with short names.

use super::*;

/// What to write instead of a function of `Arrays` or `Collections`.
fn instead(name: &str) -> Option<&'static str> {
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

impl Checker<'_> {
    /// Reports `Collections.sort(list)` and the like, unless Java's code says it.
    pub(crate) fn check_modern(&mut self, c: ClassId, name: Sym, span: Span) {
        let file = &self.files[self.env.file];
        if self.env.file == STD || file.is_java {
            return;
        }
        let id = self.class(c).template;
        let std = &self.files[STD].classes;
        let class = ["Arrays", "Collections"].into_iter().find(|n| std.get(&Sym::new(n)) == Some(&id));
        // The methods that the compiler adds to a class use them, too.
        let Some(class) = class.filter(|n| self.sources.text_of(span).contains(n)) else { return };
        let mut d = Diagnostic::error(span, format!("`{class}.{name}` only exists in Java's code"));
        if let Some(help) = instead(name.as_str()) {
            d = d.help(help);
        }
        self.report(d);
    }
}
