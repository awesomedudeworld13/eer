// style: class
import java.util.*;

public class HashMapBasics {
    static <K, V> String sorted(Map<K, V> map) { return new TreeMap<>(map).toString(); }

    public static void main(String[] args) {
        Map<String, Integer> ages = new HashMap<>();
        System.out.println(ages + " " + ages.size() + " " + ages.isEmpty() + " " + ages.get("x"));
        System.out.println(ages.put("ann", 30) + " " + ages.put("bob", 25) + " " + ages.put("ann", 31) + " " + ages.size());
        System.out.println(ages.get("ann") + " " + ages.get("zoe") + " " + ages.getOrDefault("zoe", -1) + " "
            + ages.getOrDefault("bob", -1));
        System.out.println(ages.containsKey("ann") + " " + ages.containsKey("Ann") + " " + ages.containsValue(25) + " "
            + ages.containsValue(26));
        System.out.println(ages.putIfAbsent("cid", 7) + " " + ages.putIfAbsent("cid", 8) + " " + ages.get("cid"));
        System.out.println(ages.remove("cid") + " " + ages.remove("cid") + " " + ages.remove("bob", 99) + " "
            + ages.remove("bob", 25) + " " + ages);
        System.out.println(ages.replace("ann", 40) + " " + ages.replace("eve", 40) + " " + ages.replace("ann", 1, 2) + " "
            + ages.replace("ann", 40, 41) + " " + ages);

        // null may be a key and a value.
        ages.put(null, 5);
        ages.put("nobody", null);
        System.out.println(ages.get(null) + " " + ages.get("nobody") + " " + ages.containsKey("nobody") + " "
            + ages.getOrDefault("nobody", 9)
            + " " + ages.putIfAbsent("nobody", 1) + " " + ages.get("nobody") + " " + ages.size());
        ages.clear();
        System.out.println(ages + " " + ages.containsKey(null));

        Map<String, Integer> prices = new HashMap<>(Map.of("tea", 2, "cake", 4, "soup", 6));
        prices.putAll(Map.of("tea", 3, "bread", 1));
        int sum = 0;
        for (int p : prices.values()) sum += p;
        int letters = 0;
        for (String k : prices.keySet()) letters += k.length();
        int product = 1;
        for (Map.Entry<String, Integer> e : prices.entrySet()) {
            product *= e.getValue();
            e.setValue(e.getValue() * 10);
        }
        System.out.println(sorted(prices) + " " + sum + " " + letters + " " + product);
        List<String> keys = new ArrayList<>(prices.keySet());
        Collections.sort(keys);
        System.out.println(keys + " " + prices.keySet().contains("tea") + " " + prices.values().contains(60));

        Map<String, Integer> copy = new HashMap<>(prices);
        System.out.println(copy.equals(prices) + " " + (copy.hashCode() == prices.hashCode()) + " "
            + new TreeMap<>(prices).equals(copy));
        copy.put("tea", 0);
        System.out.println(copy.equals(prices) + " " + prices.get("tea"));

        // Keys of other types
        Map<Integer, String> numbers = new HashMap<>();
        for (int i = -3; i <= 3; i++) numbers.put(i * 1_000_000_007, "n" + i);
        System.out.println(numbers.get(-1_000_000_007) + numbers.get(3 * 1_000_000_007) + numbers.get(1) + " " + numbers.size());
        Map<Character, Integer> counts = new HashMap<>();
        for (char c : "mississippi".toCharArray()) counts.put(c, counts.getOrDefault(c, 0) + 1);
        System.out.println(sorted(counts) + " " + counts.get('s') + " " + counts.get('z'));
        Map<Long, Boolean> longs = new HashMap<>();
        longs.put(1L << 32, true);
        longs.put(0L, false);
        System.out.println(longs.get(1L << 32) + " " + longs.get(0L) + " " + longs.get(1L));
        Map<Double, String> doubles = new HashMap<>();
        doubles.put(0.0, "zero");
        doubles.put(-0.0, "minus zero");
        doubles.put(Double.NaN, "nan");
        System.out.println(doubles.get(0.0) + ", " + doubles.get(-0.0) + ", " + doubles.get(0.0 / 0) + ", " + doubles.size());
        Map<Boolean, String> flags = new HashMap<>(Map.of(true, "yes", false, "no"));
        Map<List<Integer>, String> lists = new HashMap<>();
        lists.put(List.of(1, 2), "one two");
        System.out.println(flags.get(3 > 2) + " " + lists.get(Arrays.asList(1, 2)) + " " + lists.get(List.of(2, 1)));

        // These two texts have the same hash code.
        Map<String, Integer> clash = new HashMap<>();
        clash.put("Aa", 1);
        clash.put("BB", 2);
        clash.put("AaAa", 3);
        clash.put("BBBB", 4);
        clash.put("AaBB", 5);
        clash.remove("Aa");
        System.out.println(("Aa".hashCode() == "BB".hashCode()) + " " + clash.get("BB") + clash.get("AaAa") + clash.get("BBBB")
            + clash.get("AaBB") + clash.get("BBAa") + " " + clash.size());

        // Growing and shrinking
        Map<Integer, Integer> squares = new HashMap<>();
        for (int i = 0; i < 20000; i++) squares.put(i * 31, i * i);
        for (int i = 0; i < 20000; i += 3) squares.remove(i * 31);
        long check = 0;
        int missing = 0;
        for (int i = 0; i < 20000; i++) {
            Integer q = squares.get(i * 31);
            if (q == null) missing++;
            else check += q;
        }
        System.out.println(squares.size() + " " + missing + " " + check + " " + squares.containsKey(1));
        Map<String, Integer> texts = new HashMap<>();
        for (int i = 0; i < 5000; i++) texts.merge("key" + i % 1234, 1, Integer::sum);
        System.out.println(texts.size() + " " + texts.get("key0") + " " + texts.get("key1233") + " " + texts.get("key1234"));
    }
}
