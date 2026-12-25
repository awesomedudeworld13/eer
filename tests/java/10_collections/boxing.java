// style: class
import java.util.*;

// Numbers as objects: boxing, unboxing, and the two kinds of remove.
public class Boxing {
    static int plusOne(int x) { return x + 1; }

    static String describe(Integer x) { return x == null ? "nothing" : "box " + x; }

    static double half(double x) { return x / 2; }

    static Integer find(Map<String, Integer> map, String key) { return map.get(key); }

    public static void main(String[] args) {
        // remove(int) takes a position, remove(Object) a value.
        List<Integer> list = new ArrayList<>(List.of(5, 1, 7, 2, 1, 9));
        System.out.println(list.remove(1) + " " + list);
        System.out.println(list.remove(Integer.valueOf(1)) + " " + list);
        System.out.println(list.remove((Integer) 9) + " " + list + " " + list.remove((Object) 9));
        int position = 0;
        Integer value = 2;
        System.out.println(list.remove(position) + " " + list.remove(value) + " " + list);
        List<Character> letters = new ArrayList<>(List.of('a', 'b', 'c'));
        try {
            letters.remove('b');
            System.out.println("never");
        } catch (IndexOutOfBoundsException e) {
            System.out.println("a char is used as a position too: " + e.getMessage());
        }
        System.out.println(letters.remove(Character.valueOf('b')) + " " + letters);
        Set<Integer> set = new TreeSet<>(List.of(3, 1, 2));
        System.out.println(set.remove(1) + " " + set.remove(1) + " " + set);
        Map<Integer, String> map = new HashMap<>(Map.of(1, "one", 2, "two"));
        System.out.println(map.remove(1) + " " + map.remove(1) + " " + map);

        // Arithmetic on elements
        List<Integer> counts = new ArrayList<>(List.of(1, 2, 3));
        counts.set(0, counts.get(0) + 10);
        counts.set(1, counts.get(1) * counts.get(2));
        int sum = 0;
        for (Integer c : counts) sum += c;
        long wide = counts.get(0);
        double decimal = counts.get(1);
        System.out.println(counts + " " + sum + " " + wide * 1_000_000_000L + " " + decimal / 4 + " " + half(counts.get(2)));
        Integer n = 5;
        n++;
        n += 2;
        ++n;
        Integer before = n--;
        System.out.println(n + " " + before + " " + -n + " " + n / 3 + " " + n % 3 + " " + (n > 7) + " " + (char) (n + 'a'));
        Integer first = 1000;
        Integer second = 1000;
        System.out.println(first.equals(second) + " " + (first <= second && first >= second) + " " + first.compareTo(999) + " "
            + first.hashCode() + " " + (first == 1000) + " " + first.equals(null));
        Double d = 2.0;
        Character c = 'x';
        Boolean flag = !d.isNaN();
        Long l = 5L;
        System.out.println(d * d + " " + (c + 1) + " " + (flag ? c : 'n') + " " + (l + n) + " " + d.intValue() + " "
            + l.doubleValue() + " " + first.byteValue());
        System.out.println(plusOne(n) + " " + describe(n) + " " + describe(null) + " " + describe(3 * 4));

        // Taking the number out of null fails.
        Map<String, Integer> ages = new HashMap<>();
        ages.put("ann", 30);
        ages.put("bob", null);
        System.out.println(find(ages, "ann") + 1 + " " + find(ages, "zoe") + " " + ages.containsKey("bob") + " "
            + ages.get("bob"));
        try {
            int age = ages.get("zoe");
            System.out.println("never " + age);
        } catch (NullPointerException e) {
            System.out.println("no number for zoe");
        }
        try {
            Integer nothing = null;
            boolean equal = nothing == 5;
            System.out.println("never " + equal);
        } catch (NullPointerException e) {
            System.out.println("comparing with an int unboxes");
        }
        // The type of this ?: is int, so null is unboxed although an Integer is wanted.
        boolean known = ages.isEmpty();
        Integer missing = null;
        try {
            Integer result = known ? 1 : missing;
            System.out.println("never " + result);
        } catch (NullPointerException e) {
            System.out.println("a ?: with an int and an Integer unboxes");
        }
        Integer kept = known ? Integer.valueOf(1) : missing;
        System.out.println("two Integers stay boxed: " + kept);

        Integer[] boxes = {3, null, 1};
        boxes[1] = boxes[0] + boxes[2];
        boxes[0]++;
        boxes[2] *= 5;
        System.out.println(Arrays.toString(boxes));
        ages.put("ann", ages.get("ann") + 1);
        ages.merge("ann", 5, Integer::sum);
        System.out.println(ages.get("ann"));
        List<Long> longs = new ArrayList<>();
        for (int i = 0; i < 3; i++) longs.add(1L << 20 * i);
        longs.add((long) sum);
        System.out.println(longs + " " + longs.contains(1L << 40) + " " + longs.indexOf(20L));
        Object[] mixed = {1, 2.5, 'c', 4L, true, "s", 1.5f, (byte) 3, (short) 4};
        int ints = 0;
        for (Object o : mixed) if (o instanceof Number x) ints += x.intValue();
        System.out.println(ints + " " + (mixed[0] instanceof Integer) + " " + (mixed[0] instanceof Object) + " "
            + mixed[0].equals(1) + " " + mixed[3].equals(4L));
    }
}
