// style: top-level
import java.util.*;
import java.util.function.*;

<T> void swap(T[] a, int i, int j) {
    T t = a[i];
    a[i] = a[j];
    a[j] = t;
}

<T> T firstOr(List<T> list, T fallback) {
    return list.isEmpty() ? fallback : list.get(0);
}

<T> List<T> reversed(List<T> list) {
    List<T> result = new ArrayList<>();
    for (int i = list.size() - 1; i >= 0; i--) result.add(list.get(i));
    return result;
}

<A, B> List<B> map(List<A> list, Function<A, B> f) {
    List<B> result = new ArrayList<>();
    for (A a : list) result.add(f.apply(a));
    return result;
}

<T> List<T> filter(List<T> list, Predicate<T> test) {
    List<T> result = new ArrayList<>();
    for (T t : list) if (test.test(t)) result.add(t);
    return result;
}

<A, R> R fold(List<A> list, R start, BiFunction<R, A, R> f) {
    R result = start;
    for (A a : list) result = f.apply(result, a);
    return result;
}

<K, V extends Comparable<V>> K keyOfLargest(Map<K, V> map, List<K> keys) {
    K best = null;
    for (K k : keys) if (best == null || map.get(k).compareTo(map.get(best)) > 0) best = k;
    return best;
}

<T> int count(T[] items, T wanted) {
    int n = 0;
    for (T item : items) if (item == null ? wanted == null : item.equals(wanted)) n++;
    return n;
}

<T> Map<T, List<Integer>> positions(List<T> list) {
    Map<T, List<Integer>> result = new LinkedHashMap<>();
    for (int i = 0; i < list.size(); i++) {
        T t = list.get(i);
        if (!result.containsKey(t)) result.put(t, new ArrayList<>());
        result.get(t).add(i);
    }
    return result;
}

<T> List<List<T>> chunks(List<T> list, int size) {
    List<List<T>> result = new ArrayList<>();
    for (int i = 0; i < list.size(); i += size) {
        List<T> chunk = new ArrayList<>();
        for (int j = i; j < Math.min(i + size, list.size()); j++) chunk.add(list.get(j));
        result.add(chunk);
    }
    return result;
}

<T> Supplier<T> cached(Supplier<T> source) {
    List<T> memory = new ArrayList<>();
    return () -> {
        if (memory.isEmpty()) memory.add(source.get());
        return memory.get(0);
    };
}

<T> void permutations(List<T> rest, List<T> chosen, List<List<T>> out) {
    if (rest.isEmpty()) {
        out.add(new ArrayList<>(chosen));
        return;
    }
    for (int i = 0; i < rest.size(); i++) {
        T t = rest.remove(i);
        chosen.add(t);
        permutations(rest, chosen, out);
        chosen.remove(chosen.size() - 1);
        rest.add(i, t);
    }
}

<T> T same(T x) {
    return x;
}

static class Util {
    static <T> List<T> listOf(T a, T b) {
        List<T> list = new ArrayList<>();
        list.add(a);
        list.add(b);
        return list;
    }

    static <T> List<T> empty() { return new ArrayList<>(); }
}

int made = 0;

void main() {
    String[] words = {"a", "b", "c"};
    swap(words, 0, 2);
    Integer[] numbers = {1, 2, 3, 2};
    swap(numbers, 0, 1);
    System.out.println(Arrays.toString(words) + " " + Arrays.toString(numbers) + " " + count(numbers, 2) + " "
        + count(words, "x"));
    System.out.println(firstOr(List.of(7, 8), 0) + " " + firstOr(new ArrayList<String>(), "none"));
    System.out.println(reversed(List.of(1, 2, 3)) + " " + reversed(List.of('x', 'y')));

    List<String> names = List.of("Ann", "Bob", "Christina");
    List<Integer> lengths = map(names, s -> s.length());
    System.out.println(lengths + " " + map(lengths, n -> n * 0.5) + " " + map(names, s -> s.charAt(0)));
    System.out.println(filter(names, s -> s.length() == 3) + " " + filter(lengths, n -> n > 5));
    System.out.println(fold(lengths, 0, (a, b) -> a + b) + " " + fold(names, "", (s, n) -> s + n.charAt(0)) + " "
        + fold(lengths, 1.0, (a, b) -> a / b));

    Map<String, Integer> ages = new HashMap<>();
    ages.put("Ann", 30);
    ages.put("Bob", 55);
    ages.put("Christina", 41);
    System.out.println(keyOfLargest(ages, names));
    System.out.println(positions(List.of("a", "b", "a", "c", "b", "a")) + " " + positions(List.of(1, 1)));
    System.out.println(chunks(List.of(1, 2, 3, 4, 5, 6, 7), 3) + " " + chunks(names, 2));

    Supplier<String> once = cached(() -> "made " + ++made);
    System.out.println(once.get() + " " + once.get() + " " + made);
    List<List<Integer>> all = new ArrayList<>();
    permutations(new ArrayList<>(List.of(1, 2, 3)), new ArrayList<>(), all);
    System.out.println(all.size() + " " + all);

    // The type can be written out as well.
    List<Number> mixed = Util.<Number>listOf(1, 2.5);
    mixed.add(3L);
    System.out.println(mixed + " " + Util.<String>empty().size() + " " + this.<Integer>same(5));
    List<String> empty = Util.empty();
    empty.add("filled");
    System.out.println(empty + " " + same("x") + same('y') + same(1) + same(2.0) + same(null));
    int primitive = same(41) + 1;
    long wide = same(1L << 40);
    System.out.println(primitive + " " + wide);
}
