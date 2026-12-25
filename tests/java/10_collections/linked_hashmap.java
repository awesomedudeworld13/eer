// style: class
import java.util.*;

// A map that remembers the order in which the keys came
public class LinkedHashMaps {
    static char firstUnique(String s) {
        Map<Character, Integer> counts = new LinkedHashMap<>();
        for (char c : s.toCharArray()) counts.merge(c, 1, Integer::sum);
        for (Map.Entry<Character, Integer> e : counts.entrySet()) if (e.getValue() == 1) return e.getKey();
        return '-';
    }

    public static void main(String[] args) {
        Map<String, Integer> map = new LinkedHashMap<>();
        map.put("zebra", 1);
        map.put("apple", 2);
        map.put("mango", 3);
        map.put("berry", 4);
        System.out.println(map);
        // A new value does not move the key, removing and putting it does.
        map.put("zebra", 100);
        System.out.println(map);
        map.remove("apple");
        map.put("apple", 5);
        map.putIfAbsent("mango", 9);
        map.merge("berry", 1, Integer::sum);
        System.out.println(map + " " + map.size());
        System.out.println(map.keySet() + " " + map.values() + " " + map.entrySet());

        for (Map.Entry<String, Integer> e : map.entrySet()) {
            System.out.print(e.getKey().charAt(0) + "" + e.getValue() + " ");
            e.setValue(e.getValue() + 1);
        }
        System.out.println(map.values());
        for (String k : map.keySet()) System.out.print(k.toUpperCase() + " ");
        int sum = 0;
        for (int v : map.values()) sum += v;
        System.out.println(sum);

        map.keySet().removeIf(k -> k.contains("e"));
        System.out.println(map + " " + map.containsKey("mango") + " " + map.get("zebra") + " " + map.getOrDefault("kiwi", 0));
        map.put(null, null);
        map.put("", 0);
        System.out.println(map);
        map.clear();
        System.out.println(map + " " + map.isEmpty());

        for (String s : new String[] {"swiss", "abab", "level", "", "teeter"}) System.out.print(firstUnique(s) + " ");
        System.out.println();

        // The order does not matter for equality.
        Map<String, Integer> one = new LinkedHashMap<>();
        Map<String, Integer> two = new LinkedHashMap<>();
        one.put("a", 1);
        one.put("b", 2);
        two.put("b", 2);
        two.put("a", 1);
        System.out.println(one.equals(two) + " " + one.toString().equals(two.toString()) + " "
            + one.equals(Map.of("a", 1, "b", 2)));
        two.putAll(one);
        two.putAll(new TreeMap<>(Map.of("d", 4, "c", 3)));
        System.out.println(two + " " + new LinkedHashMap<>(new TreeMap<>(two)) + " " + new TreeMap<>(two));

        // Sorting by value
        Map<String, Integer> scores = new HashMap<>(Map.of("ann", 70, "bob", 95, "cid", 82, "dan", 70));
        List<Map.Entry<String, Integer>> entries = new ArrayList<>(scores.entrySet());
        entries.sort((a, b) -> {
            int byValue = b.getValue() - a.getValue();
            return byValue != 0 ? byValue : a.getKey().compareTo(b.getKey());
        });
        Map<String, Integer> ranking = new LinkedHashMap<>();
        for (Map.Entry<String, Integer> e : entries) ranking.put(e.getKey(), e.getValue());
        System.out.println(ranking + " " + ranking.entrySet().iterator().next().getKey());

        Map<Integer, String> many = new LinkedHashMap<>();
        for (int i = 0; i < 1000; i++) many.put(i * 7919 % 1000, "v" + i);
        for (int i = 0; i < 1000; i++) if (i % 100 != 3) many.remove(i);
        System.out.println(many);
        Iterator<Map.Entry<Integer, String>> it = many.entrySet().iterator();
        it.next();
        it.remove();
        System.out.println(it.next() + " " + many.size());
    }
}
