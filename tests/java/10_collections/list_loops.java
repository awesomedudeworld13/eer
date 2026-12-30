// style: class
import java.util.*;

// Loops read a plain ArrayList directly. That must not show.
public class list_loops {
    static class Loud extends ArrayList<Integer> {
        public Integer get(int i) { return -super.get(i); }
        public int size() { return super.size(); }
    }
    static int total(Iterable<Integer> all) { int s = 0; for (int x : all) s = s * 3 + x; return s; }
    static String texts(Collection<? extends Object> all) { String s = ""; for (Object x : all) s += x + ";"; return s; }

    static void attempt(String name, Runnable work) {
        try { work.run(); System.out.println(name + " ok"); }
        catch (RuntimeException e) { System.out.println(name + " " + e.getClass().getSimpleName()); }
    }

    public static void main(String[] args) {
        List<Integer> list = new ArrayList<>(List.of(3, 1, 2));
        Loud loud = new Loud();
        loud.addAll(list);
        System.out.println(total(list) + " " + total(List.of(3, 1, 2)) + " " + total(Arrays.asList(3, 1, 2)) + " " + total(new LinkedList<>(list))
            + " " + total(new ArrayDeque<>(list)) + " " + total(new TreeSet<>(list)) + " " + total(list.subList(1, 3)) + " " + total(loud)
            + " " + total(Collections.unmodifiableList(list)) + " " + total(new ArrayList<>()) + " " + total(() -> list.iterator()));
        System.out.println(texts(list) + texts(Set.of("a")) + texts(new ArrayList<>(Arrays.asList("x", null))));

        // Changes while the loop runs. Removing the second last item goes unnoticed, as in Java.
        attempt("add", () -> { List<Integer> a = new ArrayList<>(list); for (int x : a) if (x == 3) a.add(9); });
        attempt("add last", () -> { List<Integer> a = new ArrayList<>(list); for (int x : a) if (x == 2) a.add(9); });
        attempt("remove first", () -> { List<Integer> a = new ArrayList<>(list); for (Integer x : a) if (x == 3) a.remove(x); });
        attempt("remove second last", () -> { List<Integer> a = new ArrayList<>(list); for (Integer x : a) if (x == 1) a.remove(x); });
        attempt("remove last", () -> { List<Integer> a = new ArrayList<>(list); for (Integer x : a) if (x == 2) a.remove(x); });
        attempt("clear and break", () -> { List<Integer> a = new ArrayList<>(list); for (int x : a) { a.clear(); break; } });
        attempt("set", () -> { List<Integer> a = new ArrayList<>(list); for (int x : a) a.set(2, 7); System.out.println(a); });
        attempt("null list", () -> { List<Integer> a = null; for (int x : a) System.out.println(x); });
        attempt("null item", () -> { for (int x : Arrays.asList(1, null)) System.out.println(x); });

        // Loops in loops over the same list, jumps, and another list in the same variable.
        List<Integer> now = list;
        int n = 0;
        outer:
        for (int a : now) {
            now = List.of(5, 6);
            for (int b : list) {
                if (b == 1) continue;
                if (a == 2) break outer;
                n = n * 10 + a + b;
            }
        }
        System.out.println(n + " " + now);
        List<Runnable> later = new ArrayList<>();
        for (int x : list) later.add(() -> System.out.print(x + " "));
        for (Runnable r : later) r.run();
        System.out.println();
        for (Iterator<Integer> it = list.iterator(); it.hasNext(); ) if (it.next() == 1) it.remove();
        System.out.println(list);
    }
}
