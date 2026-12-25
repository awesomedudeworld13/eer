// style: top-level
// Exceptions caught, wrapped, thrown again and carried through several layers.

class ParseProblem extends Exception {
    final int line;

    ParseProblem(String message, int line, Throwable cause) {
        super(message, cause);
        this.line = line;
    }
}

int parse(String s, int line) throws ParseProblem {
    try {
        return Integer.parseInt(s);
    } catch (NumberFormatException e) {
        throw new ParseProblem("cannot read " + s, line, e);
    }
}

int sum(String text) throws ParseProblem {
    int sum = 0;
    int line = 1;
    for (String s : text.split(";")) sum += parse(s, line++);
    return sum;
}

String tryAll(int a, int b, int[] data) {
    String path = "";
    try {
        path += "1";
        try {
            path += "2";
            int q = a / b;
            path += "3";
            path += data[q];
        } catch (ArithmeticException e) {
            path += "A";
            path += data.length;
        } finally {
            path += "F";
        }
        path += "4";
    } catch (NullPointerException e) {
        path += "N";
    } catch (RuntimeException e) {
        path += "R";
    }
    return path;
}

void rethrow(int level) {
    try {
        if (level == 0) throw new IllegalStateException("bottom");
        rethrow(level - 1);
    } catch (IllegalStateException e) {
        System.out.print("level " + level + ", ");
        throw e;
    }
}

int depth(Throwable t) {
    int depth = 0;
    while (t != null) {
        depth++;
        t = t.getCause();
    }
    return depth;
}

RuntimeException wrap(String message, int times) {
    return times == 0 ? new RuntimeException(message) : new RuntimeException(message + times, wrap(message, times - 1));
}

int attempts = 0;

String unreliable(int failures) {
    attempts++;
    if (attempts <= failures) throw new RuntimeException("attempt " + attempts);
    return "worked after " + attempts;
}

String retry(int failures, int maximum) {
    attempts = 0;
    RuntimeException last = null;
    for (int i = 0; i < maximum; i++) {
        try {
            return unreliable(failures);
        } catch (RuntimeException e) {
            last = e;
        }
    }
    throw new IllegalStateException("gave up", last);
}

void main() {
    for (String text : new String[] {"1;2;3", "4;x;6", ""}) {
        try {
            System.out.println("sum " + sum(text));
        } catch (ParseProblem e) {
            System.out.println(e.getMessage() + " in line " + e.line + ", because: " + e.getCause().getMessage());
        }
    }

    int[] data = {7, 8, 9};
    System.out.println(tryAll(4, 2, data) + " " + tryAll(1, 0, data) + " " + tryAll(9, 1, data) + " " + tryAll(1, 1, null) + " "
        + tryAll(1, 0, null));

    try {
        rethrow(3);
    } catch (IllegalStateException e) {
        System.out.println("top: " + e.getMessage());
    }

    RuntimeException wrapped = wrap("w", 3);
    System.out.println(depth(wrapped) + " " + wrapped.getMessage() + " " + wrapped.getCause().getCause().getMessage() + " "
        + (new RuntimeException("alone").getCause() == null));

    System.out.println(retry(2, 5));
    try {
        retry(9, 3);
    } catch (IllegalStateException e) {
        System.out.println(e.getMessage() + " after " + e.getCause().getMessage());
    }

    // The same exception object goes all the way up.
    RuntimeException original = new RuntimeException("same");
    try {
        try {
            try {
                throw original;
            } catch (RuntimeException e) {
                throw e;
            } finally {
                System.out.print("one ");
            }
        } finally {
            System.out.print("two ");
        }
    } catch (RuntimeException e) {
        System.out.println(e == original);
    }

    // Catching by a parent type and looking closer afterwards.
    Object[] inputs = {"12", "abc", null, 5};
    for (Object input : inputs) {
        try {
            String s = (String) input;
            System.out.print(100 / (s.length() - 2) + Integer.parseInt(s) + " ");
        } catch (RuntimeException e) {
            String kind = e instanceof ArithmeticException ? "arithmetic"
                : e instanceof NumberFormatException ? "format"
                : e instanceof IllegalArgumentException ? "argument"
                : e instanceof ClassCastException ? "cast"
                : e instanceof NullPointerException ? "null"
                : "other";
            System.out.print(kind + " ");
        }
    }
    System.out.println();
}
