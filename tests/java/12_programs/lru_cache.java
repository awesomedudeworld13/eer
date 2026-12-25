// style: class
// uses: inner class
import java.util.HashMap;
import java.util.Iterator;
import java.util.Map;
import java.util.NoSuchElementException;
import java.util.function.BiConsumer;
import java.util.function.Function;

public class LruCache<K, V> implements Iterable<K> {
    private class Node {
        K key;
        V value;
        Node before;
        Node after;
    }

    private final int capacity;
    private final Map<K, Node> nodes = new HashMap<>();
    private final Node head = new Node();
    private final Node tail = new Node();
    private BiConsumer<K, V> onRemove = (k, v) -> { };
    private int hits;
    private int misses;

    public LruCache(int capacity) {
        if (capacity < 1) throw new IllegalArgumentException("capacity " + capacity);
        this.capacity = capacity;
        head.after = tail;
        tail.before = head;
    }

    public void onRemove(BiConsumer<K, V> action) { onRemove = action; }

    private void unlink(Node n) {
        n.before.after = n.after;
        n.after.before = n.before;
    }

    private void insertFirst(Node n) {
        n.after = head.after;
        n.before = head;
        head.after.before = n;
        head.after = n;
    }

    public V get(K key) {
        Node n = nodes.get(key);
        if (n == null) {
            misses++;
            return null;
        }
        hits++;
        unlink(n);
        insertFirst(n);
        return n.value;
    }

    public void put(K key, V value) {
        Node n = nodes.get(key);
        if (n != null) {
            n.value = value;
            unlink(n);
            insertFirst(n);
            return;
        }
        if (nodes.size() == capacity) {
            Node last = tail.before;
            unlink(last);
            nodes.remove(last.key);
            onRemove.accept(last.key, last.value);
        }
        n = new Node();
        n.key = key;
        n.value = value;
        nodes.put(key, n);
        insertFirst(n);
    }

    public V get(K key, Function<K, V> maker) {
        V value = get(key);
        if (value == null) {
            value = maker.apply(key);
            put(key, value);
        }
        return value;
    }

    public int size() { return nodes.size(); }

    // From the newest to the oldest
    @Override
    public Iterator<K> iterator() { return new KeyIterator(); }

    private class KeyIterator implements Iterator<K> {
        private Node at = head.after;

        @Override
        public boolean hasNext() { return at != tail; }

        @Override
        public K next() {
            if (at == tail) throw new NoSuchElementException();
            K key = at.key;
            at = at.after;
            return key;
        }
    }

    @Override
    public String toString() {
        StringBuilder sb = new StringBuilder("[");
        for (K key : this) sb.append(sb.length() > 1 ? " " : "").append(key).append('=').append(nodes.get(key).value);
        return sb.append(']').toString();
    }

    private static int computed = 0;

    static long collatzLength(long n, LruCache<Long, Long> cache) {
        if (n == 1) return 1;
        Long known = cache.get(n);
        if (known != null) return known;
        long length = 1 + collatzLength(n % 2 == 0 ? n / 2 : 3 * n + 1, cache);
        cache.put(n, length);
        return length;
    }

    public static void main(String[] args) {
        LruCache<String, Integer> cache = new LruCache<>(3);
        StringBuilder removed = new StringBuilder();
        cache.onRemove((k, v) -> removed.append(k).append(v).append(' '));
        cache.put("a", 1);
        cache.put("b", 2);
        cache.put("c", 3);
        System.out.println(cache + " " + cache.get("a") + " " + cache);
        cache.put("d", 4);
        System.out.println(cache + " " + cache.get("b") + " removed " + removed.toString().trim());
        cache.put("c", 33);
        cache.put("e", 5);
        System.out.println(cache + " " + cache.size() + " removed " + removed.toString().trim());
        System.out.println("hits " + cache.hits + ", misses " + cache.misses);

        LruCache<Integer, String> squares = new LruCache<>(4);
        StringBuilder sb = new StringBuilder();
        for (int n : new int[] {1, 2, 3, 1, 4, 5, 1, 2, 5, 3}) {
            sb.append(squares.get(n, k -> {
                computed++;
                return "s" + k * k;
            })).append(' ');
        }
        System.out.println(sb + "computed " + computed + " " + squares);

        // The answer is the same for every size, only the number of hits differs.
        for (int capacity : new int[] {1, 10, 100, 1000}) {
            LruCache<Long, Long> memory = new LruCache<>(capacity);
            long best = 0;
            long longest = 0;
            for (long n = 1; n <= 300; n++) {
                long length = collatzLength(n, memory);
                if (length > longest) {
                    longest = length;
                    best = n;
                }
            }
            System.out.println(capacity + ": " + best + " with " + longest + ", hits " + memory.hits + ", misses " + memory.misses
                + ", size " + memory.size());
        }
        LruCache<Character, Character> one = new LruCache<>(1);
        for (char c = 'a'; c <= 'e'; c++) one.put(c, (char) (c - 32));
        Iterator<Character> it = one.iterator();
        System.out.println(one + " " + it.next() + " " + it.hasNext() + " " + one.get('a'));
        try {
            new LruCache<String, String>(0);
        } catch (IllegalArgumentException e) {
            System.out.println(e.getMessage());
        }
    }
}
