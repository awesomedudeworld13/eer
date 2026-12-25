// style: class
import java.util.*;

public class TreeSets {
    record Version(int major, int minor) implements Comparable<Version> {
        @Override
        public int compareTo(Version o) { return major != o.major ? major - o.major : minor - o.minor; }

        @Override
        public String toString() { return major + "." + minor; }
    }

    public static void main(String[] args) {
        TreeSet<Integer> set = new TreeSet<>();
        for (int x : new int[] {40, 10, 30, 20, 50, 10}) System.out.print(set.add(x) + " ");
        System.out.println(set + " " + set.size());
        System.out.println(set.first() + " " + set.last() + " " + set.contains(30) + " " + set.contains(31));
        System.out.println("floor " + set.floor(30) + " " + set.floor(29) + " " + set.floor(9));
        System.out.println("ceiling " + set.ceiling(30) + " " + set.ceiling(31) + " " + set.ceiling(51));
        System.out.println("lower " + set.lower(30) + " " + set.lower(10) + ", higher " + set.higher(30) + " " + set.higher(50));
        System.out.println(set.headSet(30) + " " + set.headSet(30, true) + " " + set.tailSet(30) + " " + set.tailSet(30, false)
            + " " + set.subSet(10, 30) + " " + set.subSet(10, false, 30, true));
        System.out.println(set.descendingSet() + " " + set.pollFirst() + " " + set.pollLast() + " " + set);
        System.out.println(set.remove(30) + " " + set.remove(30) + " " + set + " " + new TreeSet<Integer>().pollFirst());
        set.addAll(List.of(5, 25, 45));
        set.headSet(20).clear();
        System.out.println(set);
        Iterator<Integer> down = set.descendingIterator();
        while (down.hasNext()) System.out.print(down.next() + " ");
        System.out.println();

        TreeSet<String> words = new TreeSet<>(List.of("pear", "Apple", "fig", "apple", "Zoo", "10", "9", ""));
        System.out.println(words + " " + words.first().isEmpty() + " " + words.higher("a"));
        // What the comparator calls equal is one and the same element.
        TreeSet<String> byLength = new TreeSet<>(Comparator.comparing(String::length));
        for (String s : new String[] {"bbb", "a", "ccc", "dd", "e"}) System.out.print(byLength.add(s) + " ");
        System.out.println(byLength + " " + byLength.contains("xxx") + " " + byLength.remove("yy") + " " + byLength);
        TreeSet<Integer> reversed = new TreeSet<>(Collections.reverseOrder());
        reversed.addAll(List.of(3, 1, 2));
        System.out.println(reversed + " " + reversed.first() + " " + reversed.higher(2) + " " + reversed.headSet(1));

        TreeSet<Version> versions = new TreeSet<>();
        for (String s : "1.10 1.9 2.0 1.2 1.9".split(" ")) {
            String[] parts = s.split("\\.");
            versions.add(new Version(Integer.parseInt(parts[0]), Integer.parseInt(parts[1])));
        }
        System.out.println(versions + " " + versions.floor(new Version(1, 99)) + " " + versions.ceiling(new Version(1, 3)));

        TreeSet<Character> letters = new TreeSet<>();
        for (char c : "hello world".toCharArray()) if (c != ' ') letters.add(c);
        StringBuilder sb = new StringBuilder();
        for (char c : letters) sb.append(c);
        System.out.println(sb + " " + letters.tailSet('l').size());

        // The closest number that is still there
        TreeSet<Integer> seats = new TreeSet<>();
        for (int i = 0; i < 10; i++) seats.add(i);
        for (int wish : new int[] {4, 4, 4, 9, 9, 0, 5}) {
            Integer below = seats.floor(wish);
            Integer above = seats.ceiling(wish);
            int got = below == null ? above : above == null || wish - below <= above - wish ? below : above;
            seats.remove(got);
            System.out.print(got + " ");
        }
        System.out.println(seats);

        TreeSet<Integer> many = new TreeSet<>();
        int x = 1;
        for (int i = 0; i < 4000; i++) {
            x = x * 171 % 30269;
            many.add(x);
            if (i % 4 == 0) many.pollFirst();
        }
        long sum = 0;
        for (int m : many) sum += m;
        System.out.println(many.size() + " " + many.first() + " " + many.last() + " " + sum + " " + many.headSet(15000).size());
        System.out.println(new TreeSet<>(List.of(2, 1)).equals(new HashSet<>(List.of(1, 2))) + " "
            + new ArrayList<>(many).get(100));
    }
}
