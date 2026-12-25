// style: class
// The messages of the exceptions that the language itself throws, and those of parsing numbers.
public class RuntimeMessages {
    interface Action {
        Object run();
    }

    static void show(String label, Action action) {
        try {
            System.out.println(label + " -> no exception, " + action.run());
        } catch (ArithmeticException e) {
            System.out.println(label + " -> ArithmeticException: " + e.getMessage());
        } catch (ArrayIndexOutOfBoundsException e) {
            System.out.println(label + " -> ArrayIndexOutOfBoundsException: " + e.getMessage());
        } catch (NegativeArraySizeException e) {
            System.out.println(label + " -> NegativeArraySizeException: " + e.getMessage());
        } catch (NumberFormatException e) {
            System.out.println(label + " -> NumberFormatException: " + e.getMessage());
        } catch (ClassCastException e) {
            System.out.println(label + " -> ClassCastException");
        } catch (NullPointerException e) {
            System.out.println(label + " -> NullPointerException");
        }
    }

    static class Node {
        int value = 1;
        Node next;

        int get() { return value; }
    }

    static class Animal { }

    static class Dog extends Animal { }

    public static void main(String[] args) {
        int zero = args.length;
        int[] a = {1, 2, 3};
        int[] empty = {};
        int[][] rows = {{1, 2}, {3}, null};
        double[] decimals = new double[2];
        String[] texts = new String[4];
        int[] noArray = null;
        String noText = null;
        Node node = new Node();
        Object text = "text";
        Animal animal = new Animal();
        Integer noNumber = null;

        show("5 / 0", () -> 5 / zero);
        show("5 % 0", () -> 5 % zero);
        show("5L / 0", () -> 5L / zero);
        show("5L % 0L", () -> 5L % (long) zero);
        show("5.0 / 0", () -> 5.0 / zero);
        show("0.0 % 0", () -> 0.0 % zero);
        show("x /= 0", () -> {
            int x = 7;
            x /= zero;
            return x;
        });
        show("x %= 0", () -> {
            byte x = 7;
            x %= zero;
            return x;
        });

        show("a[3]", () -> a[3]);
        show("a[-1]", () -> a[-1]);
        show("a[100] = 1", () -> a[100] = 1);
        show("a[5]++", () -> a[5]++);
        show("a[4] += 2", () -> a[4] += 2);
        show("empty[0]", () -> empty[0]);
        show("rows[0][2]", () -> rows[0][2]);
        show("rows[1][1]", () -> rows[1][1]);
        show("rows[3][0]", () -> rows[3][0]);
        show("rows[2][0]", () -> rows[2][0]);
        show("decimals[2]", () -> decimals[2]);
        show("texts[4]", () -> texts[4]);
        show("texts[3]", () -> texts[3]);
        show("a[MIN_VALUE]", () -> a[Integer.MIN_VALUE]);
        show("new int[-1]", () -> new int[zero - 1].length);
        show("new int[2][-5]", () -> new int[2][zero - 5].length);
        show("new int[0]", () -> new int[zero].length);

        show("parseInt(abc)", () -> Integer.parseInt("abc"));
        show("parseInt()", () -> Integer.parseInt(""));
        show("parseInt( 7)", () -> Integer.parseInt(" 7"));
        show("parseInt(9999999999)", () -> Integer.parseInt("9999999999"));
        show("parseInt(1.5)", () -> Integer.parseInt("1.5"));
        show("parseInt(-)", () -> Integer.parseInt("-"));
        show("valueOf(1,000)", () -> Integer.valueOf("1,000"));
        show("parseLong(12L)", () -> Long.parseLong("12L"));
        show("parseDouble(abc)", () -> Double.parseDouble("abc"));
        show("parseDouble()", () -> Double.parseDouble(""));
        show("parseDouble(1.2.3)", () -> Double.parseDouble("1.2.3"));

        show("text as Integer", () -> (Integer) text);
        show("animal as Dog", () -> ((Dog) animal) == null);
        show("null as Integer", () -> (Integer) (Object) null);
        show("null array", () -> noArray[0]);
        show("null length", () -> noArray.length);
        show("null assignment", () -> noArray[0] = 1);
        show("null text", () -> noText.length());
        show("null field", () -> node.next.value);
        show("null field assignment", () -> node.next.value = 3);
        show("null method", () -> node.next.get());
        show("null unboxing", () -> noNumber + 1);
        show("null equals", () -> noText.equals("x"));
        show("null in text", () -> noText + 1 + noNumber);
        show("throw null", () -> {
            throw null;
        });
        System.out.println("a is still " + a[0] + a[1] + a[2]);
    }
}
