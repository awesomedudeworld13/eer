// style: class
import java.util.*;
import java.util.function.*;

// Lambdas keep the variables around them alive.
public class CapturedVariables {
    private int field = 1;
    private static int shared = 100;

    Supplier<Integer> fieldReader() { return () -> field; }

    Runnable fieldChanger(int by) { return () -> field += by; }

    static IntSupplier counter(int start) {
        int[] n = {start};
        return () -> n[0]++;
    }

    record Account(IntConsumer deposit, IntPredicate withdraw, IntSupplier balance) { }

    // Three lambdas sharing one hidden variable
    static Account open(int amount) {
        int[] money = {amount};
        return new Account(x -> money[0] += x, x -> {
            if (x > money[0]) return false;
            money[0] -= x;
            return true;
        }, () -> money[0]);
    }

    static void build(int depth, List<IntSupplier> out) {
        if (depth == 0) return;
        int local = depth * 10;
        build(depth - 1, out);
        out.add(() -> local + depth);
    }

    static String all(List<Supplier<String>> list) {
        StringBuilder sb = new StringBuilder();
        for (Supplier<String> s : list) sb.append(s.get()).append(' ');
        return sb.toString().trim();
    }

    static Supplier<String> manyTypes(byte b, short s, char c, int i, long l, float f, double d, boolean z, String t, int[] a) {
        return () -> b + " " + s + " " + c + " " + i + " " + l + " " + f + " " + d + " " + z + " " + t + " " + a.length;
    }

    static Supplier<String> choose(Object o) {
        if (o instanceof String s && !s.isEmpty()) return () -> "text of " + s.length();
        return switch (o) {
            case Integer i when i > 0 -> () -> "positive " + i;
            case Integer i -> () -> "other " + i;
            default -> () -> "unknown";
        };
    }

    public static void main(String[] args) {
        // A for-each variable is new in every round, a counter has to be copied.
        List<Supplier<String>> list = new ArrayList<>();
        for (String s : new String[] {"a", "b", "c"}) list.add(() -> s + s);
        for (int i = 0; i < 3; i++) {
            int copy = i * i;
            list.add(() -> "n" + copy);
        }
        int j = 0;
        while (j < 2) {
            final int now = j++;
            list.add(() -> "w" + now);
        }
        System.out.println(all(list));

        // Fields are read when the lambda runs.
        CapturedVariables object = new CapturedVariables();
        Supplier<Integer> reader = object.fieldReader();
        object.field = 5;
        object.fieldChanger(3).run();
        CapturedVariables other = new CapturedVariables();
        other.fieldChanger(1000).run();
        System.out.println(reader.get() + " " + object.field + " " + other.field);
        IntSupplier readShared = () -> shared;
        shared++;
        System.out.println(readShared.getAsInt());

        IntSupplier first = counter(0);
        IntSupplier second = counter(100);
        System.out.println(first.getAsInt() + " " + first.getAsInt() + " " + second.getAsInt() + " " + first.getAsInt() + " "
            + second.getAsInt());
        Account account = open(50);
        account.deposit().accept(25);
        System.out.println(account.withdraw().test(100) + " " + account.withdraw().test(60) + " " + account.balance().getAsInt());

        // The reference is captured, so changes to the object are visible.
        int[] a = {1, 2, 3};
        StringBuilder sb = new StringBuilder("x");
        IntSupplier sum = () -> a[0] + a[1] + a[2];
        Supplier<String> text = () -> sb.toString() + a.length;
        a[1] = 50;
        sb.append("yz");
        System.out.println(sum.getAsInt() + " " + text.get());

        // Assigned once, but not in its declaration
        int size;
        if (a.length > 2) size = 10;
        else size = 20;
        IntUnaryOperator grow = x -> x * size;
        System.out.println(grow.applyAsInt(4));

        List<IntSupplier> nested = new ArrayList<>();
        build(4, nested);
        for (IntSupplier s : nested) System.out.print(s.getAsInt() + " ");
        System.out.println();
        System.out.println(manyTypes((byte) -1, (short) 300, 'c', 1 << 30, 1L << 50, 0.5f, -2.25, true, null, a).get());
        System.out.println(choose("four").get() + ", " + choose(5).get() + ", " + choose(-5).get() + ", " + choose(1.5).get());

        // Lambdas inside lambdas
        String outer = "o";
        Function<String, Supplier<String>> maker = middle -> {
            String own = middle + outer;
            return () -> {
                Supplier<String> inner = () -> own + middle + outer;
                return inner.get() + "!";
            };
        };
        System.out.println(maker.apply("m").get() + " " + maker.apply("").get());
        Runnable[] actions = new Runnable[3];
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < 3; i++) {
            int id = i;
            actions[i] = () -> {
                out.append(id);
                if (id > 0) actions[id - 1].run();
            };
        }
        for (Runnable r : actions) r.run();
        System.out.println(out);

        // Many lambdas that outlive the calls that made them
        List<IntSupplier> many = new ArrayList<>();
        for (int i = 0; i < 20000; i++) {
            int[] block = new int[20];
            block[i % 20] = i;
            int position = i;
            many.add(() -> block[position % 20] - position + 1);
        }
        int total = 0;
        for (IntSupplier s : many) total += s.getAsInt();
        System.out.println("total " + total);

        try {
            Integer.parseInt("?");
        } catch (NumberFormatException e) {
            Supplier<String> message = () -> e.getMessage().toUpperCase();
            System.out.println(message.get());
        }
        for (int[] row : new int[][] {{1, 2}, {3}}) {
            IntSupplier last = () -> row[row.length - 1];
            row[row.length - 1] *= 7;
            System.out.print(last.getAsInt() + " ");
        }
        System.out.println();
    }
}
