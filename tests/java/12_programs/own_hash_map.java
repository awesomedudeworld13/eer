// style: class
// uses: inner class, an array of a generic class made from its raw type
import java.util.*;
import java.util.function.BiFunction;

public class OwnHashMap {
    static class Table<K, V> implements Iterable<Table.Entry<K, V>> {
        static class Entry<K, V> {
            final K key;
            final int hash;
            V value;
            Entry<K, V> next;

            Entry(K key, int hash, V value, Entry<K, V> next) {
                this.key = key;
                this.hash = hash;
                this.value = value;
                this.next = next;
            }

            @Override
            public String toString() { return key + "=" + value; }
        }

        private Entry<K, V>[] buckets;
        private int size = 0;
        private int resizes = 0;

        Table() { this(4); }

        Table(int capacity) { buckets = (Entry<K, V>[]) new Entry[capacity]; }

        private static int hash(Object key) {
            int h = key == null ? 0 : key.hashCode();
            return h ^ h >>> 16;
        }

        private Entry<K, V> find(Object key) {
            int h = hash(key);
            for (Entry<K, V> e = buckets[h & buckets.length - 1]; e != null; e = e.next) {
                if (e.hash == h && Objects.equals(e.key, key)) return e;
            }
            return null;
        }

        V get(K key) {
            Entry<K, V> e = find(key);
            return e == null ? null : e.value;
        }

        boolean contains(K key) { return find(key) != null; }

        V put(K key, V value) {
            Entry<K, V> e = find(key);
            if (e != null) {
                V old = e.value;
                e.value = value;
                return old;
            }
            if (size >= buckets.length * 3 / 4) grow();
            int h = hash(key);
            int slot = h & buckets.length - 1;
            buckets[slot] = new Entry<>(key, h, value, buckets[slot]);
            size++;
            return null;
        }

        V merge(K key, V value, BiFunction<V, V, V> join) {
            Entry<K, V> e = find(key);
            V next = e == null ? value : join.apply(e.value, value);
            put(key, next);
            return next;
        }

        V remove(K key) {
            int h = hash(key);
            int slot = h & buckets.length - 1;
            Entry<K, V> before = null;
            for (Entry<K, V> e = buckets[slot]; e != null; before = e, e = e.next) {
                if (e.hash != h || !Objects.equals(e.key, key)) continue;
                if (before == null) buckets[slot] = e.next;
                else before.next = e.next;
                size--;
                return e.value;
            }
            return null;
        }

        private void grow() {
            Entry<K, V>[] old = buckets;
            buckets = (Entry<K, V>[]) new Entry[old.length * 2];
            resizes++;
            for (Entry<K, V> head : old) {
                while (head != null) {
                    Entry<K, V> next = head.next;
                    int slot = head.hash & buckets.length - 1;
                    head.next = buckets[slot];
                    buckets[slot] = head;
                    head = next;
                }
            }
        }

        int longestChain() {
            int longest = 0;
            for (Entry<K, V> head : buckets) {
                int n = 0;
                for (Entry<K, V> e = head; e != null; e = e.next) n++;
                longest = Math.max(longest, n);
            }
            return longest;
        }

        @Override
        public Iterator<Entry<K, V>> iterator() { return new EntryIterator(); }

        private class EntryIterator implements Iterator<Entry<K, V>> {
            private int slot = 0;
            private Entry<K, V> at = null;

            EntryIterator() { advance(); }

            private void advance() { while (at == null && slot < buckets.length) at = buckets[slot++]; }

            @Override
            public boolean hasNext() { return at != null; }

            @Override
            public Entry<K, V> next() {
                if (at == null) throw new NoSuchElementException();
                Entry<K, V> e = at;
                at = at.next;
                advance();
                return e;
            }
        }

        @Override
        public String toString() {
            StringJoiner s = new StringJoiner(", ", "{", "}");
            for (Entry<K, V> e : this) s.add(e.toString());
            return s.toString();
        }
    }

    // All keys end in the same place.
    record Awkward(String name) {
        @Override
        public int hashCode() { return 42; }
    }

    public static void main(String[] args) {
        // The hash code of a string is fixed by the language, so the order of this map is known.
        Table<String, Integer> ages = new Table<>();
        System.out.println(ages + " " + ages.put("ann", 30) + " " + ages.put("bob", 25) + " " + ages.put("ann", 31) + " " + ages);
        for (String s : "cid dan eve fay gus".split(" ")) ages.put(s, s.hashCode() % 50);
        System.out.println(ages + " " + ages.size + " " + ages.buckets.length + " " + ages.resizes);
        System.out.println(ages.get("ann") + " " + ages.get("zoe") + " " + ages.contains("dan") + " " + ages.contains("DAN"));
        System.out.println(ages.remove("bob") + " " + ages.remove("bob") + " " + ages.size + " " + ages);
        ages.put(null, 1);
        ages.put("none", null);
        System.out.println(ages.get(null) + " " + ages.contains(null) + " " + ages.get("none") + " " + ages.contains("none")
            + " " + ages.size);

        Table<String, Integer> words = new Table<>();
        for (String w : "to be or not to be that is the question to be".split(" ")) words.merge(w, 1, Integer::sum);
        System.out.println(words);

        Table<Awkward, Integer> chain = new Table<>(8);
        for (String s : new String[] {"a", "b", "c", "d"}) chain.put(new Awkward(s), s.charAt(0) - 'a');
        System.out.println(chain.longestChain() + " " + chain.get(new Awkward("c")) + " " + chain.remove(new Awkward("b")) + " "
            + chain.remove(new Awkward("d")) + " " + chain.remove(new Awkward("x")) + " " + chain.size);
        for (Table.Entry<Awkward, Integer> e : chain) System.out.print(e.key.name() + e.value + " ");
        System.out.println(chain.longestChain());

        // The same changes on the own map and on the one from the library
        Table<Integer, Long> own = new Table<>();
        Map<Integer, Long> real = new HashMap<>();
        int wrong = 0;
        long state = 1;
        for (int i = 0; i < 20_000; i++) {
            state = state * 6364136223846793005L + 1442695040888963407L;
            int key = (int) (state >>> 54) - 300;
            if ((state >>> 40 & 3) == 0) {
                if (!Objects.equals(own.remove(key), real.remove(key))) wrong++;
            } else if (!Objects.equals(own.put(key, state), real.put(key, state))) {
                wrong++;
            }
        }
        long sum = 0;
        int count = 0;
        for (Table.Entry<Integer, Long> e : own) {
            if (!e.value.equals(real.get(e.key))) wrong++;
            sum += e.key * 31L ^ e.value;
            count++;
        }
        System.out.println("wrong " + wrong + ", size " + own.size + " " + (count == real.size()) + ", buckets "
            + own.buckets.length + ", longest " + own.longestChain() + ", check " + sum);
        try {
            new Table<String, String>().iterator().next();
        } catch (NoSuchElementException e) {
            System.out.println("nothing there");
        }
    }
}
