// style: top-level
// Exceptions leaving several calls at once. What was not finished stays undone.
import java.util.*;

int depth = 0;
List<String> log = new ArrayList<>();

void dive(int level, int limit) {
    depth++;
    try {
        if (level == limit) throw new IllegalStateException("limit " + limit);
        dive(level + 1, limit);
        log.add("never");
    } finally {
        depth--;
        log.add("up" + level);
    }
}

int trace(String name, int value) {
    log.add(name);
    if (value < 0) throw new IllegalArgumentException(name);
    return value;
}

int add(int a, int b, int c) {
    log.add("add");
    return a + b + c;
}

String showLog() {
    String result = String.join(" ", log);
    log.clear();
    return result;
}

class Search {
    static class Found extends RuntimeException {
        final int row;
        final int column;

        Found(int row, int column) {
            this.row = row;
            this.column = column;
        }
    }

    static void visit(int[][] grid, int r, int c, int wanted) {
        if (r == grid.length) return;
        if (c == grid[r].length) {
            visit(grid, r + 1, 0, wanted);
            return;
        }
        if (grid[r][c] == wanted) throw new Found(r, c);
        visit(grid, r, c + 1, wanted);
    }

    static String find(int[][] grid, int wanted) {
        try {
            visit(grid, 0, 0, wanted);
            return "not found";
        } catch (Found f) {
            return f.row + "," + f.column;
        }
    }
}

int partial(int[] values, int[] target) {
    int done = 0;
    try {
        for (int v : values) {
            target[done] = 12 / v;
            done++;
        }
    } catch (ArithmeticException e) {
        done = -done;
    }
    return done;
}

int recursiveSum(Object o) {
    if (o instanceof Integer i) return i;
    if (o instanceof Object[] parts) {
        int sum = 0;
        for (Object p : parts) sum += recursiveSum(p);
        return sum;
    }
    throw new IllegalArgumentException("unexpected " + o);
}

void main() {
    try {
        dive(0, 4);
    } catch (IllegalStateException e) {
        System.out.println(e.getMessage() + ", depth " + depth + ": " + showLog());
    }

    // Arguments after the failing one are not evaluated, and the method is not called.
    try {
        add(trace("a", 1), trace("b", -1), trace("c", 1));
    } catch (IllegalArgumentException e) {
        System.out.println("failed at " + e.getMessage() + ": " + showLog());
    }
    System.out.println(add(trace("a", 1), trace("b", 2), trace("c", 3)) + ": " + showLog());

    int x = 10;
    try {
        x = trace("value", -5);
    } catch (IllegalArgumentException e) {
        System.out.println("x is still " + x);
    }
    int[] a = {1, 2, 3};
    int i = 0;
    try {
        a[i++] = trace("element", -1);
    } catch (IllegalArgumentException e) {
        System.out.println("array " + Arrays.toString(a) + ", i " + i);
    }
    try {
        a[i++] += 10 / (i - 2);
    } catch (ArithmeticException e) {
        System.out.println("array " + Arrays.toString(a) + ", i " + i);
    }
    log.clear();
    String text = "start";
    try {
        text += "-" + trace("piece", 1) + trace("bad", -1);
    } catch (IllegalArgumentException e) {
        System.out.println("text " + text + ": " + showLog());
    }

    int[][] grid = {{1, 2, 3}, {4, 5, 6}, {7, 8, 9}};
    System.out.println(Search.find(grid, 6) + " " + Search.find(grid, 10) + " " + Search.find(grid, 1));

    int[] target = new int[4];
    System.out.println(partial(new int[] {1, 2, 0, 4}, target) + " " + Arrays.toString(target));
    System.out.println(partial(new int[] {3, 4}, target) + " " + Arrays.toString(target));

    Object[] nested = {1, new Object[] {2, 3, new Object[] {4}}, 5};
    System.out.println("sum " + recursiveSum(nested));
    try {
        recursiveSum(new Object[] {1, new Object[] {2, "x"}});
    } catch (IllegalArgumentException e) {
        System.out.println(e.getMessage());
    }

    int caught = 0;
    for (int n = 0; n < 2000; n++) {
        try {
            dive(n % 5, 5);
        } catch (IllegalStateException e) {
            caught++;
        }
    }
    System.out.println("caught " + caught + ", depth " + depth + ", log " + log.size());
    while (true) {
        try {
            if (caught % 7 == 0) break;
            caught += trace("loop", caught % 2 == 0 ? 1 : -1);
        } catch (IllegalArgumentException e) {
            caught += 4;
        }
    }
    System.out.println("ended with " + caught);
}
