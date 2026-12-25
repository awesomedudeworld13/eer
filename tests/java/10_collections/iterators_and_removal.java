// style: class
import java.util.*;

public class IteratorsAndRemoval {
    public static void main(String[] args) {
        List<Integer> list = new ArrayList<>();
        for (int i = 1; i <= 10; i++) list.add(i);
        Iterator<Integer> it = list.iterator();
        while (it.hasNext()) if (it.next() % 3 == 0) it.remove();
        System.out.println(list);
        Iterator<Integer> first = list.iterator();
        first.next();
        first.remove();
        first.next();
        first.remove();
        System.out.println(list + " " + first.next());
        try {
            Iterator<Integer> fresh = list.iterator();
            fresh.remove();
        } catch (IllegalStateException e) {
            System.out.println("remove before next");
        }
        try {
            Iterator<Integer> end = List.of(1).iterator();
            end.next();
            end.next();
        } catch (NoSuchElementException e) {
            System.out.println("next at the end");
        }

        // Removing by position: backwards nothing is skipped.
        List<Integer> forward = new ArrayList<>(List.of(1, 2, 2, 2, 3, 2));
        List<Integer> backward = new ArrayList<>(forward);
        for (int i = 0; i < forward.size(); i++) if (forward.get(i) == 2) forward.remove(i);
        for (int i = backward.size() - 1; i >= 0; i--) if (backward.get(i) == 2) backward.remove(i);
        System.out.println(forward + " " + backward);

        // A list iterator goes both ways and can change the list.
        List<String> words = new ArrayList<>(List.of("one", "two", "three", "four"));
        ListIterator<String> cursor = words.listIterator();
        while (cursor.hasNext()) {
            int index = cursor.nextIndex();
            String w = cursor.next();
            if (w.length() > 3) cursor.set(w.toUpperCase());
            if (index == 0) cursor.add("one and a half");
            if (w.equals("two")) cursor.remove();
        }
        System.out.println(words + " " + cursor.previousIndex());
        while (cursor.hasPrevious()) {
            String w = cursor.previous();
            if (w.startsWith("o")) cursor.set("<" + w + ">");
            System.out.print(w.length() + " ");
        }
        System.out.println(words + " " + cursor.nextIndex());
        ListIterator<String> middle = words.listIterator(2);
        System.out.println(middle.previous() + " " + middle.next() + " " + middle.next() + " " + middle.hasPrevious());

        // Maps and sets
        Map<String, Integer> stock = new LinkedHashMap<>();
        for (String s : "nut bolt nail screw".split(" ")) stock.put(s, s.length() * 10 % 7);
        System.out.println(stock);
        Iterator<Map.Entry<String, Integer>> entries = stock.entrySet().iterator();
        while (entries.hasNext()) {
            Map.Entry<String, Integer> e = entries.next();
            if (e.getValue() == 5) entries.remove();
            else e.setValue(-e.getValue());
        }
        System.out.println(stock);
        Iterator<String> keys = stock.keySet().iterator();
        keys.next();
        keys.remove();
        System.out.println(stock + " " + stock.size());
        TreeSet<Integer> tree = new TreeSet<>(List.of(5, 1, 4, 2, 3));
        for (Iterator<Integer> i = tree.iterator(); i.hasNext(); ) if (i.next() < 4) i.remove();
        ArrayDeque<Integer> deque = new ArrayDeque<>(List.of(1, 2, 3, 4));
        for (Iterator<Integer> i = deque.iterator(); i.hasNext(); ) if (i.next() % 2 == 1) i.remove();
        LinkedList<Integer> linked = new LinkedList<>(List.of(1, 2, 3, 4));
        for (Iterator<Integer> i = linked.iterator(); i.hasNext(); ) if (i.next() % 2 == 0) i.remove();
        System.out.println(tree + " " + deque + " " + linked);
        Set<Integer> hash = new HashSet<>();
        for (int i = 0; i < 100; i++) hash.add(i);
        int seen = 0;
        for (Iterator<Integer> i = hash.iterator(); i.hasNext(); ) {
            seen++;
            if (i.next() >= 3) i.remove();
        }
        System.out.println(seen + " " + new TreeSet<>(hash));

        // Two iterators over the same list do not disturb each other.
        List<Character> letters = List.of('a', 'b', 'c');
        Iterator<Character> outer = letters.iterator();
        while (outer.hasNext()) {
            char x = outer.next();
            Iterator<Character> inner = letters.iterator();
            while (inner.hasNext()) System.out.print(x + "" + inner.next() + " ");
        }
        System.out.println();
        int pairs = 0;
        for (int a : list) for (int b : list) if (a < b) pairs++;
        System.out.println("pairs " + pairs);
    }
}
