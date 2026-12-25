// style: class
// uses: wildcard
import java.util.*;

// Switching on the type of a value, with conditions.
public class PatternSwitch {
    sealed interface Shape permits Circle, Square, Rectangle { }

    record Circle(double radius) implements Shape { }

    record Square(double side) implements Shape { }

    record Rectangle(double width, double height) implements Shape { }

    static class Animal {
        String name() { return "animal"; }
    }

    static class Dog extends Animal {
        @Override
        String name() { return "dog"; }

        int tricks() { return 3; }
    }

    static class Puppy extends Dog {
        @Override
        String name() { return "puppy"; }
    }

    enum Color { RED, GREEN }

    static String describe(Object o) {
        return switch (o) {
            case null -> "null";
            case Integer i when i > 1000 -> "big int " + i;
            case Integer i when i < 0 -> "negative int " + -i;
            case Integer i -> "int " + (i + 1);
            case Long l -> "long " + l;
            case Double d when d.isNaN() -> "not a number";
            case Double d -> String.format("double %.2f", d);
            case Character c -> "char " + (int) c;
            case Boolean b -> b ? "true!" : "false!";
            case String s when s.isEmpty() -> "empty string";
            case String s when s.length() > 5 && s.charAt(0) == 'l' -> "long l-string";
            case String s -> "string " + s.toUpperCase();
            case int[] a when a.length > 0 -> "ints starting with " + a[0];
            case int[] a -> "no ints";
            case Color c when c == Color.RED -> "red color";
            case Color c -> "color " + c.ordinal();
            case List<?> list -> "list of " + list.size();
            case Animal a -> "some " + a.name();
            default -> "something else";
        };
    }

    // No default is needed, because the interface is sealed.
    static double area(Shape s) {
        return switch (s) {
            case Circle c -> 3 * c.radius() * c.radius();
            case Square q -> q.side() * q.side();
            case Rectangle r -> r.width() * r.height();
        };
    }

    static String size(Shape s) {
        return switch (s) {
            case Circle(double r) when r > 10 -> "large circle";
            case Circle(double r) -> "circle " + r;
            case Rectangle(double w, double h) when w == h -> "a square after all";
            case Rectangle(var w, var h) -> "rectangle " + w + " by " + h;
            case Square q -> "square " + q.side();
        };
    }

    static int legs(Animal a) {
        switch (a) {
            case Puppy p -> {
                return p.tricks() + 1;
            }
            case Dog d -> {
                return d.tricks() + 100;
            }
            default -> {
                return -1;
            }
        }
    }

    static String command(String s) {
        return switch (s) {
            case "quit", "exit" -> "bye";
            case String c when c.startsWith("say ") -> c.substring(4);
            case String c when c.contains("?") -> "a question";
            case String c -> "unknown " + c;
        };
    }

    static String nullable(String s) {
        return switch (s) {
            case "a" -> "letter a";
            case null, default -> "null or something else";
        };
    }

    static int guarded = 0;

    static boolean check(int id, boolean result) {
        guarded = guarded * 10 + id;
        return result;
    }

    public static void main(String[] args) {
        Object[] values = {
            null, 5, 5000, -5, 7L, 2.5, Double.NaN, 'A', true, false, "", "short", "lengthy", "different", new int[] {9, 8},
            new int[0], Color.RED, Color.GREEN, List.of(1, 2, 3), new Animal(), new Dog(), new Puppy(), 1.5f
        };
        for (Object v : values) System.out.println(describe(v));

        Shape[] shapes = {new Circle(2), new Circle(11), new Square(3), new Rectangle(2, 5), new Rectangle(4, 4)};
        for (Shape s : shapes) System.out.println(size(s) + ", area " + area(s));
        System.out.println(legs(new Puppy()) + " " + legs(new Dog()) + " " + legs(new Animal()));
        for (String s : new String[] {"quit", "say hello", "why?", "jump"}) System.out.print(command(s) + "; ");
        System.out.println();
        System.out.println(nullable("a") + ", " + nullable("b") + ", " + nullable(null));

        // Guards are tried from top to bottom until one holds.
        Object o = 42;
        String found = switch (o) {
            case Integer i when check(1, i > 100) -> "first";
            case String s when check(2, true) -> "second";
            case Integer i when check(3, i % 2 == 0) -> "third";
            case Integer i when check(4, true) -> "fourth";
            default -> "none";
        };
        System.out.println(found + " guards " + guarded);

        try {
            area(null);
        } catch (NullPointerException e) {
            System.out.println("null without a case for it");
        }
        int sum = 0;
        for (Object v : values) {
            switch (v) {
                case Integer i -> sum += i;
                case Long l -> sum += l.intValue();
                case Number n -> sum += 1;
                case null, default -> { }
            }
        }
        System.out.println("sum " + sum);
    }
}
