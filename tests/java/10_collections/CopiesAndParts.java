// style: class
import java.util.*;
import java.util.stream.*;

// Copies of collections, parts of lists, and lists as keys.
public class CopiesAndParts {
    public static void main(String[] args) {
        // Sorted maps and sets keep their order in a copy.
        for (int n : new int[]{0, 1, 2, 3, 7, 8, 100, 1000}) {
            TreeMap<Integer, String> up = new TreeMap<>();
            TreeMap<Integer, String> down = new TreeMap<>(Comparator.reverseOrder());
            for (int i = 0; i < n; i++) { up.put(i * 7 % 1009, "v" + i); down.put(i * 7 % 1009, "w" + i); }
            TreeMap<Integer, String> a = new TreeMap<>(up), b = new TreeMap<>(), c = new TreeMap<>(up.descendingMap()), d = new TreeMap<>(up.subMap(5, 500));
            b.putAll(down);
            TreeMap<Integer, String> e = new TreeMap<>(down);
            TreeMap<Integer, String> f = new TreeMap<>((Map<Integer, String>) down);
            a.putAll(d); a.putAll(a);
            // The copies still work as maps.
            for (int i = 0; i < n; i += 3) { a.remove(i); b.put(i, "x"); c.remove(i * 2); }
            System.out.println(a.hashCode() + " " + b.hashCode() + " " + c.hashCode() + " " + d.hashCode() + " " + e.hashCode() + " " + a.size() + " " + c.size() + " " + a.ceilingKey(40) + " " + b.lastEntry() + " " + c.firstEntry() + " " + d.lastEntry() + " " + e.firstEntry() + " " + f.firstEntry());
            TreeSet<Integer> s = new TreeSet<>(up.keySet()), t = new TreeSet<>(s), u = new TreeSet<>(s.descendingSet()), v = new TreeSet<>(Comparator.reverseOrder());
            v.addAll(s);
            TreeSet<Integer> w = new TreeSet<>(s.headSet(300)), x = new TreeSet<>();
            System.out.println(x.addAll(s) + " " + x.addAll(t) + " " + x.equals(t) + " " + (n > 0 ? u.first() + " " + v.first() + " " + w.last() : ""));
        }

        PriorityQueue<Integer> queue = new PriorityQueue<>(Comparator.reverseOrder());
        queue.addAll(List.of(3, 9, 4, 1));
        TreeSet<Integer> sorted = new TreeSet<>(queue);
        System.out.println(new PriorityQueue<>(queue).peek() + " " + new PriorityQueue<>((Collection<Integer>) queue).peek() + " " + new PriorityQueue<>(sorted).peek() + " " + new PriorityQueue<>(sorted.descendingSet()).peek() + " " + new PriorityQueue<>(List.copyOf(queue)).peek());

        // Parts of lists.
        for (List<Integer> list : List.of(new ArrayList<Integer>(), new LinkedList<Integer>())) {
            for (int i = 0; i < 20; i++) list.add(i);
            List<Integer> part = list.subList(5, 15), inner = part.subList(2, 6);
            int sum = 0;
            for (int x : inner) sum = sum * 10 + x;
            for (Iterator<Integer> i = inner.iterator(); i.hasNext();) if (i.next() % 2 == 0) i.remove();
            System.out.println(sum + " " + inner + " " + part + " " + list);
            inner.clear();
            System.out.println(inner + " " + part + " " + list + " " + part.hashCode() + " " + part.equals(new ArrayList<>(part)) + " " + new ArrayList<>(part).equals(part));
            part.addAll(1, List.of(70, 71));
            part.subList(0, 0).clear();
            System.out.println(part + " " + list.size() + " " + part.indexOf(71) + " " + part.contains(3));
            try { Iterator<Integer> i = part.iterator(); while (true) i.next(); } catch (NoSuchElementException e) { System.out.println("end"); }
            try { for (int x : part) if (x == 70) part.add(1); } catch (ConcurrentModificationException e) { System.out.println("part changed"); }
            try { part.iterator().remove(); } catch (IllegalStateException e) { System.out.println("nothing"); }
            list.add(99);
            try { for (int x : part) System.out.println(x); } catch (ConcurrentModificationException e) { System.out.println("list changed"); }
            try { part.clear(); } catch (ConcurrentModificationException e) { System.out.println("list changed"); }
        }
        try { List.of(1, 2, 3).subList(0, 2).clear(); } catch (UnsupportedOperationException e) { System.out.println("constant"); }
        try { Arrays.asList(1, 2, 3).remove(2); } catch (UnsupportedOperationException e) { System.out.println("fixed"); }
        try { List.of(1, 2, 3).remove(2); } catch (UnsupportedOperationException e) { System.out.println("fixed"); }

        // A list of its own kind is copied as it goes through its items.
        List<Integer> odd = new AbstractList<>() {
            public Integer get(int i) { return 2 * i + 1; }
            public int size() { return 4; }
        };
        ArrayList<Integer> copy = new ArrayList<>(odd);
        copy.addAll(odd); copy.addAll(2, copy); copy.addAll(new TreeSet<>(copy)); copy.addAll(List.of());
        System.out.println(copy + " " + copy.addAll(new ArrayList<>()) + " " + copy.addAll(copy) + " " + copy.size());
        while (copy.size() > 3) copy.remove(copy.size() - 1);
        System.out.println(copy + " " + copy.equals(odd) + " " + odd.equals(new ArrayList<>(odd)) + " " + odd.hashCode() + " " + new ArrayList<>(odd).hashCode());

        Map<List<?>, Integer> keys = new HashMap<>();
        for (int i = 0; i < 50; i++) keys.merge(i % 2 == 0 ? List.of(i % 5, "x") : new ArrayList<>(Arrays.asList(i % 5, "x")), 1, Integer::sum);
        keys.put(new LinkedList<>(List.of(1, "x")), -1);
        keys.put(new ArrayList<>(Arrays.asList(null, null)), 7);
        System.out.println(keys.size() + " " + keys.get(List.of(1, "x")) + " " + keys.get(Arrays.asList(null, null)) + " " + keys.get(List.of()));
        System.out.println(List.of(1, 2).equals(List.of(1L, 2L)) + " " + new ArrayList<Integer>().equals(new ArrayList<String>()) + " " + List.of(1, 2).equals(Set.of(1, 2)) + " " + List.of(List.of(1), List.of(2, 3)).equals(Arrays.asList(Arrays.asList(1), Arrays.asList(2, 3))));
        ArrayList<Object> self = new ArrayList<>();
        self.add(1);
        System.out.println(self.equals(null) + " " + self.equals(List.of(1)) + " " + self.hashCode());

        for (long x : new long[]{0, 1, 7, 8, 255, -1, Long.MIN_VALUE, Long.MAX_VALUE, 123456789}) System.out.println(Long.toHexString(x) + " " + Long.toOctalString(x) + " " + Long.toBinaryString(x) + " " + Integer.toBinaryString((int) x) + " " + Integer.toHexString((int) x) + " " + Integer.toOctalString((int) x) + " " + Long.toString(x, 32) + " " + Long.toString(x, 36) + " " + Long.toString(x, 4) + " " + Integer.toString((int) x, 2) + " " + Integer.toString((int) x, 3));
    }
}
