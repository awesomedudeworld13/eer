// style: class
import java.util.*;

public class EqualsHashcodeTostring {
    static class Point {
        final int x;
        final int y;

        Point(int x, int y) {
            this.x = x;
            this.y = y;
        }

        @Override
        public boolean equals(Object o) {
            if (this == o) return true;
            if (!(o instanceof Point)) return false;
            Point p = (Point) o;
            return x == p.x && y == p.y;
        }

        @Override
        public int hashCode() { return 31 * x + y; }

        @Override
        public String toString() { return "(" + x + "," + y + ")"; }
    }

    static class NamedPoint extends Point {
        final String name;

        NamedPoint(String name, int x, int y) {
            super(x, y);
            this.name = name;
        }

        @Override
        public boolean equals(Object o) {
            return o instanceof NamedPoint n && super.equals(o) && Objects.equals(name, n.name);
        }

        @Override
        public int hashCode() { return Objects.hash(name, super.hashCode()); }

        @Override
        public String toString() { return name + super.toString(); }
    }

    static class Plain {
        final int value;

        Plain(int value) { this.value = value; }
    }

    // All objects land in the same bucket, so equals has to tell them apart.
    static class Colliding {
        final String text;
        static int comparisons = 0;

        Colliding(String text) { this.text = text; }

        @Override
        public boolean equals(Object o) {
            comparisons++;
            return o instanceof Colliding c && text.equals(c.text);
        }

        @Override
        public int hashCode() { return 1; }
    }

    static class IgnoringCase {
        final String word;

        IgnoringCase(String word) { this.word = word; }

        @Override
        public boolean equals(Object o) { return o instanceof IgnoringCase i && word.equalsIgnoreCase(i.word); }

        @Override
        public int hashCode() { return word.toLowerCase().hashCode(); }

        @Override
        public String toString() { return word; }
    }

    public static void main(String[] args) {
        Point a = new Point(1, 2);
        Point b = new Point(1, 2);
        Point c = new Point(2, 1);
        Object o = b;
        System.out.println(a.equals(b) + " " + a.equals(c) + " " + a.equals(o) + " " + o.equals(a) + " " + (a == b) + " "
            + (b == o));
        System.out.println(a.equals(null) + " " + a.equals("(1,2)") + " " + Objects.equals(a, b) + " " + Objects.equals(null, a));
        System.out.println(a.hashCode() + " " + b.hashCode() + " " + c.hashCode() + " " + o.hashCode() + " "
            + Objects.hashCode(null));
        System.out.println(a + " " + b + " " + o + " " + a.toString().length() + " " + String.valueOf(c));

        NamedPoint n = new NamedPoint("P", 1, 2);
        System.out.println(n + " " + a.equals(n) + " " + n.equals(a) + " " + n.equals(new NamedPoint("P", 1, 2)) + " "
            + n.equals(new NamedPoint(null, 1, 2)));
        System.out.println(n.hashCode() + " " + new NamedPoint(null, 0, 0).hashCode());

        // Without equals, every object is only equal to itself.
        Plain p = new Plain(1);
        Plain q = new Plain(1);
        System.out.println(p.equals(q) + " " + p.equals(p));

        List<Point> list = new ArrayList<>(List.of(a, c, n));
        System.out.println(list + " " + list.contains(new Point(2, 1)) + " " + list.indexOf(new Point(1, 2)) + " "
            + list.contains(new Point(9, 9)));
        System.out.println(list.remove(new Point(1, 2)) + " " + list);

        Set<Point> set = new HashSet<>();
        System.out.println(set.add(a) + " " + set.add(b) + " " + set.add(c) + " " + set.size() + " "
            + set.contains(new Point(2, 1)));
        Map<Point, String> map = new HashMap<>();
        map.put(a, "first");
        map.put(b, "second");
        System.out.println(map.size() + " " + map.get(new Point(1, 2)) + " " + map.get(c));

        Set<Plain> plain = new HashSet<>();
        plain.add(p);
        plain.add(q);
        plain.add(p);
        System.out.println("plain " + plain.size() + " " + plain.contains(p) + " " + plain.contains(new Plain(1)));

        Set<Colliding> colliding = new HashSet<>();
        for (String s : "a b c a b d a".split(" ")) colliding.add(new Colliding(s));
        System.out.println("colliding " + colliding.size() + " " + colliding.contains(new Colliding("c")) + " "
            + colliding.contains(new Colliding("e")) + " " + (Colliding.comparisons > 0));

        Set<IgnoringCase> words = new LinkedHashSet<>();
        for (String s : "The cat THE Dog dog".split(" ")) words.add(new IgnoringCase(s));
        System.out.println(words);

        System.out.println(Objects.hash(1, 2, 3) + " " + Objects.hash() + " " + Objects.hash("a", null, 2.5) + " "
            + Arrays.hashCode(new int[] {1, 2, 3}));
        System.out.println(List.of(1, 2, 3).hashCode() + " " + "ab".hashCode() + " " + Integer.valueOf(7).hashCode() + " "
            + Boolean.TRUE.hashCode() + " " + Character.valueOf('a').hashCode() + " " + Long.valueOf(1L << 33).hashCode());
        System.out.println(Objects.toString(null) + " " + Objects.toString(null, "nothing") + " " + Objects.toString(a, "x") + " "
            + Objects.requireNonNullElse(null, "default"));
        Object[] things = {a, "text", 5, null, n};
        StringBuilder sb = new StringBuilder();
        for (Object t : things) sb.append(t).append(';');
        System.out.println(sb);
    }
}
