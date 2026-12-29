// style: class
import java.util.*;

public class Main {
    static <T> int length(Chain<T>.Link link) { return link == null ? 0 : 1 + length(link.next); }
    static <T> T last(Chain<T>.Link link) { return link.next == null ? link.value : last(link.next); }

    static Chain<Integer>.Link find(Chain<Integer> chain, int wanted) {
        for (Chain<Integer>.Link l = chain.first; l != null; l = l.next) if (l.value == wanted) return l;
        return null;
    }

    public static void main(String[] args) {
        Chain<Integer> chain = new Chain<Integer>().push(3).push(2).push(1);
        Chain<Integer>.Link link = chain.first;
        System.out.println(link.value + link.next.value + " " + length(link) + " " + last(link));
        System.out.println(find(chain, 2).next.value + " " + (find(chain, 9) == null) + " " + (link.owner() == chain));
        Chain<Integer>.Link extra = chain.new Link(7, link);
        System.out.println(length(extra) + " " + chain.size);
        Chain<Integer>.Walk walk = chain.iterator();
        walk.next();
        while (walk.hasNext()) System.out.print(walk.next() * 10 + " ");
        System.out.println();

        Table<String, Double> table = new Table<>();
        table.put("pear", 2.5);
        Table<String, Double>.Entry apple = table.put("apple", 1.5);
        Map<String, Table<String, Double>.Entry> byName = new TreeMap<>();
        for (Table<String, Double>.Entry e : table.entries) byName.put(e.key, e);
        Collections.sort(table.entries);
        System.out.println(table.entries + " " + byName.get("pear").value + " " + (table.entries.get(0) == apple));
        PriorityQueue<Table<String, Double>.Entry> queue = new PriorityQueue<>((a, b) -> Double.compare(b.value, a.value));
        queue.addAll(table.entries);
        System.out.println(queue.poll() + " " + queue.poll().getClass().getSimpleName());
    }
}

/** Linked structures whose nodes are inner classes of generic ones, seen from outside. */
class Chain<T> implements Iterable<T> {
    class Link {
        T value;
        Link next;
        Link(T value, Link next) { this.value = value; this.next = next; size++; }
        Chain<T> owner() { return Chain.this; }
    }
    class Walk implements Iterator<T> {
        Link at = first;
        public boolean hasNext() { return at != null; }
        public T next() { T v = at.value; at = at.next; return v; }
    }
    Link first;
    int size;
    Chain<T> push(T v) { first = new Link(v, first); return this; }
    public Walk iterator() { return new Walk(); }
}

class Table<K extends Comparable<K>, V> {
    class Entry implements Comparable<Table<K, V>.Entry> {
        K key;
        V value;
        Entry(K key, V value) { this.key = key; this.value = value; }
        public int compareTo(Table<K, V>.Entry other) { return key.compareTo(other.key); }
        public String toString() { return key + "=" + value; }
    }
    List<Entry> entries = new ArrayList<>();
    Entry put(K key, V value) { Entry e = new Entry(key, value); entries.add(e); return e; }
}
