// style: class
import java.util.*;
import java.util.function.*;
import java.util.stream.*;

public class Main {
    sealed interface Expr permits Num, Add, Mul, Neg {} record Num(double v) implements Expr {} record Add(Expr l, Expr r) implements Expr {} record Mul(Expr l, Expr r) implements Expr {} record Neg(Expr e) implements Expr {}
    static double eval(Expr e) { return switch (e) { case Num(double v) -> v; case Add(Expr l, Expr r) -> eval(l) + eval(r); case Mul(var l, var r) -> eval(l) * eval(r); case Neg(Expr x) -> -eval(x); }; }
    static class Node<T extends Comparable<T>> implements Iterable<T> { T val; Node<T> left, right; Node(T v) { val = v; } void add(T v) { if (v.compareTo(val) < 0) { if (left == null) left = new Node<>(v); else left.add(v); } else if (right == null) right = new Node<>(v); else right.add(v); }
        public Iterator<T> iterator() { Deque<Node<T>> st = new ArrayDeque<>(); for (Node<T> n = this; n != null; n = n.left) st.push(n); return new Iterator<T>() { public boolean hasNext() { return !st.isEmpty(); } public T next() { Node<T> n = st.pop(); for (Node<T> c = n.right; c != null; c = c.left) st.push(c); return n.val; } }; } }
    record Person(String name, int age, String city) {}
    static class LRU<K, V> extends LinkedHashMap<K, V> { final int cap; LRU(int cap) { super(16, 0.75f, true); this.cap = cap; } @Override protected boolean removeEldestEntry(Map.Entry<K, V> e) { return size() > cap; } }
    static abstract class Animal implements Comparable<Animal> { private static int made; protected final int id = ++made; abstract String sound(); public int compareTo(Animal o) { return Integer.compare(o.id, id); } @Override public String toString() { return sound() + id; } @Override public boolean equals(Object o) { return o instanceof Animal a && a.sound().equals(sound()); } @Override public int hashCode() { return sound().hashCode(); } }
    static class Dog extends Animal { String sound() { return "woof"; } } static class Cat extends Animal { String sound() { return "meow"; } }
    static long fibm(int n, Map<Integer, Long> memo) { if (n < 2) return n; Long c = memo.get(n); if (c != null) return c; long r = fibm(n - 1, memo) + fibm(n - 2, memo); memo.put(n, r); return r; }
    static <T, R> List<R> map(List<? extends T> in, Function<? super T, ? extends R> f) { List<R> out = new ArrayList<>(); for (T t : in) out.add(f.apply(t)); return out; }
    static class MyEx extends Exception { final int code; MyEx(String m, int code, Throwable cause) { super(m, cause); this.code = code; } }
    static void thrower(int n) throws MyEx { try { if (n == 0) throw new java.io.IOException("io"); Object o = "s"; Integer i = (Integer) o; } catch (java.io.IOException | ClassCastException e) { throw new MyEx("wrapped " + e.getClass().getSimpleName(), n, e); } }
    public static void main(String[] args) {
        System.out.println(eval(new Add(new Num(2), new Mul(new Num(3), new Neg(new Num(4))))));
        System.out.println(new Add(new Num(1), new Num(2)));
        Node<Integer> t = new Node<>(5);
        for (int v : new int[] {3, 8, 1, 4, 9, 7}) t.add(v);
        for (int v : t) System.out.print(v + " ");
        System.out.println();
        List<Person> ps = List.of(new Person("Ann", 30, "Rome"), new Person("Bob", 25, "Oslo"), new Person("Cid", 35, "Rome"), new Person("Dee", 25, "Oslo"), new Person("Eve", 41, "Bonn"));
        System.out.println(ps.stream().collect(Collectors.groupingBy(Person::city, TreeMap::new, Collectors.averagingInt(Person::age))).toString());
        System.out.println(ps.stream().sorted(Comparator.comparingInt(Person::age).thenComparing(Person::name, Comparator.reverseOrder())).map(Person::name).collect(Collectors.joining(",", "<", ">")));
        System.out.println(ps.stream().collect(Collectors.partitioningBy(p -> p.age() > 28, Collectors.mapping(Person::name, Collectors.toList()))));
        System.out.println(ps.stream().mapToInt(Person::age).summaryStatistics());
        System.out.println("" + ps.stream().collect(Collectors.toMap(Person::city, Person::age, Integer::sum, LinkedHashMap::new)));
        System.out.println("" + ps.stream().max(Comparator.comparing(Person::age)).map(Person::name).orElse("none"));
        System.out.println("" + IntStream.rangeClosed(1, 5).boxed().flatMap(i -> Stream.of(i, i * i)).filter(i -> i % 2 == 1).distinct().toList());
        System.out.println("" + Stream.iterate(1, x -> x < 100, x -> x * 3).reduce(0, Integer::sum));
        System.out.println("" + Arrays.stream("the quick brown the lazy the".split(" ")).collect(Collectors.groupingBy(Function.identity(), TreeMap::new, Collectors.counting())));
        System.out.println("" + "mississippi".chars().mapToObj(c -> (char) c).collect(Collectors.groupingBy(c -> c, LinkedHashMap::new, Collectors.counting())));
        System.out.println("" + Stream.of("a", "b", "c").collect(Collectors.collectingAndThen(Collectors.toList(), l -> { Collections.reverse(l); return l; })));
        System.out.println(DoubleStream.of(1, 2, 3).map(Math::sqrt).sum());
        System.out.println(IntStream.range(0, 20).skip(3).limit(5).peek(x -> {}).mapToObj(Integer::toString).collect(Collectors.joining("|")));
        System.out.println(Stream.of(5, 3, 8).sorted(Collections.reverseOrder()).toList());
        System.out.println(Stream.of(1, 2, 3, 4).takeWhile(x -> x < 3).anyMatch(x -> x == 2));
        LRU<String, Integer> lru = new LRU<>(2);
        lru.put("a", 1);
        lru.put("b", 2);
        lru.get("a");
        lru.put("c", 3);
        System.out.println(lru);
        List<Animal> zoo = new ArrayList<>(List.of(new Dog(), new Cat(), new Dog()));
        Collections.sort(zoo);
        System.out.println(zoo + " " + new HashSet<>(zoo).size() + " " + zoo.indexOf(new Cat()) + " " + zoo.contains(new Dog()));
        zoo.removeIf(a -> a instanceof Dog);
        System.out.println(zoo);
        System.out.println(fibm(80, new HashMap<>()));
        System.out.println(map(List.of(1, 2, 3), x -> "n" + x));
        for (int i = 0; i < 2; i++) try { thrower(i);
        } catch (MyEx e) { System.out.println(e.getMessage() + e.code + (e.getCause() != null) + e);
        }
        Map<String, Integer> m = new TreeMap<>();
        for (String w : "b a c a b a".split(" ")) m.merge(w, 1, Integer::sum);
        m.computeIfAbsent("z", k -> 26);
        m.computeIfPresent("a", (k, v) -> v > 2 ? null : v);
        m.replaceAll((k, v) -> v * 10);
        m.putIfAbsent("b", 99);
        System.out.println(m + " " + m.getOrDefault("q", -1) + ((TreeMap<String, Integer>) m).firstKey() + ((TreeMap<String, Integer>) m).headMap("c", true) + ((TreeMap<String, Integer>) m).ceilingKey("d") + ((TreeMap<String, Integer>) m).descendingMap());
        PriorityQueue<int[]> pq = new PriorityQueue<>((a, b) -> a[1] != b[1] ? b[1] - a[1] : a[0] - b[0]);
        pq.add(new int[] {1, 5});
        pq.offer(new int[] {2, 9});
        pq.add(new int[] {0, 9});
        StringBuilder sb = new StringBuilder();
        while (!pq.isEmpty()) sb.append(pq.poll()[0]).append(';');
        System.out.println(sb.reverse().insert(2, "<>").deleteCharAt(0).append(1.5f).append('c').append(new char[] {'x', 'y'}).replace(0, 1, "__"));
        sb.setCharAt(0, '!');
        sb.setLength(5);
        System.out.println(sb + "|" + sb.indexOf("_") + sb.length() + sb.charAt(1));
        ListIterator<Integer> li = new ArrayList<>(List.of(1, 2, 3, 4)).listIterator();
        while (li.hasNext()) { int v = li.next();
        if (v == 2) li.remove();
        else if (v == 3) li.add(33);
        else li.set(v * 10);
        } while (li.hasPrevious()) System.out.print(li.previous() + " ");
        System.out.println();
        List<Integer> nums = new ArrayList<>(List.of(1, 2, 3, 4, 5, 6));
        nums.subList(1, 3).clear();
        System.out.println(nums);
        try { for (Integer n : nums) nums.remove(n);
        } catch (ConcurrentModificationException e) { System.out.println("CME " + nums);
        } Integer[] boxed = {3, 1, 2};
        Arrays.sort(boxed, Collections.reverseOrder());
        System.out.println(Arrays.toString(boxed) + Arrays.asList(boxed).indexOf(1));
        int[] prim = {5, 2, 8, 1};
        Arrays.sort(prim, 1, 4);
        System.out.println(Arrays.toString(prim) + Arrays.binarySearch(new int[] {1, 3, 5}, 4) + Arrays.equals(prim, prim.clone()) + Arrays.hashCode(prim) + Arrays.stream(prim).max().getAsInt());
        int[] filled = new int[4];
        Arrays.fill(filled, 7);
        Arrays.setAll(filled, i -> filled[i] * i);
        System.out.println(Arrays.toString(Arrays.copyOfRange(filled, 1, 6)));
        System.out.printf("%5d|%-5d|%05d|%x|%X|%o|%,d|%+d|%8.3f|%-8.2f|%e|%10s|%-10s|%c|%b|%%|%n", 42, 42, 42, 255, 255, 8, 1234567, 5, 3.14159, 2.5, 12345.678, "hi", "hi", 'c', true);
        System.out.println(String.join("-", List.of("a", "b")) + "a,b,,c,,".split(",").length + "  trim ".strip() + "abc".compareTo("abd") + "Hello".chars().sum() + "a-b-c".replace('-', '+') + "x1y22z".replaceAll("[0-9]+", "#") + "abcabc".lastIndexOf("bc") + "AbC".equalsIgnoreCase("aBc") + "abc".contains("bc") + " ".isBlank() + "ab\ncd\n".lines().count() + "%d%%".formatted(5) + "é".length() + "a".repeat(3) + "tEST".substring(1).toLowerCase());
        String tb = """
            Hello \
            World
              "quoted" \t tab
            end""";
        System.out.println(tb);
        Optional<String> op = Optional.of("v");
        System.out.println(op.map(String::toUpperCase).filter(x -> x.startsWith("V")).isPresent() + " " + Optional.empty().or(() -> Optional.of("alt")) + op);
        BitSet bs = new BitSet();
        bs.set(1);
        bs.set(5, 8);
        System.out.println(bs + " " + bs.cardinality() + bs.nextClearBit(5));
        EnumMap<Thread.State, Integer> em = new EnumMap<>(Thread.State.class);
        em.put(Thread.State.NEW, 1);
        System.out.println(em);
        System.out.println(Integer.toBinaryString(10) + Integer.toHexString(-1) + Integer.parseInt("-7f", 16) + Long.MAX_VALUE + Integer.MIN_VALUE + Double.MIN_VALUE + Float.MAX_VALUE + Integer.compare(3, 5) + Character.getNumericValue('7') + Character.isLetter('x') + (int) Character.toUpperCase('q') + Double.compare(0.0, -0.0) + Boolean.parseBoolean("TRUE") + Integer.toString(255, 2) + Long.numberOfTrailingZeros(8) + Integer.highestOneBit(100));
        StringBuilder fizz = new StringBuilder();
        for (int i = 1; i <= 15; i++) fizz.append(i % 15 == 0 ? "FizzBuzz" : i % 5 == 0 ? "Buzz" : i % 3 == 0 ? "Fizz" : i).append(i < 15 ? " " : "");
        System.out.println(fizz);
        try { Object[] os = new String[1];
        int[] neg = new int[-1];
        } catch (NegativeArraySizeException e) { System.out.println(e.getMessage());
        } try { "abc".substring(5);
        } catch (StringIndexOutOfBoundsException e) { System.out.println(e.getMessage());
        } try { new ArrayList<>(List.of(1)).get(3);
        } catch (IndexOutOfBoundsException e) { System.out.println(e.getMessage());
        } try { List.of(1).add(2);
        } catch (UnsupportedOperationException e) { System.out.println("uns " + e.getMessage());
        } try { int[][] g = new int[2][3]; g[1][5]++;
        } catch (ArrayIndexOutOfBoundsException e) { System.out.println(e.getMessage());
        } try { Object o = null;
        o.toString();
        } catch (NullPointerException e) { System.out.println("npe");
        } try { new ArrayDeque<Integer>().pop();
        } catch (NoSuchElementException e) { System.out.println("nse");
        } try { Integer.parseInt("9999999999");
        } catch (NumberFormatException e) { System.out.println(e.getMessage());
        } try { Thread.State.valueOf("X");
        } catch (IllegalArgumentException e) { System.out.println(e.getMessage());
        }
    }
}
