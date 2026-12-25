// style: top-level
// One catch for several types, and catches from special to general.
import java.util.*;

String run(int kind) {
    int[] two = {10, 20};
    try {
        switch (kind) {
            case 0: return "nothing " + 10 / 5;
            case 1: return "never " + 10 / (kind - 1);
            case 2: return "never " + two[kind];
            case 3: return "never " + Integer.parseInt("three");
            case 4: return "never " + ((Object) "text" instanceof Integer i ? i : (Integer) (Object) "text");
            case 5: return "never " + new ArrayList<Integer>().iterator().next();
            case 6: throw new UnsupportedOperationException("six");
            case 7: throw new Error("seven");
            case 8: throw new AssertionError("eight");
            case 9: throw new CloneNotSupportedException("nine");
            default: return "never " + ((String) null).length();
        }
    } catch (ArithmeticException | ArrayIndexOutOfBoundsException e) {
        return "math or index: " + e.getMessage();
    } catch (NumberFormatException | ClassCastException e) {
        return "format or cast " + (e instanceof NumberFormatException);
    } catch (IllegalArgumentException e) {
        return "never, number formats came first";
    } catch (NoSuchElementException | UnsupportedOperationException | NullPointerException e) {
        return "element, operation or null: " + (e instanceof NullPointerException ? "null" : e.getMessage());
    } catch (AssertionError e) {
        return "assertion: " + e.getMessage();
    } catch (Error e) {
        return "error: " + e.getMessage();
    } catch (Exception e) {
        return "exception: " + e.getMessage();
    }
}

class First extends RuntimeException {
    First(String m) { super(m); }
}

class Second extends RuntimeException {
    Second(String m) { super(m); }
}

class SecondChild extends Second {
    SecondChild(String m) { super(m + "!"); }
}

void throwing(int n) {
    if (n % 4 == 0) throw new First("first " + n);
    if (n % 4 == 1) throw new Second("second " + n);
    if (n % 4 == 2) throw new SecondChild("child " + n);
}

void passOn(int n) {
    try {
        throwing(n);
    } catch (First | Second e) {
        System.out.print("(passing on) ");
        throw e;
    }
}

int classify(Runnable r) {
    try {
        r.run();
        return 0;
    } catch (ArithmeticException e) {
        return 1;
    } catch (RuntimeException e) {
        return 2;
    } catch (Throwable t) {
        return 3;
    }
}

void main() {
    for (int kind = 0; kind <= 10; kind++) System.out.println(kind + ": " + run(kind));

    for (int n = 0; n < 4; n++) {
        try {
            passOn(n);
            System.out.println("fine " + n);
        } catch (First e) {
            System.out.println("First: " + e.getMessage());
        } catch (SecondChild e) {
            System.out.println("SecondChild: " + e.getMessage());
        } catch (Second e) {
            System.out.println("Second: " + e.getMessage());
        }
    }

    System.out.println(classify(() -> { }) + " " + classify(() -> System.out.print(1 / (int) 0.5))
        + " " + classify(() -> { throw new First("x"); }) + " " + classify(() -> { throw new Error("y"); }));

    int[] counts = new int[3];
    String[] numbers = {"1", "x", "0", "7", null, "2"};
    int total = 0;
    for (String s : numbers) {
        try {
            total += 100 / Integer.parseInt(s);
            counts[0]++;
        } catch (NumberFormatException | ArithmeticException e) {
            counts[1]++;
        } finally {
            counts[2]++;
        }
    }
    System.out.println("total " + total + ", good " + counts[0] + ", bad " + counts[1] + ", all " + counts[2]);
}
