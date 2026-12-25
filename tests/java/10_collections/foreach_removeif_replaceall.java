// style: top-level
import java.util.*;

void main() {
    List<Integer> list = new ArrayList<>(List.of(5, 12, 7, 20, 3, 14));
    list.forEach(x -> System.out.print(x + " "));
    int[] sum = {0};
    list.forEach(x -> sum[0] += x);
    System.out.println("sum " + sum[0]);

    System.out.println(list.removeIf(x -> x > 13) + " " + list + " " + list.removeIf(x -> x > 100) + " " + list);
    list.replaceAll(x -> x * x);
    System.out.println(list);
    list.replaceAll(x -> x % 2 == 0 ? x / 2 : x);
    System.out.println(list + " " + list.removeIf(x -> true) + " " + list);

    List<String> words = new ArrayList<>(List.of("tree", " leaf ", "", "root", "  "));
    words.replaceAll(String::trim);
    words.removeIf(String::isEmpty);
    words.replaceAll(w -> Character.toUpperCase(w.charAt(0)) + w.substring(1));
    System.out.println(words);
    StringBuilder sb = new StringBuilder();
    words.forEach(sb::append);
    System.out.println(sb);

    // removeIf asks once per element, in order.
    List<Integer> asked = new ArrayList<>();
    List<Integer> numbers = new ArrayList<>(List.of(1, 2, 3, 4, 5, 6));
    numbers.removeIf(x -> {
        asked.add(x);
        return x % 2 == 0;
    });
    System.out.println(numbers + " asked " + asked);
    boolean[] keep = {true};
    numbers.addAll(List.of(7, 8, 9));
    numbers.removeIf(x -> {
        keep[0] = !keep[0];
        return keep[0];
    });
    System.out.println("every second " + numbers);

    Map<String, Integer> map = new TreeMap<>(Map.of("a", 1, "b", 20, "c", 300));
    map.forEach((k, v) -> System.out.print(k + v + " "));
    map.replaceAll((k, v) -> v * k.charAt(0));
    System.out.println(map);
    map.entrySet().removeIf(e -> e.getValue() > 10000 || e.getKey().equals("a"));
    map.keySet().forEach(System.out::print);
    map.values().forEach(v -> System.out.println(" " + v / 98));

    Set<Integer> set = new LinkedHashSet<>(List.of(9, 4, 16, 25));
    set.removeIf(x -> x == 4);
    set.forEach(x -> System.out.print(Math.sqrt(x) + " "));
    ArrayDeque<String> deque = new ArrayDeque<>(List.of("x", "yy", "z"));
    deque.removeIf(s -> s.length() == 2);
    deque.forEach(System.out::print);
    System.out.println();
    Iterable<Integer> iterable = List.of(1, 2, 3);
    iterable.forEach(i -> iterable.forEach(j -> { if (i <= j) System.out.print(i * j + " "); }));
    System.out.println();
    Optional.of("present").ifPresent(System.out::println);

    // Doubling columns of a table
    List<List<Integer>> table = new ArrayList<>();
    for (int r = 0; r < 3; r++) table.add(new ArrayList<>(List.of(r, r + 1, r + 2)));
    table.forEach(row -> row.replaceAll(x -> x * 2));
    table.removeIf(row -> row.contains(8));
    System.out.println(table);
    Map<Character, List<String>> groups = new TreeMap<>();
    List.of("ant", "bee", "asp", "cat", "bat").forEach(w -> groups.computeIfAbsent(w.charAt(0), k -> new ArrayList<>()).add(w));
    groups.values().removeIf(g -> g.size() < 2);
    groups.forEach((k, g) -> g.replaceAll(w -> w.replace(k, '*')));
    System.out.println(groups);
}
