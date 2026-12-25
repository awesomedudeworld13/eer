// style: top-level
import java.util.*;

int calls = 0;

long binomial(int n, int k, Map<String, Long> memory) {
    if (k == 0 || k == n) return 1;
    String key = n + "," + k;
    Long known = memory.get(key);
    if (known != null) return known;
    calls++;
    long result = binomial(n - 1, k - 1, memory) + binomial(n - 1, k, memory);
    memory.put(key, result);
    return result;
}

void main() {
    Map<String, Integer> map = new TreeMap<>();
    // merge: puts the value, or combines it with the old one; null removes.
    System.out.println(map.merge("a", 1, Integer::sum) + " " + map.merge("a", 5, Integer::sum) + " "
        + map.merge("a", 0, (o, n) -> null) + " " + map);
    map.put("b", 10);
    System.out.println(map.merge("b", 3, (old, now) -> old - now) + " " + map.merge("c", 3, (old, now) -> old - now) + " " + map);

    // computeIfAbsent: only works when nothing is there.
    int[] made = {0};
    System.out.println(map.computeIfAbsent("d", k -> ++made[0] * 100) + " " + map.computeIfAbsent("d", k -> ++made[0] * 100) + " "
        + made[0] + " " + map.computeIfAbsent("e", k -> null) + " " + map.containsKey("e"));

    // computeIfPresent: only works when something is there; null removes.
    System.out.println(map.computeIfPresent("b", (k, v) -> v + k.length()) + " " + map.computeIfPresent("x", (k, v) -> 1) + " "
        + map.computeIfPresent("c", (k, v) -> null) + " " + map);

    // compute: sees null when nothing is there.
    System.out.println(map.compute("b", (k, v) -> v == null ? 1 : v * 2) + " "
        + map.compute("n", (k, v) -> v == null ? 1 : v * 2) + " "
        + map.compute("d", (k, v) -> null) + " " + map.compute("m", (k, v) -> null) + " " + map);

    String text = "the cat and the dog and the bird";
    Map<String, Integer> counts = new HashMap<>();
    for (String w : text.split(" ")) counts.merge(w, 1, Integer::sum);
    Map<Integer, List<String>> byCount = new TreeMap<>(Comparator.reverseOrder());
    for (String w : new TreeSet<>(counts.keySet())) byCount.computeIfAbsent(counts.get(w), k -> new ArrayList<>()).add(w);
    System.out.println(byCount);

    Map<Character, StringBuilder> joined = new TreeMap<>();
    for (String w : text.split(" ")) {
        joined.computeIfAbsent(w.charAt(0), k -> new StringBuilder()).append(w.charAt(w.length() - 1));
    }
    System.out.println(joined);
    Map<String, String> first = new TreeMap<>();
    for (String w : text.split(" ")) first.merge(w.substring(0, 1), w, (a, b) -> a.equals(b) ? a : a + "/" + b);
    System.out.println(first);

    // replaceAll and forEach
    Map<String, Integer> stock = new HashMap<>(Map.of("nuts", 4, "bolts", 7, "nails", 0));
    stock.replaceAll((k, v) -> k.startsWith("n") ? v + 100 : -v);
    int[] sum = {0};
    stock.forEach((k, v) -> sum[0] += k.length() * v);
    System.out.println(new TreeMap<>(stock) + " " + sum[0]);

    // Views: removing from them removes from the map.
    stock.entrySet().removeIf(e -> e.getValue() < 0);
    System.out.println(new TreeMap<>(stock));
    stock.put("screws", 104);
    stock.values().removeIf(v -> v == 104);
    System.out.println(stock);
    stock.putAll(Map.of("a", 1, "b", 2, "c", 3));
    stock.keySet().retainAll(Set.of("a", "c", "z"));
    stock.keySet().remove("c");
    System.out.println(stock + " " + stock.values().remove(1) + " " + stock.isEmpty());

    System.out.println(binomial(30, 15, new HashMap<>()) + " with " + calls + " calls");

    // Turning a map around
    Map<String, List<String>> speakers = new LinkedHashMap<>();
    speakers.put("ann", List.of("english", "french"));
    speakers.put("bob", List.of("french"));
    speakers.put("cid", List.of("dutch", "english", "french"));
    Map<String, List<String>> languages = new TreeMap<>();
    speakers.forEach((person, list) -> list.forEach(l -> languages.computeIfAbsent(l, k -> new ArrayList<>()).add(person)));
    System.out.println(languages);

    Map<Integer, Integer> parity = new HashMap<>();
    for (int i = 0; i < 10; i++) {
        int n = i;
        parity.compute(i % 3, (k, v) -> v == null ? n : v * 10 + n);
    }
    System.out.println(parity.get(0) + " " + parity.get(1) + " " + parity.get(2));
}
