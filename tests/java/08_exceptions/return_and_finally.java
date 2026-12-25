// style: class
// What a method returns when finally joins in.
public class ReturnAndFinally {
    static int calls = 0;

    // The value is computed before finally runs, so the change comes too late.
    static int saved() {
        int x = 1;
        try {
            return x;
        } finally {
            x = 2;
            calls++;
        }
    }

    // The saved value is a reference, so changes to the object do show.
    static StringBuilder object() {
        StringBuilder sb = new StringBuilder("a");
        try {
            return sb;
        } finally {
            sb.append("b");
            sb = new StringBuilder("lost");
        }
    }

    static int[] array() {
        int[] a = {1};
        try {
            return a;
        } finally {
            a[0] = 9;
        }
    }

    // A return in finally wins over everything.
    static String override(boolean fail) {
        try {
            if (fail) throw new RuntimeException("swallowed");
            return "try";
        } finally {
            return "finally";
        }
    }

    static int overrideInCatch() {
        try {
            throw new RuntimeException();
        } catch (RuntimeException e) {
            return 1;
        } finally {
            return 2;
        }
    }

    static int expression() {
        int i = 5;
        try {
            return i++ + i;
        } finally {
            i = 100;
            calls += i;
        }
    }

    static String catchValue(String s) {
        try {
            return "number " + Integer.parseInt(s);
        } catch (NumberFormatException e) {
            s = "changed";
            return "no number, " + s;
        } finally {
            calls++;
        }
    }

    static int breakDiscards() {
        for (int i = 0; i < 3; i++) {
            try {
                return i;
            } finally {
                if (i < 2) continue;
                break;
            }
        }
        return -1;
    }

    static int nested() {
        try {
            try {
                return 1;
            } finally {
                calls++;
                try {
                    throw new RuntimeException("a");
                } catch (RuntimeException e) {
                    calls++;
                }
            }
        } finally {
            calls++;
        }
    }

    static int inLoop(int limit) {
        int total = 0;
        for (int i = 0; ; i++) {
            try {
                if (i == limit) return total;
                total += i;
            } finally {
                total += 100;
            }
        }
    }

    static boolean condition(int n) {
        try {
            return n / (n - 1) > 1;
        } catch (ArithmeticException e) {
            return false;
        }
    }

    static void nothing(StringBuilder out) {
        try {
            if (out.length() == 0) return;
            out.append("not empty ");
        } finally {
            out.append("finally ");
        }
        out.append("end ");
    }

    static long wide() {
        int x = 7;
        try {
            return x;
        } finally {
            x = -1;
        }
    }

    static int log(String s) {
        System.out.print(s + " ");
        return s.length();
    }

    static int order() {
        try {
            return log("value");
        } finally {
            log("cleanup");
        }
    }

    public static void main(String[] args) {
        System.out.println("saved " + saved() + ", calls " + calls);
        System.out.println("object " + object());
        System.out.println("array " + array()[0]);
        System.out.println("override " + override(false) + " " + override(true) + " " + overrideInCatch());
        System.out.println("expression " + expression() + ", calls " + calls);
        System.out.println(catchValue("12") + ", " + catchValue("x") + ", calls " + calls);
        System.out.println("break discards the return: " + breakDiscards());
        System.out.println("nested " + nested() + ", calls " + calls);
        System.out.println("in loop " + inLoop(4));
        System.out.println("condition " + condition(2) + " " + condition(1) + " " + condition(5));
        StringBuilder out = new StringBuilder();
        nothing(out);
        nothing(out);
        System.out.println(out.toString().trim());
        System.out.println("wide " + wide());
        System.out.println(order());
    }
}
