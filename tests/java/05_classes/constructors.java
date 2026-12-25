// style: class
public class Constructors {
    static class Plain {
        int number;
        double fraction;
        char letter;
        boolean flag;
        String text;
        int[] array;
    }

    static class Point {
        final int x;
        final int y;
        static int made = 0;

        Point() {
            this(0, 0);
            System.out.println("Point()");
        }

        Point(int both) {
            this(both, both);
            System.out.println("Point(int)");
        }

        Point(int x, int y) {
            this.x = x;
            this.y = y;
            made++;
            System.out.println("Point(int, int) " + x + " " + y);
        }

        Point(Point other) {
            this(other.x, other.y);
            System.out.println("Point(Point)");
        }

        String show() { return "(" + x + ", " + y + ")"; }
    }

    static class Forgetful {
        int size = 3;
        int width;

        Forgetful(int size, int w) {
            size = size; // assigns the parameter to itself
            width = w;
        }
    }

    static class Range {
        final int low;
        final int high;
        final int length;

        Range(int a, int b) {
            if (a <= b) {
                low = a;
                high = b;
            } else {
                low = b;
                high = a;
            }
            length = high - low;
        }
    }

    static class Temperature {
        private final double kelvin;

        private Temperature(double kelvin) { this.kelvin = kelvin; }

        static Temperature ofKelvin(double k) { return new Temperature(k); }

        static Temperature ofCelsius(double c) { return new Temperature(c + 273.15); }

        double celsius() { return kelvin - 273.15; }
    }

    static class Base {
        String origin;

        Base() { origin = "Base()"; }

        Base(String origin) { this.origin = "Base(" + origin + ")"; }
    }

    // Without an explicit super(...) the parent's constructor without parameters runs.
    static class Quiet extends Base { }

    static class Silent extends Base {
        Silent(int unused) { origin += " then Silent"; }
    }

    static class Loud extends Base {
        final int volume;

        Loud(int volume) {
            super("loud " + volume * 2);
            this.volume = volume;
        }

        Loud() { this(11); }
    }

    static class Table {
        final int[][] cells;
        final String title;

        Table(String title, int size) {
            this.title = title.toUpperCase();
            cells = new int[size][size];
            for (int r = 0; r < size; r++) for (int c = 0; c < size; c++) cells[r][c] = r * size + c;
        }

        Table(int size) { this("table of " + size, size); }

        int sum() {
            int sum = 0;
            for (int[] row : cells) for (int c : row) sum += c;
            return sum;
        }
    }

    static int step = 0;

    static int next(String name) {
        step++;
        System.out.print(name + step + " ");
        return step;
    }

    public static void main(String[] args) {
        Plain p = new Plain();
        System.out.println(p.number + " " + p.fraction + " " + (int) p.letter + " " + p.flag + " " + p.text + " "
            + (p.array == null));
        p.number = 5;
        p.text = "set";
        System.out.println(p.number + p.text + new Plain().number + new Plain().text);

        Point a = new Point();
        Point b = new Point(7);
        Point c = new Point(b);
        System.out.println(a.show() + b.show() + c.show() + " made " + Point.made + ", same " + (b == c));

        Forgetful f = new Forgetful(10, 20);
        System.out.println("size " + f.size + ", width " + f.width);
        Range r = new Range(9, 4);
        System.out.println(r.low + ".." + r.high + " length " + r.length);
        System.out.println(Temperature.ofCelsius(20).kelvin + " " + Temperature.ofKelvin(300).celsius());

        System.out.println(new Quiet().origin);
        System.out.println(new Silent(1).origin);
        System.out.println(new Loud(3).origin + " " + new Loud().volume);
        Table t = new Table(4);
        System.out.println(t.title + " " + t.sum() + " " + new Table("small", 1).sum());

        // Arguments are evaluated from left to right before the constructor runs.
        Point ordered = new Point(next("x"), next("y") * 10);
        System.out.println(ordered.show());
        System.out.println("used directly " + new Point(1, 2).show().length());
        new Point(3);
    }
}
