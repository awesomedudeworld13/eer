// style: class
// The old switch: a case runs on into the next one until a break.
public class SwitchFallthrough {
    static final int LOW = 1;
    static final int HIGH = LOW + 9;

    static String fall(int n) {
        String out = "";
        switch (n) {
            case 1:
                out += "one ";
            case 2:
                out += "two ";
                break;
            case 3:
                out += "three ";
            case 4:
            case 5:
                out += "five ";
            default:
                out += "default ";
        }
        return out + "end";
    }

    // `default` may stand anywhere. It is chosen last, but it falls through like the others.
    static String middle(int n) {
        String out = "";
        switch (n) {
            case 1:
                out += "one ";
                break;
            default:
                out += "default ";
            case 2:
                out += "two ";
            case 3:
                out += "three ";
                break;
            case 4:
                out += "four ";
        }
        return out;
    }

    static int days(int month, int year) {
        switch (month) {
            case 4: case 6: case 9: case 11:
                return 30;
            case 2:
                if (year % 4 == 0 && year % 100 != 0 || year % 400 == 0) return 29;
                return 28;
            default:
                return 31;
        }
    }

    // A variable declared in one case is in scope in the following ones.
    static int shared(int n) {
        switch (n) {
            case 1:
                int x = 10;
                return x;
            case 2:
                x = 20;
                x++;
                return x;
            default: {
                int y = 30;
                return y;
            }
        }
    }

    static String constants(int n) {
        switch (n) {
            case LOW: return "low";
            case HIGH: return "high";
            case HIGH * 2: return "double high";
            case -1: return "minus one";
            case 'A': return "letter A";
            case 0x100: return "256";
            case Integer.MAX_VALUE: return "max";
            case Integer.MIN_VALUE: return "min";
        }
        return "none";
    }

    static int calls = 0;

    static int next() {
        return ++calls;
    }

    public static void main(String[] args) {
        for (int i = 0; i <= 6; i++) System.out.println("fall " + i + ": " + fall(i));
        for (int i = 0; i <= 5; i++) System.out.println("middle " + i + ": " + middle(i));
        System.out.println("days " + days(1, 2023) + " " + days(2, 2023) + " " + days(2, 2024) + " " + days(2, 1900) + " "
            + days(2, 2000) + " " + days(11, 2023));
        System.out.println("shared " + shared(1) + " " + shared(2) + " " + shared(3));
        int[] tries = {1, 10, 20, -1, 65, 256, 2147483647, -2147483648, 0, 2};
        for (int t : tries) System.out.println(t + " is " + constants(t));

        // The subject is evaluated once.
        switch (next()) {
            case 2: System.out.println("two"); break;
            case 3: System.out.println("three"); break;
            case 1: System.out.println("one, calls " + calls); break;
        }
        switch (calls) {
            default:
                System.out.println("only a default");
        }
        switch (calls) { }
        switch (next()) { }
        System.out.println("calls " + calls);

        // Smaller types and boxed values.
        byte b = -5;
        switch (b) {
            case 5: System.out.println("plus five"); break;
            case -5: System.out.println("minus five"); break;
        }
        short s = 300;
        switch (s) {
            case 300: System.out.println("three hundred");
        }
        Integer boxed = 42;
        switch (boxed) {
            case 41: System.out.println("close"); break;
            case 42: System.out.println("boxed answer"); break;
        }

        // A switch in a loop in a switch.
        for (int i = 0; i < 4; i++) {
            switch (i) {
                case 0:
                    continue;
                case 1:
                    for (int j = 0; j < 3; j++) {
                        if (j == 1) break;
                        System.out.print("inner " + j + " ");
                    }
                case 2:
                    switch (i * 10) {
                        case 10:
                            System.out.print("ten ");
                            break;
                        case 20:
                            System.out.print("twenty ");
                    }
                    System.out.print("after inner switch ");
                    break;
                default:
                    System.out.print("default ");
            }
            System.out.println("i = " + i);
        }

        int sum = 0;
        for (int i = 0; i < 100; i++) {
            switch (i % 7) {
                case 0: sum += 1;
                case 1: sum += 10; break;
                case 5: sum += 100; continue;
                case 6: sum -= 1;
            }
            sum += 1000;
        }
        System.out.println("sum " + sum);
    }
}
