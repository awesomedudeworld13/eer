// style: top-level
// uses: the methods that Java 21 added for both ends of a collection
import java.util.*;

void main() {
    List<Integer> list = new ArrayList<>(List.of(1, 2, 3, 4));
    System.out.println(list.getFirst() + " " + list.getLast() + " " + list.reversed());
    list.addFirst(0);
    list.addLast(5);
    System.out.println(list + " " + list.removeFirst() + " " + list.removeLast() + " " + list);
    // reversed is a view.
    List<Integer> back = list.reversed();
    back.set(0, 40);
    back.add(10);
    System.out.println(list + " " + back + " " + back.get(1) + " " + back.indexOf(40));
    for (int x : list.reversed()) System.out.print(x + " ");
    System.out.println(List.of("a", "b").reversed() + " " + List.of(7).getLast());
    try {
        new ArrayList<Integer>().getFirst();
    } catch (NoSuchElementException e) {
        System.out.println("empty");
    }

    Deque<String> deque = new ArrayDeque<>(List.of("x", "y", "z"));
    System.out.println(deque.reversed() + " " + deque.reversed().getFirst() + " " + deque.getFirst());
    LinkedHashSet<Integer> set = new LinkedHashSet<>(List.of(3, 1, 2));
    set.addFirst(2);
    set.addLast(3);
    System.out.println(set + " " + set.getFirst() + " " + set.reversed() + " " + set.removeLast() + " " + set);
    TreeSet<String> tree = new TreeSet<>(List.of("m", "a", "z"));
    System.out.println(tree.getFirst() + tree.getLast() + " " + tree.reversed());

    LinkedHashMap<String, Integer> map = new LinkedHashMap<>();
    map.put("one", 1);
    map.put("two", 2);
    map.putFirst("zero", 0);
    map.putLast("one", 11);
    System.out.println(map + " " + map.firstEntry() + " " + map.lastEntry().getValue() + " " + map.reversed());
    System.out.println(map.sequencedKeySet().reversed() + " " + map.sequencedValues().getFirst() + " " + map.pollFirstEntry()
        + " " + map.pollLastEntry() + " " + map);
}
