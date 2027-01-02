// style: class
import java.util.*;

// Changes at all places of a LinkedList, compared with an ArrayList.
public class LinkedListChanges {
    static void check(List<Integer> a, LinkedList<Integer> b) {
        if (!a.equals(b) || !b.equals(a) || a.size() != b.size()) throw new IllegalStateException(a + " " + b);
        for (int i = 0; i < a.size(); i++) if (!a.get(i).equals(b.get(i))) throw new IllegalStateException("at " + i);
        if (!a.isEmpty() && (!a.get(0).equals(b.getFirst()) || !a.get(a.size() - 1).equals(b.peekLast()))) throw new IllegalStateException("ends");
    }

    static long round(long seed, int steps, int limit) {
        Random r = new Random(seed);
        List<Integer> a = new ArrayList<>();
        LinkedList<Integer> b = new LinkedList<>();
        long hash = 0;
        for (int step = 0; step < steps; step++) {
            int kind = r.nextInt(a.size() > limit ? 14 : 20), n = a.size(), x = r.nextInt(1000);
            if (kind < 2 && n > 0) { int i = r.nextInt(n); a.remove(i); b.remove(i); }
            else if (kind == 2 && n > 0) { a.remove(0); b.removeFirst(); }
            else if (kind == 3 && n > 0) { a.remove(n - 1); b.pollLast(); }
            else if (kind == 4 && n > 0) { int i = r.nextInt(n); a.set(i, x); b.set(i, x); }
            else if (kind < 8) {
                // Both iterators make the same changes.
                int from = r.nextInt(n + 1), mod = 2 + r.nextInt(4);
                ListIterator<Integer> i = a.listIterator(from), j = b.listIterator(from);
                boolean back = r.nextBoolean();
                for (int k = 0; k < 20 && (back ? i.hasPrevious() : i.hasNext()); k++) {
                    int v = back ? i.previous() : i.next(), w = back ? j.previous() : j.next();
                    if (v != w || i.nextIndex() != j.nextIndex()) throw new IllegalStateException(v + " " + w);
                    if (v % mod == 0) { i.remove(); j.remove(); }
                    else if (v % mod == 1 && a.size() <= limit) { i.add(v / 2); j.add(v / 2); if (back) { i.previous(); j.previous(); } }
                    else if (v % 7 == 0) { i.set(v + 1); j.set(v + 1); }
                }
            }
            else if (kind == 8) { Iterator<Integer> i = a.iterator(), j = b.iterator(); while (i.hasNext()) { if (i.next() % 5 == 0) i.remove(); if (j.next() % 5 == 0) j.remove(); } }
            else if (kind == 9 && n > 4) { int i = r.nextInt(n - 2); a.subList(i, i + 2).clear(); b.subList(i, i + 2).clear(); }
            else if (kind == 10) { Integer v = x % 50; if (a.remove(v) != b.remove(v)) throw new IllegalStateException("remove"); }
            else if (kind == 11 && r.nextInt(20) == 0) { a.clear(); b.clear(); }
            else if (kind < 15) { a.add(x); b.add(x); }
            else if (kind == 15) { a.add(0, x); b.addFirst(x); }
            else if (kind < 19) { int i = r.nextInt(n + 1); a.add(i, x); b.add(i, x); }
            else { int i = r.nextInt(n + 1); List<Integer> more = List.of(x, x + 1, x + 2, x + 3, x + 4); a.addAll(i, more); b.addAll(i, more); }
            check(a, b);
            hash = hash * 31 + a.hashCode();
        }
        return hash;
    }

    public static void main(String[] args) {
        for (int i = 0; i < 40; i++) System.out.println(round(i, 400, 5 + i * 3));
        LinkedList<Integer> list = new LinkedList<>(List.of(1, 2, 3, 4, 5, 6));
        list.add(3, null);
        System.out.println(list + " " + list.indexOf(null) + " " + list.contains(7));
        list.remove(1);
        System.out.println(list.reversed() + " " + list.clone() + " " + Arrays.toString(list.toArray()));
        try { for (int x : List.copyOf(list.subList(0, 2))) list.add(x); for (Integer x : list) list.remove(x); } catch (ConcurrentModificationException e) { System.out.println("changed"); }
        try { Iterator<Integer> i = list.iterator(); i.next(); i.remove(); i.remove(); } catch (IllegalStateException e) { System.out.println("nothing to remove"); }
        try { list.remove(50); } catch (IndexOutOfBoundsException e) { System.out.println(e.getMessage()); }

        // Keys whose hash codes are the same as those of `null`, and of others.
        Map<Integer, String> map = new HashMap<>();
        map.put(null, "none"); map.put(0, "zero"); map.put(-1, "minus"); map.put(Integer.MIN_VALUE, "least");
        System.out.println(map.get(0) + map.get(null) + map.get(-1) + map.get(Integer.MIN_VALUE) + map.get(1) + map.remove(0) + map.get(null) + map.get(0));
        Map<Object, String> mixed = new HashMap<>();
        mixed.put(97, "number"); mixed.put("a", "text"); mixed.put('a', "char"); mixed.put(97L, "long");
        System.out.println(mixed.get(97) + mixed.get("a") + mixed.get('a') + mixed.get(97L));

        CharSequence[] texts = {"text", new StringBuilder("builder"), "größe", ""};
        int sum = 0;
        for (CharSequence t : texts) for (int i = 0; i < t.length(); i++) sum = sum * 31 + t.charAt(i);
        System.out.println(sum);
        try { System.out.println(texts[0].charAt(4)); } catch (IndexOutOfBoundsException e) { System.out.println("outside"); }
    }
}
