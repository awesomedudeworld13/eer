// style: class
import java.util.ArrayList;
import java.util.List;

public class StaticMembers {
    static int counter;
    static final double RATE = 1.5;
    static final String PREFIX = "id-";
    static final int[] TABLE = squares(6);
    static final List<String> LOG = new ArrayList<>();

    static int[] squares(int n) {
        int[] result = new int[n];
        for (int i = 0; i < n; i++) result[i] = i * i;
        return result;
    }

    static class Ticket {
        private static int next = 100;
        static int open = 0;
        final int number = next++;

        Ticket() { open++; }

        void close() {
            open--;
            LOG.add("closed " + number);
        }

        static void reset() { next = 1; }
    }

    static class Parent {
        static int shared = 1;
        int own = 1;

        static String who() { return "Parent"; }

        String ask() { return who(); }
    }

    static class Child extends Parent {
        // Hides Parent.who. Static methods are chosen by the declared type.
        static String who() { return "Child"; }

        String askChild() { return who(); }

        void grow() {
            shared++;
            own++;
        }
    }

    static class MathTools {
        static final int LIMIT = 50;
        private static final long[] memo = new long[LIMIT];
        static int computed = 0;

        private MathTools() { }

        static long fib(int n) {
            if (n < 2) return n;
            if (memo[n] != 0) return memo[n];
            computed++;
            return memo[n] = fib(n - 1) + fib(n - 2);
        }

        static int clamp(int x, int low, int high) { return x < low ? low : x > high ? high : x; }
    }

    static class Singleton {
        private static final Singleton INSTANCE = new Singleton();
        private int uses = 0;

        private Singleton() { }

        static Singleton get() { return INSTANCE; }

        int use() { return ++uses; }
    }

    int value = 10;

    static int valueOf(StaticMembers m) { return m.value; }

    int mixed() {
        counter++;
        return counter * value;
    }

    static int calls = 0;

    static int tick() { return ++calls; }

    public static void main(String[] args) {
        System.out.println(counter + " " + RATE + " " + PREFIX + TABLE[5] + " " + StaticMembers.TABLE.length);

        Ticket a = new Ticket();
        Ticket b = new Ticket();
        Ticket c = new Ticket();
        b.close();
        System.out.println(a.number + " " + b.number + " " + c.number + ", open " + Ticket.open + ", log " + LOG);
        Ticket.reset();
        System.out.println("after reset " + new Ticket().number + ", old one still " + a.number);

        Child child = new Child();
        Parent asParent = child;
        child.grow();
        child.grow();
        new Child().grow();
        System.out.println("shared " + Parent.shared + " " + Child.shared + ", own " + child.own + " " + new Child().own);
        Child.shared = 50;
        System.out.println("shared " + Parent.shared);
        System.out.println(Parent.who() + " " + Child.who() + " " + child.ask() + " " + child.askChild() + " " + asParent.ask());

        System.out.println("fib " + MathTools.fib(49) + ", computed " + MathTools.computed);
        System.out.println("fib " + MathTools.fib(30) + ", computed " + MathTools.computed);
        System.out.println("clamp " + MathTools.clamp(99, 0, MathTools.LIMIT) + " " + MathTools.clamp(-1, 0, 10));

        Singleton.get().use();
        Singleton.get().use();
        System.out.println("uses " + Singleton.get().use() + ", same " + (Singleton.get() == Singleton.get()));

        StaticMembers one = new StaticMembers();
        StaticMembers two = new StaticMembers();
        two.value = 20;
        System.out.println(one.mixed() + " " + two.mixed() + " " + one.mixed() + ", counter " + counter + ", " + valueOf(two));
        int[] order = {tick(), tick(), tick()};
        System.out.println(order[0] + "" + order[1] + order[2] + " " + StaticMembers.tick());

        // A local variable hides the static one.
        int counter = 77;
        System.out.println(counter + " " + StaticMembers.counter);
        StaticMembers.counter = counter;
        System.out.println(StaticMembers.counter);
    }
}
