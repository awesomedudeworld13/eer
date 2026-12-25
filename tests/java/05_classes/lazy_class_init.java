// style: class
// uses: static initialiser block
// A class is initialised when it is first used, not when the program starts.
public class LazyClassInit {
    static class Unused {
        static {
            System.out.println("[Unused] never");
        }
    }

    static class Constants {
        static final int LIMIT = 10;
        static final String NAME = "constant";
        static final int[] COMPUTED = {1, 2};

        static {
            System.out.println("[Constants]");
        }
    }

    static class ByMethod {
        static {
            System.out.println("[ByMethod]");
        }

        static void call() { System.out.println("call"); }
    }

    static class ByObject {
        static {
            System.out.println("[ByObject]");
        }

        ByObject() { System.out.println("object"); }
    }

    static class Parent {
        static int number = 5;

        static {
            System.out.println("[Parent]");
        }
    }

    static class Child extends Parent {
        static int own = 6;

        static {
            System.out.println("[Child]");
        }
    }

    static class First {
        static int value = 1 + Second.value;

        static {
            System.out.println("[First] " + value);
        }
    }

    static class Second {
        static int value = 10;

        static {
            System.out.println("[Second]");
        }
    }

    static class Holder {
        static {
            System.out.println("[Holder]");
        }

        static final Holder INSTANCE = new Holder();
        final int id = 42;
    }

    static Holder get() { return Holder.INSTANCE; }

    enum Level {
        LOW, HIGH;

        static {
            System.out.println("[Level]");
        }

        Level() { System.out.println("level"); }
    }

    static int argument(String name) {
        System.out.println("argument " + name);
        return 0;
    }

    static class Taker {
        static {
            System.out.println("[Taker]");
        }

        static void take(int x) { System.out.println("take"); }
    }

    public static void main(String[] args) {
        System.out.println("start");
        Unused nothing = null;
        Unused[] array = new Unused[3];
        System.out.println("declared " + (nothing == null) + " " + array.length + " " + (array[0] instanceof Unused));

        // Constants are copied into the code that uses them.
        System.out.println(Constants.LIMIT + " " + Constants.NAME);
        System.out.println("now the array");
        System.out.println(Constants.COMPUTED.length);

        System.out.println("before the method");
        ByMethod.call();
        ByMethod.call();
        System.out.println("before the object");
        new ByObject();
        new ByObject();

        // The field belongs to the parent, so the child stays untouched.
        System.out.println("inherited field");
        System.out.println(Child.number);
        System.out.println("own field");
        System.out.println(Child.own);

        System.out.println("one class needs another");
        System.out.println(First.value);
        System.out.println("holder");
        System.out.println(get().id);
        System.out.println(get().id);
        System.out.println("enum");
        Level level = null;
        System.out.println("still nothing");
        level = Level.HIGH;
        System.out.println(level);
        System.out.println("the arguments come first");
        Taker.take(argument("x"));
        if (args.length > 100) new Unused();
        System.out.println("end");
    }
}
