// style: class
import java.util.*;

// When collections are equal, and their hash codes, which the documentation fixes exactly.
public class EqualityAndHashCodes {
    record Point(int x, int y) { }

    static class Name {
        final String text;

        Name(String text) { this.text = text; }

        @Override
        public boolean equals(Object o) { return o instanceof Name n && n.text.equalsIgnoreCase(text); }

        @Override
        public int hashCode() { return text.toLowerCase().hashCode(); }
    }

    public static void main(String[] args) {
        List<Integer> array = new ArrayList<>(List.of(1, 2, 3));
        List<Integer> linked = new LinkedList<>(List.of(1, 2, 3));
        System.out.println(array.equals(linked) + " " + linked.equals(Arrays.asList(1, 2, 3)) + " "
            + array.equals(List.of(3, 2, 1)) + " "
            + array.equals(List.of(1, 2)) + " " + array.equals(null) + " " + array.equals("[1, 2, 3]"));
        Set<Integer> hash = new HashSet<>(List.of(1, 2, 3));
        System.out.println(hash.equals(new TreeSet<>(List.of(3, 2, 1))) + " " + hash.equals(Set.of(1, 2)) + " "
            + hash.equals(array) + " " + array.equals(hash) + " " + new ArrayList<>().equals(new HashSet<>()));
        Map<String, Integer> map = new HashMap<>(Map.of("a", 1, "b", 2));
        System.out.println(map.equals(new TreeMap<>(Map.of("b", 2, "a", 1))) + " " + map.equals(Map.of("a", 1, "b", 3)) + " "
            + map.keySet().equals(Set.of("b", "a")) + " " + map.entrySet().contains(Map.entry("a", 1)));

        // Lists: 31 * h + element; sets: the sum; maps: the sum of key ^ value.
        System.out.println(array.hashCode() + " " + linked.hashCode() + " " + List.of().hashCode() + " "
            + List.of("a", "b").hashCode() + " " + Arrays.asList(1, null).hashCode());
        System.out.println(hash.hashCode() + " " + new TreeSet<>(List.of("a", "b")).hashCode() + " "
            + new HashSet<>().hashCode());
        System.out.println(map.hashCode() + " " + Map.entry("a", 1).hashCode() + " " + new HashMap<>().hashCode());
        System.out.println(List.of(List.of(1), List.of(2, 3)).hashCode() + " " + Arrays.hashCode(new int[] {1, 2, 3}) + " "
            + Objects.hash(1, 2, 3) + " " + Objects.hash("a", null) + " " + Objects.hashCode(null));

        // The basic types
        System.out.println(Integer.valueOf(-5).hashCode() + " " + Long.valueOf(1L << 32).hashCode() + " "
            + Long.valueOf(-1).hashCode() + " "
            + Character.valueOf('a').hashCode() + " " + Boolean.valueOf(true).hashCode() + " "
            + Boolean.valueOf(false).hashCode());
        System.out.println(Double.valueOf(1.5).hashCode() + " " + Double.valueOf(0).hashCode() + " "
            + Double.valueOf(-0.0).hashCode() + " "
            + Float.valueOf(1.5f).hashCode() + " " + Byte.valueOf((byte) -1).hashCode() + " "
            + Short.valueOf((short) 300).hashCode());
        System.out.println("".hashCode() + " " + "a".hashCode() + " " + "hello world".hashCode() + " "
            + "polygenelubricants".hashCode() + " " + "\u00e9".hashCode());

        // Collections inside collections
        List<List<Integer>> one = List.of(List.of(1, 2), List.of());
        List<List<Integer>> two = new ArrayList<>();
        two.add(new LinkedList<>(List.of(1)));
        two.add(new ArrayList<>());
        System.out.print(one.equals(two) + " ");
        two.get(0).add(2);
        System.out.println(one.equals(two) + " " + (one.hashCode() == two.hashCode()));
        Map<Set<String>, List<String>> anagrams = new HashMap<>();
        anagrams.put(new HashSet<>(List.of("x", "y")), List.of("xy"));
        System.out.println(anagrams.get(Set.of("y", "x")) + " " + anagrams.get(Set.of("x")));

        // Own classes
        List<Point> points = new ArrayList<>(List.of(new Point(1, 2), new Point(3, 4)));
        System.out.println(points.contains(new Point(3, 4)) + " " + points.indexOf(new Point(1, 2)) + " "
            + points.remove(new Point(1, 2)) + " " + points.equals(List.of(new Point(3, 4))));
        Map<Name, Integer> names = new HashMap<>();
        names.merge(new Name("Ann"), 1, Integer::sum);
        names.merge(new Name("ANN"), 1, Integer::sum);
        names.merge(new Name("bob"), 1, Integer::sum);
        System.out.println(names.size() + " " + names.get(new Name("ann")) + " " + names.containsKey(new Name("BOB")) + " "
            + new HashSet<>(List.of(new Name("a"), new Name("b"))).equals(Set.of(new Name("B"), new Name("A"))));
        System.out.println(Objects.equals(null, null) + " " + Objects.equals(1, null) + " " + Objects.equals("a", "a") + " "
            + Objects.equals(List.of(1), Arrays.asList(1)));
    }
}
