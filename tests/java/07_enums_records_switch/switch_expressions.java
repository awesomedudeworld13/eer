// style: top-level
// A switch that has a value.

enum Shape { CIRCLE, SQUARE, TRIANGLE }

int corners(Shape s) {
    return switch (s) {
        case CIRCLE -> 0;
        case SQUARE -> 4;
        case TRIANGLE -> 3;
    };
}

int daysIn(int month, boolean leap) {
    return switch (month) {
        case 4, 6, 9, 11 -> 30;
        case 2 -> leap ? 29 : 28;
        default -> {
            if (month < 1 || month > 12) throw new IllegalArgumentException("month " + month);
            yield 31;
        }
    };
}

String oldStyle(int n) {
    return switch (n) {
        case 1:
            yield "one";
        case 2:
        case 3:
            String s = "two or three";
            yield s + "!";
        default:
            if (n > 100) yield "huge";
            yield "many";
    };
}

int nested(String a, int b) {
    return switch (a) {
        case "x" -> switch (b) {
            case 1 -> 11;
            case 2 -> {
                int sum = 0;
                for (int i = 0; i < 5; i++) {
                    if (i == 3) break;
                    sum += i;
                }
                yield sum;
            }
            default -> 13;
        };
        case "y" -> b * switch (b % 2) {
            case 0 -> 10;
            default -> -10;
        };
        default -> -1;
    };
}

String type(int x) { return "int " + x; }
String type(char x) { return "char " + x; }
String type(double x) { return "double " + x; }
String type(long x) { return "long " + x; }
String type(Object x) { return "object " + x; }

String fizz(int n) {
    return switch (n % 15) {
        case 0 -> "FizzBuzz";
        case 5, 10 -> "Buzz";
        case 3, 6, 9, 12 -> "Fizz";
        default -> String.valueOf(n);
    };
}

int trace = 0;

int step(int x) {
    trace = trace * 10 + x;
    return x;
}

void main() {
    for (Shape s : Shape.values()) System.out.print(s + " " + corners(s) + ", ");
    System.out.println();
    System.out.println(daysIn(1, false) + " " + daysIn(2, true) + " " + daysIn(2, false) + " " + daysIn(11, true));
    try {
        daysIn(13, false);
    } catch (IllegalArgumentException e) {
        System.out.println("wrong " + e.getMessage());
    }
    System.out.println(oldStyle(1) + " " + oldStyle(2) + " " + oldStyle(3) + " " + oldStyle(4) + " " + oldStyle(400));
    System.out.println(nested("x", 1) + " " + nested("x", 2) + " " + nested("x", 3) + " " + nested("y", 4) + " "
        + nested("y", 5) + " " + nested("z", 0));

    // The values share one type, chosen from all the branches.
    for (int n = 0; n < 3; n++) {
        System.out.println(type(switch (n) { case 0 -> 1; case 1 -> 2; default -> 3; }) + ", "
            + type(switch (n) { case 0 -> 1; case 1 -> 2.5; default -> 'a'; }) + ", "
            + type(switch (n) { case 0 -> 'x'; case 1 -> 'y'; default -> 'z'; }) + ", "
            + type(switch (n) { case 0 -> 'x'; case 1 -> 100; default -> 'z'; }) + ", "
            + type(switch (n) { case 0 -> 1; case 1 -> 2L; default -> 3; }) + ", "
            + type(switch (n) { case 0 -> "s"; case 1 -> 2; default -> 'c'; }));
    }
    var fraction = switch (2) { case 1 -> 5; default -> 0.5; };
    System.out.println(fraction * 2);
    double widened = switch (Shape.SQUARE) { case SQUARE -> 7; default -> 0; };
    long big = switch (1) { case 1 -> Integer.MAX_VALUE; default -> 0; };
    System.out.println(widened + " " + (big + 1));

    // Used inside other expressions.
    int x = 3;
    int y = 10 + switch (x) { case 3 -> 5; default -> 0; } * 2;
    System.out.println(y);
    if (switch (x) { case 1 -> false; default -> x > 2; }) System.out.println("condition holds");
    String text = "a" + switch (x) { case 3 -> null; default -> "b"; } + "c";
    System.out.println(text);
    boolean vowel = switch ('e') { case 'a', 'e', 'i', 'o', 'u' -> true; default -> false; };
    System.out.println(vowel + " " + switch ("k") { case "k" -> 1; default -> 2; });
    for (int i = 1; i <= 15; i++) System.out.print(fizz(i) + " ");
    System.out.println();

    // Only the chosen branch runs, in order with what surrounds it.
    int result = step(1) + switch (step(2)) {
        case 1 -> step(8);
        case 2 -> step(3) * step(4);
        default -> step(9);
    } + step(5);
    System.out.println(result + " trace " + trace);
    int[] a = {0, 0, 0};
    int i = 0;
    a[i++] = switch (i) { case 0 -> 100; case 1 -> 200; default -> 300; };
    System.out.println(a[0] + " " + i);

    int total = 0;
    for (String word : "add 5 add 7 double sub 3".split(" ")) {
        total = switch (word) {
            case "add", "sub" -> {
                trace = word.equals("add") ? 1 : -1;
                yield total;
            }
            case "double" -> total * 2;
            default -> total + trace * Integer.parseInt(word);
        };
    }
    System.out.println("total " + total);
}
