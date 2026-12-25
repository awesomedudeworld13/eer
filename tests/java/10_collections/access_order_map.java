// style: class
// uses: anonymous class, LinkedHashMap ordered by access with removeEldestEntry
import java.util.*;

public class AccessOrderMap {
    static class Recent<K, V> extends LinkedHashMap<K, V> {
        private final int limit;

        Recent(int limit) {
            super(16, 0.75f, true);
            this.limit = limit;
        }

        @Override
        protected boolean removeEldestEntry(Map.Entry<K, V> eldest) { return size() > limit; }
    }

    public static void main(String[] args) {
        // With true as the third argument, a read moves the key to the end.
        Map<String, Integer> map = new LinkedHashMap<>(16, 0.75f, true);
        for (String s : "a b c d".split(" ")) map.put(s, map.size());
        System.out.println(map);
        map.get("b");
        map.getOrDefault("a", 0);
        map.get("nothing");
        map.containsKey("c");
        System.out.println(map);
        map.put("d", 9);
        map.putIfAbsent("c", 9);
        System.out.println(map);

        Recent<String, String> cache = new Recent<>(3);
        for (String s : "x y z x w x v".split(" ")) {
            if (cache.get(s) == null) cache.put(s, s + s);
            System.out.print(cache.keySet() + " ");
        }
        System.out.println(cache.size() + " " + cache);

        Map<Integer, Integer> lastFive = new LinkedHashMap<>() {
            @Override
            protected boolean removeEldestEntry(Map.Entry<Integer, Integer> eldest) { return eldest.getKey() < size() * 2; }
        };
        for (int i = 0; i < 20; i++) lastFive.put(i, i * i);
        System.out.println(lastFive.size() + " " + lastFive.keySet().iterator().next());
    }
}
