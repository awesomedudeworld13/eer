// style: top-level
// Abstract classes: a frame in the parent, the details in the children.

abstract class Shape {
    private final String name;
    private static int made = 0;

    Shape(String name) {
        this.name = name;
        made++;
    }

    abstract double area();

    abstract double perimeter();

    double ratio() { return area() / perimeter(); }

    static int made() { return made; }

    static Shape largest(Shape... shapes) {
        Shape best = null;
        for (Shape s : shapes) if (best == null || s.area() > best.area()) best = s;
        return best;
    }

    @Override
    public String toString() { return String.format("%s(area %.2f, perimeter %.2f)", name, area(), perimeter()); }
}

class Circle extends Shape {
    private final double radius;

    Circle(double radius) {
        super("Circle");
        this.radius = radius;
    }

    @Override
    double area() { return Math.PI * radius * radius; }

    @Override
    double perimeter() { return 2 * Math.PI * radius; }
}

class Rectangle extends Shape {
    protected final double width;
    protected final double height;

    Rectangle(double width, double height) { this("Rectangle", width, height); }

    protected Rectangle(String name, double width, double height) {
        super(name);
        this.width = width;
        this.height = height;
    }

    @Override
    double area() { return width * height; }

    @Override
    double perimeter() { return 2 * (width + height); }
}

class Square extends Rectangle {
    Square(double side) { super("Square", side, side); }

    @Override
    double ratio() { return width / 4; }
}

abstract class Report {
    final String build() {
        StringBuilder sb = new StringBuilder();
        sb.append(header()).append('\n');
        for (int i = 0; i < rows(); i++) sb.append(i + 1).append(". ").append(row(i)).append('\n');
        if (hasFooter()) sb.append(footer()).append('\n');
        return sb.toString();
    }

    protected abstract String header();

    protected abstract int rows();

    protected abstract String row(int i);

    protected boolean hasFooter() { return false; }

    protected String footer() { return "--"; }
}

class ListReport extends Report {
    private final String[] items;

    ListReport(String... items) { this.items = items; }

    protected String header() { return items.length + " items"; }

    protected int rows() { return items.length; }

    protected String row(int i) { return items[i]; }
}

class SquaresReport extends Report {
    protected String header() { return "Squares"; }

    protected int rows() { return 4; }

    protected String row(int i) { return i + "^2 = " + i * i; }

    @Override
    protected boolean hasFooter() { return true; }

    @Override
    protected String footer() { return "end " + super.footer(); }
}

// Abstract classes may leave methods open for later generations, and concrete ones may be abstract again.
abstract class Animal {
    abstract String sound();

    abstract int legs();

    String speak(int times) { return (sound() + " ").repeat(times).trim(); }
}

abstract class FourLegged extends Animal {
    @Override
    int legs() { return 4; }
}

class Cat extends FourLegged {
    @Override
    String sound() { return "meow"; }
}

class Bird extends Animal {
    @Override
    String sound() { return "tweet"; }

    @Override
    int legs() { return 2; }
}

abstract class TalkingBird extends Bird {
    @Override
    abstract String sound();
}

class Parrot extends TalkingBird {
    private final String phrase;

    Parrot(String phrase) { this.phrase = phrase; }

    @Override
    String sound() { return phrase; }
}

void main() {
    Shape[] shapes = {new Circle(1.5), new Rectangle(3, 4), new Square(2)};
    double total = 0;
    for (Shape s : shapes) {
        System.out.println(s);
        System.out.printf("  ratio %.4f%n", s.ratio());
        total += s.area();
    }
    System.out.printf("total %.3f, made %d%n", total, Shape.made());
    System.out.println("largest " + Shape.largest(shapes) + ", of none " + Shape.largest());

    System.out.print(new ListReport("nails", "screws").build());
    System.out.print(new SquaresReport().build());
    Report[] reports = {new ListReport(), new SquaresReport()};
    int lines = 0;
    for (Report r : reports) lines += r.build().split("\n").length;
    System.out.println("lines " + lines);

    Animal[] animals = {new Cat(), new Bird(), new Parrot("hello")};
    int legs = 0;
    for (Animal a : animals) {
        System.out.println(a.speak(2));
        legs += a.legs();
    }
    System.out.println("legs " + legs);
}
