// style: class
// uses: private interface method, anonymous class
public class DefaultMethods {
    interface Walker {
        String name();

        default String move() { return name() + " walks"; }

        default int speed() { return 5; }

        static Walker of(String name) {
            return new Walker() {
                public String name() { return name; }
            };
        }
    }

    interface Swimmer {
        String name();

        default String move() { return name() + " swims"; }

        default int depth() { return 3; }
    }

    static class Dog implements Walker {
        public String name() { return "dog"; }
    }

    static class Horse extends Dog {
        @Override
        public String name() { return "horse"; }

        @Override
        public int speed() { return super.speed() * 8; }
    }

    // Both parents have move(), so the class has to decide.
    static class Duck implements Walker, Swimmer {
        public String name() { return "duck"; }

        public String move() { return Walker.super.move() + " and " + Swimmer.super.move(); }
    }

    // A method of the parent class wins over a default method.
    static class Robot {
        public String move() { return "robot rolls"; }
    }

    static class DogRobot extends Robot implements Walker {
        public String name() { return "dogrobot"; }
    }

    interface Base {
        default String who() { return "Base"; }
    }

    interface Left extends Base {
        default String who() { return "Left"; }
    }

    interface Right extends Base { }

    // The more specific default method wins.
    static class Diamond implements Left, Right { }

    static class Bottom implements Right { }

    interface Chain extends Left {
        default String who() { return "Chain>" + Left.super.who(); }
    }

    static class Last implements Chain {
        public String who() { return "Last>" + Chain.super.who(); }
    }

    interface Logger {
        void write(String line);

        default void info(String text) { write(format("info", text)); }

        default void warn(String text) { write(format("WARN", text)); }

        default void all(String... texts) { for (String t : texts) info(t); }

        private String format(String level, String text) { return bracket(level) + " " + text; }

        private static String bracket(String s) { return "[" + s + "]"; }
    }

    static class Memory implements Logger {
        final StringBuilder lines = new StringBuilder();

        public void write(String line) { lines.append(line).append('|'); }

        @Override
        public void warn(String text) {
            Logger.super.warn(text.toUpperCase());
            info("warned");
        }
    }

    interface Stack2 {
        int size();
        int get(int i);

        default boolean isEmpty() { return size() == 0; }

        default int last() { return get(size() - 1); }

        default int sum() {
            int sum = 0;
            for (int i = 0; i < size(); i++) sum += get(i);
            return sum;
        }
    }

    static class Squares implements Stack2 {
        private final int n;

        Squares(int n) { this.n = n; }

        public int size() { return n; }
        public int get(int i) { return i * i; }
    }

    interface Units {
        int KILO = 1000;
        int MEGA = KILO * KILO;
        String[] NAMES = {"one", "two"};

        static double toKilometres(double metres) { return metres / KILO; }
    }

    static class Trip implements Units {
        int metres(int kilometres) { return kilometres * KILO; }
    }

    public static void main(String[] args) {
        Walker[] walkers = {new Dog(), new Horse(), new Duck(), new DogRobot(), Walker.of("nobody")};
        for (Walker w : walkers) System.out.println(w.move() + " at " + w.speed());
        Swimmer s = new Duck();
        System.out.println(s.move() + " at depth " + s.depth());

        System.out.println(new Diamond().who() + " " + new Bottom().who() + " " + new Last().who());
        Base base = new Diamond();
        System.out.println(base.who());

        Memory memory = new Memory();
        memory.info("start");
        memory.warn("careful");
        memory.all("a", "b");
        System.out.println(memory.lines);
        StringBuilder out = new StringBuilder();
        Logger lambda = line -> out.append('<').append(line).append('>');
        lambda.warn("from a lambda");
        lambda.all("x", "y");
        System.out.println(out);

        Squares squares = new Squares(5);
        System.out.println(squares.isEmpty() + " " + squares.last() + " " + squares.sum() + " " + new Squares(0).isEmpty());
        System.out.println(Units.MEGA + " " + Trip.KILO + " " + new Trip().metres(3) + " " + Units.toKilometres(2500) + " "
            + Units.NAMES[1]);
    }
}
