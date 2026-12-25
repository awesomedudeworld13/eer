// style: top-level
import java.util.*;

record Range(int low, int high) {
    // The compact form: it checks or changes the parameters, then the fields are set.
    Range {
        if (low > high) {
            int t = low;
            low = high;
            high = t;
        }
    }

    Range(int single) { this(single, single); }

    Range() { this(0, 100); }

    static Range parse(String s) {
        String[] parts = s.split("-");
        int first = Integer.parseInt(parts[0]);
        return parts.length == 1 ? new Range(first) : new Range(first, Integer.parseInt(parts[1]));
    }

    int length() { return high - low; }

    boolean contains(int x) { return x >= low && x <= high; }

    Optional<Range> overlap(Range o) {
        int from = Math.max(low, o.low);
        int to = Math.min(high, o.high);
        return from > to ? Optional.empty() : Optional.of(new Range(from, to));
    }
}

record Person(String name, int age) {
    private static int rejected = 0;

    Person {
        name = name.trim();
        if (age < 0) {
            rejected++;
            throw new IllegalArgumentException("negative age " + age);
        }
    }

    Person birthday() { return new Person(name, age + 1); }

    Person withName(String newName) { return new Person(newName, age); }

    static int rejected() { return rejected; }
}

record Temperature(double celsius) {
    static final double ZERO = -273.15;

    // The long form sets the fields itself.
    Temperature(double celsius) {
        this.celsius = Math.max(celsius, ZERO);
    }

    static Temperature fahrenheit(double f) { return new Temperature((f - 32) * 5 / 9); }

    double kelvin() { return celsius - ZERO; }
}

record Playlist(String title, List<String> songs) {
    Playlist {
        songs = List.copyOf(songs);
    }

    Playlist(String title, String... songs) { this(title, Arrays.asList(songs)); }

    Playlist plus(String song) {
        List<String> more = new ArrayList<>(songs);
        more.add(song);
        return new Playlist(title, more);
    }
}

interface Shape {
    double area();

    default String describe() { return this + " has area " + area(); }
}

record Square(double side) implements Shape {
    public double area() { return side * side; }
}

record Rectangle(double width, double height) implements Shape {
    Rectangle(Square s) { this(s.side(), s.side()); }

    public double area() { return width * height; }

    Rectangle scaled(double by) { return new Rectangle(width * by, height * by); }
}

record Pair<A, B>(A first, B second) {
    static <T> Pair<T, T> twin(T t) { return new Pair<>(t, t); }

    Pair<B, A> swap() { return new Pair<>(second, first); }
}

record Node(int value, Node next) {
    Node(int value) { this(value, null); }

    int sum() { return value + (next == null ? 0 : next.sum()); }
}

void main() {
    System.out.println(new Range(5, 1) + " " + new Range(7) + " " + new Range() + " " + Range.parse("8-3") + " "
        + Range.parse("4"));
    Range r = new Range(10, 20);
    System.out.println(r.length() + " " + r.contains(10) + " " + r.contains(21) + " " + r.overlap(new Range(15, 40)).get() + " "
        + r.overlap(new Range(30, 40)).isPresent());
    System.out.println(new Range(1, 2).equals(new Range(2, 1)));

    Person p = new Person("  Ann ", 41);
    System.out.println(p + " " + p.birthday() + " " + p.withName("Eve") + " " + p.name().length());
    for (int age : new int[] {3, -1, -7}) {
        try {
            System.out.println(new Person("x", age));
        } catch (IllegalArgumentException e) {
            System.out.println("rejected: " + e.getMessage());
        }
    }
    System.out.println("rejected " + Person.rejected());

    System.out.println(new Temperature(-500) + " " + new Temperature(20).kelvin() + " " + Temperature.fahrenheit(212).celsius());

    List<String> source = new ArrayList<>(List.of("one"));
    Playlist list = new Playlist("mine", source);
    source.add("two");
    System.out.println(list + " " + list.plus("three") + " " + new Playlist("varargs", "a", "b") + " " + new Playlist("none"));
    try {
        list.songs().add("four");
    } catch (UnsupportedOperationException e) {
        System.out.println("the list is fixed");
    }

    Shape[] shapes = {new Square(3), new Rectangle(2, 4.5), new Rectangle(new Square(1.5)).scaled(2)};
    for (Shape s : shapes) System.out.println(s.describe());

    Pair<String, Integer> pair = new Pair<>("a", 1);
    System.out.println(pair.swap() + " " + Pair.twin('z') + " " + pair.swap().swap().equals(pair));
    Node chain = new Node(1, new Node(2, new Node(3)));
    System.out.println(chain + " " + chain.sum());
}
