// Calls abstract methods on a mixed array of shapes: virtual dispatch.

/** Random numbers that are the same in every language. */
class Lcg {
    private long state;

    Lcg(long seed) {
        state = seed;
    }

    /** A number from 0 to bound - 1. */
    int next(int bound) {
        state = state * 6364136223846793005L + 1442695040888963407L;
        return (int) (state >>> 33) % bound;
    }
}

abstract class Shape {
    abstract double area();

    abstract double perimeter();

    abstract void scale(double factor);
}

class Circle extends Shape {
    private double radius;

    Circle(double radius) {
        this.radius = radius;
    }

    @Override
    double area() {
        return Math.PI * radius * radius;
    }

    @Override
    double perimeter() {
        return 2 * Math.PI * radius;
    }

    @Override
    void scale(double factor) {
        radius *= factor;
    }
}

class Square extends Shape {
    private double side;

    Square(double side) {
        this.side = side;
    }

    @Override
    double area() {
        return side * side;
    }

    @Override
    double perimeter() {
        return 4 * side;
    }

    @Override
    void scale(double factor) {
        side *= factor;
    }
}

class Rectangle extends Shape {
    private double width;
    private double height;

    Rectangle(double width, double height) {
        this.width = width;
        this.height = height;
    }

    @Override
    double area() {
        return width * height;
    }

    @Override
    double perimeter() {
        return 2 * (width + height);
    }

    @Override
    void scale(double factor) {
        width *= factor;
        height *= factor;
    }
}

/** A triangle with a right angle between its two legs. */
class Triangle extends Shape {
    private double a;
    private double b;

    Triangle(double a, double b) {
        this.a = a;
        this.b = b;
    }

    @Override
    double area() {
        return a * b / 2;
    }

    @Override
    double perimeter() {
        return a + b + Math.sqrt(a * a + b * b);
    }

    @Override
    void scale(double factor) {
        a *= factor;
        b *= factor;
    }
}

/** A square with a half circle on two opposite sides. */
class Stadium extends Shape {
    private double side;

    Stadium(double side) {
        this.side = side;
    }

    @Override
    double area() {
        return side * side + Math.PI * side * side / 4;
    }

    @Override
    double perimeter() {
        return 2 * side + Math.PI * side;
    }

    @Override
    void scale(double factor) {
        side *= factor;
    }
}

class Main {
    static Shape randomShape(Lcg random) {
        double a = 1 + random.next(1000) / 100.0;
        double b = 1 + random.next(1000) / 100.0;
        switch (random.next(5)) {
            case 0:
                return new Circle(a);
            case 1:
                return new Square(a);
            case 2:
                return new Rectangle(a, b);
            case 3:
                return new Triangle(a, b);
            default:
                return new Stadium(a);
        }
    }

    static double totalArea(Shape[] shapes) {
        double total = 0;
        for (Shape shape : shapes) {
            total += shape.area();
        }
        return total;
    }

    static double totalPerimeter(Shape[] shapes) {
        double total = 0;
        for (Shape shape : shapes) {
            total += shape.perimeter();
        }
        return total;
    }

    static void scaleAll(Shape[] shapes, double factor) {
        for (Shape shape : shapes) {
            shape.scale(factor);
        }
    }

    public static void main(String[] args) {
        int rounds = args.length > 0 ? Integer.parseInt(args[0]) : 15_000;
        Lcg random = new Lcg(1);
        Shape[] shapes = new Shape[2000];
        for (int i = 0; i < shapes.length; i++) {
            shapes[i] = randomShape(random);
        }

        double area = 0;
        double perimeter = 0;
        for (int round = 0; round < rounds; round++) {
            area += totalArea(shapes);
            perimeter += totalPerimeter(shapes);
            scaleAll(shapes, round % 2 == 0 ? 1.25 : 0.8);
        }
        System.out.println("area: " + (long) (area * 1000));
        System.out.println("perimeter: " + (long) (perimeter * 1000));
    }
}
