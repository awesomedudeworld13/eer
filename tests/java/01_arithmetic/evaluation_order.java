// style: class
// Operands are evaluated strictly from left to right. C leaves the order open.
public class EvaluationOrder {
    static StringBuilder log = new StringBuilder();

    static int f(String name, int value) {
        log.append(name).append(' ');
        return value;
    }

    static boolean t(String name, boolean value) {
        log.append(name).append(' ');
        return value;
    }

    static int[] array(String name, int[] a) {
        log.append(name).append(' ');
        return a;
    }

    static void show(String label, int value) {
        System.out.println(label + ": " + value + "   [" + log.toString().trim() + "]");
        log.setLength(0);
    }

    static int three(int a, int b, int c) {
        return a * 100 + b * 10 + c;
    }

    static int counter = 0;

    static int next() {
        return ++counter;
    }

    static int bump(int by) {
        counter += by;
        return counter;
    }

    public static void main(String[] args) {
        show("a + b * c", f("a", 1) + f("b", 2) * f("c", 3));
        show("a * b + c", f("a", 1) * f("b", 2) + f("c", 3));
        show("a - (b - c)", f("a", 1) - (f("b", 2) - f("c", 3)));
        show("a << b + c", f("a", 1) << f("b", 2) + f("c", 3));
        show("three(a, b, c)", three(f("a", 1), f("b", 2), f("c", 3)));
        show("nested calls", three(f("a", 1), three(f("b", 0), f("c", 0), f("d", 2)), f("e", 3)));
        show("a < b ? c : d", f("a", 1) < f("b", 2) ? f("c", 3) : f("d", 4));
        show("a > b ? c : d", f("a", 1) > f("b", 2) ? f("c", 3) : f("d", 4));

        int[] cells = {10, 20, 30, 40};
        array("array", cells)[f("index", 2)] = f("value", 7);
        show("array[index] = value", cells[2]);
        array("array", cells)[f("index", 1)] += f("value", 5);
        show("array[index] += value", cells[1]);
        int[] fresh = {f("x", 1), f("y", 2), f("z", 3)};
        show("{x, y, z}", fresh[0] + fresh[1] + fresh[2]);
        int[][] grid = new int[f("rows", 2)][f("columns", 3)];
        show("new int[rows][columns]", grid.length * 10 + grid[0].length);

        boolean r = t("a", false) && t("b", true) || t("c", true) && t("d", true);
        show("a && b || c && d", r ? 1 : 0);
        r = t("a", true) || t("b", true);
        show("a || b", r ? 1 : 0);
        r = t("a", true) | t("b", true) & t("c", false);
        show("a | b & c", r ? 1 : 0);
        r = !t("a", true) && t("b", true);
        show("!a && b", r ? 1 : 0);
        r = false;
        r &= t("a", true);
        r |= t("b", true);
        show("r &= a; r |= b", r ? 1 : 0);

        System.out.println("three(next, next, next) = " + three(next(), next(), next()));
        counter = 1;
        System.out.println("next() - next() = " + (next() - next()));
        counter = 1;
        System.out.println("counter + bump(5) + counter = " + (counter + bump(5) + counter));
        counter = 1;
        System.out.println("bump(5) + counter = " + (bump(5) + counter));
        System.out.println("text: " + next() + " " + next() + " " + counter);

        int i = 5;
        i = i++ + ++i;
        System.out.println("i = i++ + ++i: " + i);
        i = 5;
        i = i++;
        System.out.println("i = i++: " + i);
        i = 5;
        int j = i++ * 2 + i;
        System.out.println("i++ * 2 + i: " + j + ", i " + i);
        i = 5;
        j = i + (i = 10) + i;
        System.out.println("i + (i = 10) + i: " + j);
        i = 5;
        j = i-- - --i;
        System.out.println("i-- - --i: " + j + ", i " + i);
        i = 2;
        System.out.println("i + i++ + i++ + ++i: " + (i + i++ + i++ + ++i) + ", i " + i);
        i = 3;
        System.out.println("three(i, ++i, i++): " + three(i, ++i, i++) + ", i " + i);

        int[] a = {0, 0, 0, 0, 0};
        i = 0;
        a[i] = i = 2;
        System.out.println("a[i] = i = 2: " + a[0] + " " + a[2] + ", i " + i);
        i = 0;
        a[i++] = a[i] + 10;
        System.out.println("a[i++] = a[i] + 10: " + a[0] + ", i " + i);
        i = 1;
        a[i++] = i++;
        System.out.println("a[i++] = i++: " + a[1] + ", i " + i);
        i = 1;
        a[i] = i++ + i++;
        System.out.println("a[i] = i++ + i++: " + a[1] + " " + a[3]);
        i = 0;
        a[i = 4] += i;
        System.out.println("a[i = 4] += i: " + a[4]);
        a[0] = 1;
        a[a[0]] = a[0] = 3;
        System.out.println("a[a[0]] = a[0] = 3: " + a[0] + " " + a[1]);

        int x = 1;
        x += x++ + ++x;
        System.out.println("x += x++ + ++x: " + x);
        int y = 10;
        y = y-- - (y -= 3) * (y = 2);
        System.out.println("y = y-- - (y -= 3) * (y = 2): " + y);
        int k = 1;
        int m = (k = 2) * k + (k = 3) * k;
        System.out.println("(k = 2) * k + (k = 3) * k: " + m);
        long shifted = 1L << (k = 4) | k;
        System.out.println("1L << (k = 4) | k: " + shifted);

        // A null or an index out of range is noticed only after the right side ran.
        int[] none = null;
        try {
            none[f("index", 0)] = f("value", 1);
        } catch (NullPointerException e) {
            show("null array", -1);
        }
        try {
            cells[f("index", 9)] = f("value", 1);
        } catch (ArrayIndexOutOfBoundsException e) {
            show("index out of range", -1);
        }
        // A compound assignment reads the old value first, so the right side never runs.
        try {
            cells[f("index", 9)] += f("value", 1);
        } catch (ArrayIndexOutOfBoundsException e) {
            show("compound, index out of range", -1);
        }
        try {
            System.out.println(f("a", 1) / f("zero", 0) + f("never", 1));
        } catch (ArithmeticException e) {
            show("division by zero", -1);
        }
        String missing = null;
        try {
            missing.substring(f("argument", 1));
        } catch (NullPointerException e) {
            show("null receiver", -1);
        }
    }
}
