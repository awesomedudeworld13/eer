import java.util.*;

// Everything that changes an EnumMap or an EnumSet, compared with a TreeMap and a TreeSet.
public class Main {
    enum Key { A, B, C { int f() { return 2; } }, D, E, F, G, H, I, J; int f() { return 1; } }
    enum None {}

    static String look(Map<Key, Integer> m) { return m + " " + m.size() + " " + m.keySet() + m.values() + m.containsValue(3); }
    public static void main(String[] args) {
        Random random = new Random(4);
        Key[] keys = Key.values();
        int hash = 0;
        for (int round = 0; round < 2000; round++) {
            Map<Key, Integer> a = new EnumMap<>(Key.class), b = new TreeMap<>();
            Set<Key> s = EnumSet.noneOf(Key.class), t = new TreeSet<>();
            for (int i = 0; i < 40; i++) {
                Key k = keys[random.nextInt(1 + round % 10)];
                int v = random.nextInt(5);
                Object x, y;
                switch (random.nextInt(14)) {
                    case 0, 1: x = a.put(k, v); y = b.put(k, v); break;
                    case 2: x = a.remove(k); y = b.remove(k); break;
                    case 3: x = a.merge(k, v, (p, q) -> p + q > 6 ? null : p + q); y = b.merge(k, v, (p, q) -> p + q > 6 ? null : p + q); break;
                    case 4: x = a.keySet().remove(k); y = b.keySet().remove(k); break;
                    case 5: x = a.values().remove(v); y = b.values().remove(v); break;
                    case 6: x = a.entrySet().removeIf(e -> e.getValue() == v); y = b.entrySet().removeIf(e -> e.getValue() == v); break;
                    case 7: x = a.putIfAbsent(k, v); y = b.putIfAbsent(k, v); break;
                    case 8: x = a.computeIfPresent(k, (p, q) -> q > 2 ? null : q + 1); y = b.computeIfPresent(k, (p, q) -> q > 2 ? null : q + 1); break;
                    case 9: x = s.add(k); y = t.add(k); break;
                    case 10: x = s.remove(k); y = t.remove(k); break;
                    case 11: x = s.contains(k); y = t.contains(k); break;
                    case 12: x = s.removeIf(e -> e.ordinal() % 3 == v); y = t.removeIf(e -> e.ordinal() % 3 == v); break;
                    default:
                        x = a.get(k); y = b.get(k);
                        if (v == 0) { a.clear(); b.clear(); s.clear(); t.clear(); }
                        for (var e : a.entrySet()) e.setValue(e.getValue() + 1);
                        for (var e : b.entrySet()) e.setValue(e.getValue() + 1);
                }
                if (!Objects.equals(x, y) || !look(a).equals(look(b)) || !a.equals(b) || a.hashCode() != b.hashCode() || !s.equals(t) || !s.toString().equals(t.toString())) System.out.println("different: " + a + b + s + t);
                hash = hash * 31 + (x + look(a) + s).hashCode();
            }
        }
        System.out.println(hash);

        EnumMap<Key, Integer> map = new EnumMap<>(Map.of(Key.D, 4, Key.B, 2)), copy = map.clone();
        copy.put(Key.J, 10);
        copy.remove(Key.B);
        System.out.println(map + " " + copy + " " + map.get(null) + " " + map.containsKey(null) + " " + new EnumMap<Key, Integer>(copy) + new EnumMap<None, Integer>(None.class));
        try {
            map.put(null, 1);
        } catch (NullPointerException e) {
            System.out.println("no key " + map);
        }
        map.put(Key.C, null);
        System.out.println(map + " " + map.containsKey(Key.C) + " " + map.get(Key.C) + " " + map.remove(Key.C) + map);
        EnumSet<Key> set = EnumSet.range(Key.C, Key.F), other = set.clone();
        other.removeAll(EnumSet.of(Key.C, Key.D));
        set.retainAll(EnumSet.of(Key.C, Key.D, Key.J));
        System.out.println(set + " " + other + " " + EnumSet.complementOf(other) + " " + EnumSet.copyOf(List.of(Key.J, Key.A)) + set.containsAll(other) + EnumSet.allOf(None.class));
    }
}
