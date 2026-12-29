// style: class
import java.util.*;

public class cloneable {
    static abstract class Shape implements Cloneable {
        protected String name;
        protected double[] at = {0, 0};
        Shape(String name) { this.name = name; init(); }
        void init() {}
        abstract double area();
        @Override public Shape clone() {
            try {
                Shape copy = (Shape) super.clone();
                copy.at = at.clone();
                return copy;
            } catch (CloneNotSupportedException e) {
                throw new AssertionError(e);
            }
        }
        @Override public String toString() { return name + Arrays.toString(at) + String.format("%.2f", area()); }
    }
    static class Circle extends Shape {
        double r;
        Circle(double r) { super("circle"); this.r = r; }
        double area() { return Math.PI * r * r; }
    }
    static class Group extends Shape {
        List<Shape> parts = new ArrayList<>();
        Group(Shape... all) { super("group"); parts.addAll(Arrays.asList(all)); }
        double area() { double sum = 0; for (Shape s : parts) sum += s.area(); return sum; }
        @Override public Group clone() {
            Group copy = (Group) super.clone();
            copy.parts = new ArrayList<>();
            for (Shape s : parts) copy.parts.add(s.clone());
            return copy;
        }
    }
    static class Board implements Cloneable {
        int[][] cells = {{1, 2}, {3, 4}};
        int moves;
        public Object clone() throws CloneNotSupportedException {
            Board b = (Board) super.clone();
            b.cells = new int[cells.length][];
            for (int i = 0; i < cells.length; i++) b.cells[i] = cells[i].clone();
            return b;
        }
    }
    static class Secret {
        Object tryIt() throws CloneNotSupportedException { return super.clone(); }
    }

    public static void main(String[] args) throws Exception {
        Shape[] prototypes = {new Circle(1), new Group(new Circle(2), new Circle(3))};
        for (Shape p : prototypes) {
            Shape copy = p.clone();
            copy.name += "2";
            copy.at[1] = 5;
            if (copy instanceof Circle c) c.r = 10;
            if (copy instanceof Group g) ((Circle) g.parts.get(0)).r = 1;
            System.out.println(p + " " + copy + " " + copy.getClass().getSimpleName() + " " + (p == copy));
        }
        Board board = new Board();
        Board next = (Board) board.clone();
        next.cells[0][0] = 9;
        next.moves++;
        System.out.println(Arrays.deepToString(board.cells) + board.moves + Arrays.deepToString(next.cells) + next.moves);
        try {
            new Secret().tryIt();
        } catch (CloneNotSupportedException e) {
            System.out.println("cannot copy it");
        }
        Object o = board;
        System.out.println((o instanceof Cloneable) + " " + ((Object) new Secret() instanceof Cloneable));
    }
}
