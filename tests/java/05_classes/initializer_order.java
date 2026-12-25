// style: class
// uses: static initialiser block, instance initialiser block
public class InitializerOrder {
    static int step = 0;
    static int first = log("static field of the main class");

    static {
        log("static block of the main class");
    }

    static int log(String what) {
        step++;
        System.out.println(step + ". " + what);
        return step;
    }

    static class Parent {
        static int a = log("Parent static field");
        int b = log("Parent field b");

        static {
            log("Parent static block, a = " + a);
        }

        {
            log("Parent block, b = " + b);
        }

        int c = log("Parent field c");

        Parent() {
            log("Parent constructor, c = " + c);
        }
    }

    static class Child extends Parent {
        static {
            log("Child static block");
        }

        static int d = log("Child static field");
        int e = log("Child field e");

        Child() {
            this("default");
            log("Child()");
        }

        Child(String name) {
            super();
            log("Child(String) " + name + ", e = " + e);
        }

        {
            log("Child block");
        }
    }

    // Initialisers run from top to bottom, so later fields still have their default value.
    static class Early {
        static int before = later();
        static int value = 5;
        static int after = later();
        int x = readY();
        int y = 7;
        int z = readY();

        static int later() { return value * 10; }

        int readY() { return y; }
    }

    static class Overwritten {
        int n = 1;

        {
            n = 2;
        }

        Overwritten() { n++; }

        Overwritten(int n) {
            this();
            this.n += n;
        }
    }

    static class Blocks {
        static final int[] POWERS;
        static final String NAMES;
        final int total;

        static {
            POWERS = new int[8];
            int p = 1;
            for (int i = 0; i < POWERS.length; i++) {
                POWERS[i] = p;
                p *= 3;
            }
            StringBuilder sb = new StringBuilder();
            for (char c = 'a'; c < 'e'; c++) sb.append(c);
            NAMES = sb.toString();
        }

        {
            int sum = 0;
            for (int p : POWERS) sum += p;
            total = sum;
        }
    }

    static class Part {
        Part(String name) { log("part " + name); }
    }

    static class Whole {
        Part left = new Part("left");
        Part right;

        Whole() {
            log("Whole constructor");
            right = new Part("right");
        }

        Part middle = new Part("middle");
    }

    public static void main(String[] args) {
        log("main starts");
        new Child();
        log("second object");
        new Child("again");
        log("only a parent");
        new Parent();
        System.out.println("d = " + Child.d + ", a = " + Parent.a + ", first = " + first);

        System.out.println(Early.before + " " + Early.value + " " + Early.after);
        Early early = new Early();
        System.out.println(early.x + " " + early.y + " " + early.z);
        System.out.println(new Overwritten().n + " " + new Overwritten(10).n);
        System.out.println(Blocks.POWERS[7] + " " + Blocks.NAMES + " " + new Blocks().total);
        new Whole();
    }
}
