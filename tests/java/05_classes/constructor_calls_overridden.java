// style: class
// A method called from the parent's constructor runs before the child's fields have their values.
public class ConstructorCallsOverridden {
    static class Base {
        protected String trace = "";

        Base() {
            trace += "Base[";
            init();
            trace += "]";
        }

        void init() { trace += "base init"; }
    }

    static class Child extends Base {
        int number = 5;
        String text = "text";
        boolean flag = true;
        int[] array = {1, 2, 3};
        int untouched;
        final int constant = 9;
        final String constantText = "fixed";
        final int computed = Integer.parseInt("8");

        Child() {
            trace += " Child[" + state() + "]";
        }

        @Override
        void init() {
            trace += "child init " + state();
            number = 77;
            untouched = 88;
        }

        // The two constants are filled in by the compiler, so they are never seen empty.
        String state() {
            return number + "," + text + "," + flag + "," + (array == null ? "no array" : "" + array.length) + "," + untouched
                + "," + constant + "," + constantText + "," + computed;
        }
    }

    static class Grandchild extends Child {
        int depth = 3;

        Grandchild() {
            super();
            trace += " Grandchild[" + depth + "]";
        }

        @Override
        void init() {
            trace += "grandchild init " + depth + " ";
            super.init();
        }
    }

    static abstract class Shape {
        final double area;

        Shape() { area = compute(); }

        abstract double compute();
    }

    static class Square extends Shape {
        final double side;

        Square(double side) { this.side = side; }

        @Override
        double compute() { return side * side; }
    }

    static class LazySquare extends Square {
        LazySquare(double side) { super(side); }

        double realArea() { return compute(); }
    }

    static class Registry {
        static String log = "";

        Registry() { register(this); }

        static void register(Registry r) { log += r.name() + ";"; }

        String name() { return "registry"; }
    }

    static class Named extends Registry {
        private final String name;

        Named(String name) {
            super();
            this.name = name;
            register(this);
        }

        @Override
        String name() { return name; }
    }

    static class Node {
        Node next;
        final int id;
        static int made = 0;

        Node(int id) {
            this.id = id;
            made++;
            if (id > 0) next = new Node(id - 1);
        }

        int length() { return next == null ? 1 : 1 + next.length(); }
    }

    public static void main(String[] args) {
        System.out.println(new Base().trace);
        Child child = new Child();
        System.out.println(child.trace);
        System.out.println("now " + child.state());
        System.out.println(new Grandchild().trace);

        LazySquare square = new LazySquare(3);
        System.out.println("area " + square.area + ", real area " + square.realArea());

        new Registry();
        new Named("x");
        System.out.println(Registry.log);

        Node node = new Node(4);
        System.out.println("nodes " + Node.made + ", length " + node.length() + ", ids " + node.id + node.next.id);
    }
}
