// style: class
// uses: ConcurrentModificationException
import java.util.*;

// Changing a collection while a for-each loop goes through it is noticed at the next step.
public class ConcurrentModification {
    public static void main(String[] args) {
        List<Integer> list = new ArrayList<>(List.of(1, 2, 3, 4, 5));
        int steps = 0;
        try {
            for (Integer x : list) {
                steps++;
                if (x == 2) list.remove(x);
            }
        } catch (ConcurrentModificationException e) {
            System.out.println("list changed: " + list + " after " + steps + " " + e.getMessage());
        }
        // The last step but one: hasNext compares the position with the size, so the loop just ends.
        steps = 0;
        for (Integer x : list) {
            steps++;
            if (x == 4) list.remove(x);
        }
        System.out.println("unnoticed: " + list + " after " + steps);
        try {
            for (Integer x : list) list.add(x);
        } catch (ConcurrentModificationException e) {
            System.out.println("added: " + list);
        }
        // Setting an element is no such change.
        for (int x : list) list.set(0, x * 2);
        System.out.println(list);

        Map<Integer, String> map = new TreeMap<>(Map.of(1, "a", 2, "b", 3, "c"));
        try {
            for (int k : map.keySet()) map.put(k + 10, "new");
        } catch (ConcurrentModificationException e) {
            System.out.println("map changed: " + map);
        }
        for (int k : map.keySet()) map.put(k, "same key");
        System.out.println(map);

        Iterator<Integer> it = list.iterator();
        list.add(99);
        System.out.println(it.hasNext());
        try {
            it.next();
        } catch (ConcurrentModificationException e) {
            System.out.println("the iterator is out of date");
        }
        try {
            list.forEach(x -> { if (x == 99) list.clear(); });
        } catch (ConcurrentModificationException e) {
            System.out.println("cleared: " + list);
        }
    }
}
