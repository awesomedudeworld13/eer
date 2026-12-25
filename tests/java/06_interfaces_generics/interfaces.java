// style: class
import java.util.ArrayList;
import java.util.List;

public class Interfaces {
    interface Named {
        String name();
    }

    interface Priced {
        int TAX = 20;

        int price();
    }

    interface Product extends Named, Priced {
        int stock();
    }

    interface Fragile { }

    static class Glass implements Product, Fragile {
        public String name() { return "glass"; }
        public int price() { return 5; }
        public int stock() { return 100; }
    }

    static class Hammer implements Product {
        private int stock = 3;

        public String name() { return "hammer"; }
        public int price() { return 20; }
        public int stock() { return stock; }

        void sell() { stock--; }
    }

    static class Service implements Named, Priced {
        private final String name;

        Service(String name) { this.name = name; }

        @Override
        public String name() { return name; }

        @Override
        public int price() { return name.length() * 10; }
    }

    // The interface is met by a method that comes from the parent class.
    static class Greeting {
        public String name() { return "hello"; }
    }

    static class NamedGreeting extends Greeting implements Named { }

    static abstract class Partial implements Product {
        public int stock() { return 1; }
    }

    static class Whole extends Partial implements Comparable<Whole> {
        final int weight;

        Whole(int weight) { this.weight = weight; }

        public String name() { return "whole" + weight; }
        public int price() { return weight * 2; }
        public int compareTo(Whole other) { return Integer.compare(weight, other.weight); }
    }

    static int total(Priced... items) {
        int sum = 0;
        for (Priced p : items) sum += p.price() + p.price() * Priced.TAX / 100;
        return sum;
    }

    static String names(List<Named> list) {
        String s = "";
        for (Named n : list) s += n.name() + " ";
        return s.trim();
    }

    interface Shape { double area(); }
    interface Solid { double volume(); }

    static class Cube implements Shape, Solid, Named {
        private final double side;

        Cube(double side) { this.side = side; }

        public double area() { return 6 * side * side; }
        public double volume() { return side * side * side; }
        public String name() { return "cube " + side; }
    }

    static void inspect(Object o) {
        StringBuilder sb = new StringBuilder();
        if (o instanceof Named n) sb.append("named ").append(n.name()).append("; ");
        if (o instanceof Priced p) sb.append("costs ").append(p.price()).append("; ");
        if (o instanceof Fragile) sb.append("fragile; ");
        if (o instanceof Shape s) sb.append("area ").append(s.area()).append("; ");
        if (o instanceof Solid s) sb.append("volume ").append(s.volume()).append("; ");
        if (o instanceof Comparable) sb.append("comparable; ");
        System.out.println(sb.length() == 0 ? "nothing known" : sb.toString().trim());
    }

    public static void main(String[] args) {
        Glass glass = new Glass();
        Hammer hammer = new Hammer();
        Service repair = new Service("repair");
        System.out.println(total() + " " + total(glass) + " " + total(glass, hammer, repair));

        List<Named> named = new ArrayList<>();
        named.add(glass);
        named.add(hammer);
        named.add(repair);
        named.add(new NamedGreeting());
        named.add(new Cube(2));
        System.out.println(names(named));

        Product[] products = {glass, hammer, new Whole(4)};
        hammer.sell();
        for (Product p : products) System.out.print(p.name() + " " + p.price() * p.stock() + ", ");
        System.out.println();

        Object[] things = {glass, hammer, repair, new Cube(1.5), new Whole(7), new Greeting(), new NamedGreeting(), "text"};
        for (Object o : things) inspect(o);

        Named n = hammer;
        Priced p = (Priced) n;
        Product back = (Product) p;
        System.out.println(back.stock() + " " + (n == p) + " " + (back == hammer) + " " + Hammer.TAX + " " + Priced.TAX);
        System.out.println(new Whole(1).compareTo(new Whole(2)) + " " + new Whole(2).compareTo(new Whole(2)));
        try {
            Fragile f = (Fragile) (Object) hammer;
            System.out.println("never " + (f == null));
        } catch (ClassCastException e) {
            System.out.println("a hammer is not fragile");
        }
    }
}
