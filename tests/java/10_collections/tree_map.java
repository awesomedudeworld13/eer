// style: class
import java.util.*;

public class TreeMaps {
    static char grade(int points) {
        TreeMap<Integer, Character> limits = new TreeMap<>(Map.of(0, 'F', 60, 'D', 70, 'C', 80, 'B', 90, 'A'));
        return limits.floorEntry(points).getValue();
    }

    public static void main(String[] args) {
        TreeMap<Integer, String> map = new TreeMap<>();
        System.out.println(map + " " + map.firstEntry() + " " + map.floorKey(3) + " " + map.pollFirstEntry());
        for (int k : new int[] {50, 20, 80, 10, 40, 60, 90}) map.put(k, "v" + k / 10);
        System.out.println(map + " " + map.size());
        System.out.println(map.firstKey() + " " + map.lastKey() + " " + map.firstEntry() + " " + map.lastEntry().getValue());
        System.out.println("floor " + map.floorKey(50) + " " + map.floorKey(49) + " " + map.floorKey(5) + " "
            + map.floorKey(1000));
        System.out.println("lower " + map.lowerKey(50) + " " + map.lowerKey(10) + " " + map.lowerEntry(11));
        System.out.println("ceiling " + map.ceilingKey(50) + " " + map.ceilingKey(51) + " " + map.ceilingKey(91));
        System.out.println("higher " + map.higherKey(50) + " " + map.higherKey(90) + " " + map.higherEntry(-7));

        System.out.println("head " + map.headMap(50) + " " + map.headMap(50, true).size() + " " + map.headMap(10));
        System.out.println("tail " + map.tailMap(60) + " " + map.tailMap(60, false).firstKey());
        System.out.println("sub " + map.subMap(20, 60) + " " + map.subMap(20, false, 60, true) + " " + map.subMap(41, 42));
        System.out.println("down " + map.descendingMap() + " " + map.descendingKeySet() + " " + map.navigableKeySet().first());

        // The parts are views.
        map.headMap(30).clear();
        System.out.println(map);
        SortedMap<Integer, String> tail = map.tailMap(60);
        map.put(70, "new");
        tail.put(65, "through the view");
        System.out.println(tail.size() + " " + map.get(65));
        try {
            tail.put(1, "outside");
        } catch (IllegalArgumentException e) {
            System.out.println("outside of the view");
        }

        System.out.println(map.pollFirstEntry() + " " + map.pollLastEntry().getKey() + " " + map.remove(60) + " "
            + map.remove(61) + " " + map);
        for (Map.Entry<Integer, String> e : map.entrySet()) e.setValue(e.getValue().length() + "");
        System.out.println(map + " " + map.containsKey(70) + " " + map.containsValue("16") + " " + map.values());

        TreeMap<String, Integer> words = new TreeMap<>();
        for (String w : "the Quick brown fox jumps over the Lazy dog".split(" ")) words.merge(w, w.length(), Integer::sum);
        System.out.println(words);
        System.out.println(words.headMap("a") + " " + words.tailMap("p") + " " + words.ceilingKey("e") + " "
            + words.floorKey("e"));
        TreeMap<String, Integer> ignoring = new TreeMap<>(String.CASE_INSENSITIVE_ORDER);
        ignoring.putAll(words);
        ignoring.put("THE", 0);
        System.out.println(ignoring + " " + ignoring.get("LAZY") + " " + ignoring.firstKey());
        TreeMap<Integer, String> backwards = new TreeMap<>(Comparator.reverseOrder());
        backwards.putAll(Map.of(1, "a", 3, "c", 2, "b"));
        System.out.println(backwards + " " + backwards.firstKey() + " " + backwards.floorKey(5) + " " + backwards.ceilingKey(5)
            + " " + backwards.headMap(2) + " " + backwards.higherKey(3));

        System.out.println(grade(0) + "" + grade(59) + grade(60) + grade(89) + grade(100));
        TreeMap<Character, List<String>> index = new TreeMap<>();
        for (String w : words.keySet()) index.computeIfAbsent(Character.toLowerCase(w.charAt(0)), k -> new ArrayList<>()).add(w);
        System.out.println(index);
        TreeMap<Double, Integer> decimals = new TreeMap<>();
        for (double d : new double[] {0.5, -0.0, 0.0, -1.5, 1e9}) decimals.put(d, decimals.size());
        System.out.println(decimals);

        // Meetings that do not overlap
        TreeMap<Integer, Integer> calendar = new TreeMap<>();
        int[][] wishes = {{10, 20}, {15, 25}, {20, 30}, {5, 10}, {5, 6}, {30, 31}};
        for (int[] w : wishes) {
            Map.Entry<Integer, Integer> before = calendar.lowerEntry(w[1]);
            boolean free = before == null || before.getValue() <= w[0];
            if (free) calendar.put(w[0], w[1]);
            System.out.print(free + " ");
        }
        System.out.println(calendar);

        TreeMap<Integer, Integer> many = new TreeMap<>();
        for (int i = 0; i < 5000; i++) many.put(i * 7919 % 10007, i);
        for (int i = 0; i < 10007; i += 2) many.remove(i);
        int previous = -1;
        long check = 0;
        for (int k : many.keySet()) {
            if (k <= previous) System.out.println("wrong order");
            check = (check * 31 + k + many.get(k)) % 1_000_003;
            previous = k;
        }
        System.out.println(many.size() + " " + check + " " + many.floorKey(5000) + " " + many.headMap(5000).size());
    }
}
