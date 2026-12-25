// style: class
// `case x ->` never falls through.
public class ArrowSwitch {
    enum Mode { ON, OFF, AUTO }

    static int evaluations = 0;

    static int evaluate(int x) {
        evaluations++;
        return x;
    }

    static String kind(int n) {
        String result;
        switch (n) {
            case 0 -> result = "zero";
            case 1, 3, 5, 7, 9 -> result = "odd digit";
            case 2, 4, 6, 8 -> {
                String half = "half " + n / 2;
                result = "even digit, " + half;
            }
            default -> {
                if (n < 0) {
                    result = "negative";
                    break;
                }
                result = "large";
            }
        }
        return result;
    }

    static void statement(String s) {
        switch (s) {
            case "a", "b" -> System.out.print("early ");
            case "z" -> System.out.print("last ");
            case "" -> { }
            default -> System.out.print("other(" + s + ") ");
        }
    }

    static int loops() {
        int total = 0;
        outer:
        for (int i = 0; i < 10; i++) {
            switch (i % 4) {
                case 0 -> total += 1;
                case 1 -> {
                    if (i > 4) break;
                    total += 10;
                }
                case 2 -> {
                    if (i == 6) break outer;
                    continue;
                }
                case 3 -> total += 100;
            }
            total += 1000;
        }
        return total;
    }

    static String first(int n) {
        switch (n) {
            case 1 -> {
                return "returned from a case";
            }
            case 2 -> throw new IllegalStateException("thrown from a case");
        }
        return "after the switch";
    }

    public static void main(String[] args) {
        for (int n : new int[] {0, 7, 8, 10, -1}) System.out.println(n + ": " + kind(n));
        for (String s : "a b c z".split(" ")) statement(s);
        statement("");
        System.out.println();
        System.out.println("loops " + loops());

        System.out.println(first(1) + ", " + first(3));
        try {
            first(2);
        } catch (IllegalStateException e) {
            System.out.println(e.getMessage());
        }

        for (Mode m : Mode.values()) {
            switch (m) {
                case ON -> System.out.print("light ");
                case OFF -> System.out.print("dark ");
                case AUTO -> {
                    for (int i = 0; i < 2; i++) System.out.print(i == 0 ? "maybe " : "or not ");
                }
            }
        }
        System.out.println();

        // No case matches: nothing happens.
        switch (evaluate(5)) {
            case 1 -> System.out.println("never");
            case 2 -> System.out.println("never");
        }
        switch (evaluate(2)) {
            case 1 -> System.out.println("never");
            case 2 -> System.out.println("once, evaluations " + evaluations);
        }

        char grade = 'B';
        switch (grade) {
            case 'A' -> System.out.println("excellent");
            case 'B', 'C' -> {
                System.out.println("well done");
            }
            default -> System.out.println("hm");
        }
        Integer boxed = 3;
        switch (boxed) {
            case 3 -> System.out.println("boxed three");
            default -> System.out.println("never");
        }
        byte b = 100;
        switch (b) {
            case 100 -> System.out.println("byte hundred");
            case -100 -> System.out.println("never");
        }

        int[] histogram = new int[3];
        for (char c : "Hello World 42!".toCharArray()) {
            switch (c) {
                case 'a', 'e', 'i', 'o', 'u' -> histogram[0]++;
                case ' ', '!' -> histogram[2]++;
                default -> histogram[1]++;
            }
        }
        System.out.println(histogram[0] + " " + histogram[1] + " " + histogram[2]);

        // Each case has a scope of its own.
        for (int i = 0; i < 2; i++) {
            switch (i) {
                case 0 -> {
                    int x = 1;
                    System.out.print("x " + x + " ");
                }
                default -> {
                    String x = "two";
                    System.out.println("x " + x);
                }
            }
        }
    }
}
