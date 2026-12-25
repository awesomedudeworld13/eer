// style: class
// The order in which try, catch and finally run.
public class FinallyOrder {
    static StringBuilder log = new StringBuilder();

    static void step(String s) { log.append(s).append(' '); }

    static void show(String label) {
        System.out.println(label + ": " + log.toString().trim());
        log.setLength(0);
    }

    static void risky(int kind) {
        try {
            step("try");
            if (kind == 1) throw new IllegalArgumentException("argument");
            if (kind == 2) throw new IllegalStateException("state");
            if (kind == 3) throw new RuntimeException("other");
            step("done");
        } catch (IllegalArgumentException e) {
            step("caught-" + e.getMessage());
        } catch (IllegalStateException e) {
            step("caught-" + e.getMessage());
        } finally {
            step("finally");
        }
        step("after");
    }

    public static void main(String[] args) {
        for (int kind = 0; kind < 4; kind++) {
            try {
                risky(kind);
            } catch (RuntimeException e) {
                step("outside-" + e.getMessage());
            }
            show("risky " + kind);
        }

        try {
            step("a");
        } finally {
            step("b");
        }
        show("no catch");

        try {
            try {
                step("inner");
                throw new RuntimeException("first");
            } finally {
                step("inner-finally");
            }
        } catch (RuntimeException e) {
            step("outer-" + e.getMessage());
        } finally {
            step("outer-finally");
        }
        show("nested");

        // An exception from finally replaces the one that is under way.
        try {
            try {
                throw new RuntimeException("original");
            } finally {
                step("finally");
                throw new IllegalStateException("replacement");
            }
        } catch (RuntimeException e) {
            step(e.getMessage() + "-" + (e instanceof IllegalStateException) + "-" + e.getSuppressed().length);
        }
        show("thrown in finally");

        // An exception from a catch block is not caught by its neighbours.
        try {
            try {
                throw new IllegalArgumentException("one");
            } catch (IllegalArgumentException e) {
                step("catch-" + e.getMessage());
                throw new IllegalStateException("two");
            } catch (IllegalStateException e) {
                step("never");
            } finally {
                step("finally");
            }
        } catch (IllegalStateException e) {
            step("outer-" + e.getMessage());
        }
        show("thrown in catch");

        for (int i = 0; i < 5; i++) {
            try {
                if (i == 1) continue;
                if (i == 3) break;
                step("body" + i);
            } finally {
                step("finally" + i);
            }
            step("end" + i);
        }
        show("loop");

        int x = 0;
        while (true) {
            try {
                try {
                    x++;
                    if (x < 3) continue;
                    break;
                } finally {
                    step("inner" + x);
                }
            } finally {
                step("outer" + x);
            }
        }
        show("while with two finallys");

        outer:
        for (int i = 0; i < 3; i++) {
            try {
                for (int j = 0; j < 3; j++) {
                    try {
                        if (j == 1) continue outer;
                        if (i == 2) break outer;
                        step(i + "" + j);
                    } finally {
                        step("f" + j);
                    }
                }
            } finally {
                step("F" + i);
            }
        }
        show("labels");

        int[] a = {1, 2, 3};
        int sum = 0;
        for (int i = 0; i < 6; i++) {
            try {
                sum += a[i];
                sum += 10 / (i - 1);
            } catch (ArrayIndexOutOfBoundsException e) {
                sum += 1000;
            } catch (ArithmeticException e) {
                sum += 100;
            } finally {
                sum++;
            }
        }
        System.out.println("sum " + sum);

        try {
            step("one");
            try {
                step("two");
            } finally {
                try {
                    throw new RuntimeException();
                } catch (RuntimeException e) {
                    step("handled-inside-finally");
                } finally {
                    step("finally-in-finally");
                }
                step("rest-of-finally");
            }
        } finally {
            step("last");
        }
        show("try inside finally");
    }
}
