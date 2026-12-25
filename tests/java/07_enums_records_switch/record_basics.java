// style: class
import java.util.*;

public class RecordBasics {
    record Point(int x, int y) { }

    record Line(Point from, Point to) { }

    record Mixed(byte b, short s, char c, int i, long l, float f, double d, boolean z, String t, Object o) { }

    record Empty() { }

    record Name(String first, String last) {
        static int made = 0;

        Name {
            made++;
        }

        String full() { return first + " " + last; }

        // toString, equals and hashCode still use the field itself.
        @Override
        public String last() { return last == null ? "?" : last.toUpperCase(); }
    }

    record Fraction(int top, int bottom) implements Comparable<Fraction> {
        static final Fraction ONE = new Fraction(1, 1);

        Fraction plus(Fraction o) { return new Fraction(top * o.bottom + o.top * bottom, bottom * o.bottom); }

        double value() { return (double) top / bottom; }

        @Override
        public int compareTo(Fraction o) { return Integer.compare(top * o.bottom, o.top * bottom); }

        @Override
        public String toString() { return top + "/" + bottom; }
    }

    record Real(double value) { }

    record Tag(String text) {
        @Override
        public boolean equals(Object o) { return o instanceof Tag t && text.equalsIgnoreCase(t.text); }

        @Override
        public int hashCode() { return text.toLowerCase().hashCode(); }
    }

    record Box<T>(T content) { }

    record Team(String name, List<String> members) { }

    public static void main(String[] args) {
        Point p = new Point(3, -4);
        System.out.println(p + " " + p.x() + " " + p.y() + " " + p.x + " " + (p.x() + p.y()));
        System.out.println(p.equals(new Point(3, -4)) + " " + p.equals(new Point(-4, 3)) + " " + (p == new Point(3, -4)) + " "
            + p.equals(null) + " " + p.equals("Point[x=3, y=-4]") + " " + (p.hashCode() == new Point(3, -4).hashCode()));
        Line line = new Line(p, new Point(0, 0));
        System.out.println(line + " " + line.from().x() + " " + line.equals(new Line(new Point(3, -4), new Point(0, 0))));
        System.out.println(new Mixed((byte) 1, (short) 2, 'c', 4, 5L, 6.5f, 7.0, true, "text", null));
        System.out.println(new Empty() + " " + new Empty().equals(new Empty()));

        Name name = new Name("Ada", "Lovelace");
        System.out.println(name + " " + name.last() + " " + name.full());
        System.out.println(new Name(null, null) + " " + new Name("x", null).last() + " "
            + new Name(null, "a").equals(new Name(null, "a")) + " " + new Name("a", "b").equals(new Name("a", "B"))
            + " made " + Name.made);

        List<Fraction> fractions = new ArrayList<>();
        for (int i = 1; i <= 4; i++) fractions.add(new Fraction(i, 5 - i));
        fractions.add(new Fraction(2, 5));
        Collections.sort(fractions);
        System.out.println(fractions + " " + new Fraction(1, 2).plus(new Fraction(1, 3)) + " " + Fraction.ONE.value());

        // Fields of type double are compared like Double.equals does it.
        System.out.println(new Real(Double.NaN).equals(new Real(Double.NaN)) + " " + new Real(0.0).equals(new Real(-0.0)) + " "
            + new Real(0.1 + 0.2).equals(new Real(0.3)) + " " + new Real(1) + " " + new Real(-0.0));
        System.out.println(new Tag("ABC").equals(new Tag("abc")) + " " + new Tag("abc") + " "
            + new HashSet<>(List.of(new Tag("x"), new Tag("y"))).contains(new Tag("X")));

        Map<Point, String> map = new HashMap<>();
        map.put(new Point(1, 1), "one");
        map.put(new Point(1, 1), "again");
        map.put(new Point(2, 2), "two");
        System.out.println(map.size() + " " + map.get(new Point(1, 1)) + " " + map.get(new Point(9, 9)));
        Set<Line> lines = new HashSet<>();
        for (int i = 0; i < 10; i++) lines.add(new Line(new Point(i % 3, 0), new Point(0, i % 2)));
        System.out.println("lines " + lines.size());

        Box<Integer> number = new Box<>(5);
        Box<Box<String>> nested = new Box<>(new Box<>("deep"));
        System.out.println(number + " " + (number.content() + 1) + " " + nested + " " + nested.content().content().length());
        Team team = new Team("A", new ArrayList<>(List.of("x")));
        team.members().add("y");
        System.out.println(team + " " + team.equals(new Team("A", List.of("x", "y"))));
        Object o = p;
        System.out.println((o instanceof Record) + " " + (o instanceof Point q ? q.x() : 0) + " "
            + (o instanceof Point(int x, int y) ? x * y : 0));
    }
}
