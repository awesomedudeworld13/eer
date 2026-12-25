// style: class
import java.util.Arrays;

public class ArraysOfObjects {
    interface Shape {
        double area();
    }

    record Square(double side) implements Shape {
        public double area() { return side * side; }
    }

    record Circle(double radius) implements Shape {
        public double area() { return 3 * radius * radius; }
    }

    static class Counter {
        static int made = 0;
        int count;

        Counter() { made++; }

        Counter add() {
            count++;
            return this;
        }
    }

    enum Suit { CLUBS, HEARTS }

    public static void main(String[] args) {
        // Making an array of objects makes no objects.
        Counter[] counters = new Counter[3];
        System.out.println("made " + Counter.made + ", first is null: " + (counters[0] == null));
        for (int i = 0; i < counters.length; i++) counters[i] = new Counter();
        counters[0].add().add();
        counters[1].count = 10;
        counters[2] = counters[1];
        counters[2].count++;
        System.out.println("made " + Counter.made + ", counts " + counters[0].count + " " + counters[1].count + " "
            + counters[2].count);

        Shape[] shapes = {new Square(2), new Circle(1), new Square(0.5)};
        double total = 0;
        for (Shape s : shapes) total += s.area();
        System.out.println("area " + total + ", last " + shapes[2]);
        Arrays.sort(shapes, (a, b) -> Double.compare(a.area(), b.area()));
        System.out.println(Arrays.toString(shapes));
        shapes[0] = null;
        int present = 0;
        for (Shape s : shapes) if (s != null) present++;
        System.out.println("present " + present);

        Object[] mixed = {1, "two", 3.0, 'c', 5L, null, new int[] {1, 2}, Suit.HEARTS, new Square(1)};
        for (Object o : mixed) {
            String kind = "something else";
            if (o == null) kind = "null";
            else if (o instanceof Integer) kind = "Integer";
            else if (o instanceof String s) kind = "String of length " + s.length();
            else if (o instanceof Character) kind = "Character";
            else if (o instanceof Number n) kind = "another number " + n.intValue();
            else if (o instanceof int[] a) kind = "int array of length " + a.length;
            else if (o instanceof Shape s) kind = "shape of area " + s.area();
            System.out.println(kind);
        }

        Integer[] boxed = new Integer[3];
        boxed[1] = 5;
        boxed[1]++;
        boxed[2] = boxed[1] * 2;
        System.out.println(Arrays.toString(boxed) + " " + (boxed[0] == null) + " " + (boxed[1] + boxed[2]));
        try {
            int broken = boxed[0];
            System.out.println("never " + broken);
        } catch (NullPointerException e) {
            System.out.println("null cannot become an int");
        }

        Suit[] suits = {Suit.HEARTS, Suit.CLUBS, null};
        System.out.println(Arrays.toString(suits) + " " + (suits[0] == Suit.HEARTS) + " " + Suit.values().length);
        Suit[] values = Suit.values();
        values[0] = null;
        System.out.println("values() gives a new array: " + Suit.values()[0]);

        StringBuilder[] builders = {new StringBuilder("a"), new StringBuilder("b")};
        for (StringBuilder sb : builders) sb.append("!");
        for (StringBuilder sb : builders) sb = new StringBuilder("lost");
        System.out.println(builders[0] + " " + builders[1]);

        Runnable[] actions = new Runnable[3];
        for (int i = 0; i < actions.length; i++) {
            int n = i;
            actions[i] = () -> System.out.print("action " + n + ". ");
        }
        for (int i = actions.length - 1; i >= 0; i--) actions[i].run();
        System.out.println();
        String[][] seats = new String[2][2];
        seats[0][1] = "Ann";
        seats[1] = new String[] {"Bob"};
        System.out.println(Arrays.deepToString(seats));
    }
}
