// style: class
// Fields, static methods and private methods are not overridden: the declared type decides.
public class Hiding {
    static class Base {
        String name = "base";
        static String kind = "Base kind";
        int size = 1;

        String fromBase() { return name; }

        private String secret() { return "base secret"; }

        String tell() { return secret(); }

        static String label() { return "Base label"; }

        String instanceLabel() { return label(); }
    }

    static class Derived extends Base {
        String name = "derived";
        static String kind = "Derived kind";
        double size = 2.5;

        String fromDerived() { return name; }

        String both() { return name + "/" + super.name + "/" + ((Base) this).name; }

        // Not an override, because the one in Base is private.
        String secret() { return "derived secret"; }

        static String label() { return "Derived label"; }

        void rename(String s) {
            name = s;
            super.name = s.toUpperCase();
        }
    }

    static class Last extends Derived {
        String name = "last";

        String all() { return name + "/" + super.name + "/" + ((Base) this).name; }
    }

    static class Shadow {
        int x = 1;

        int local(int x) {
            int result = x * 100 + this.x;
            {
                int y = 5;
                result += y;
            }
            for (int y = 0; y < 2; y++) result += y;
            return result;
        }

        void set(int x) { this.x = x; }

        void broken(int x) { x = 1000; }
    }

    static String name = "outer";

    static class Nested {
        String name = "nested";

        String show(String name) { return name + "/" + this.name + "/" + Hiding.name; }
    }

    static class Setter {
        protected int value = 1;

        void set(int v) { value = v; }

        int get() { return value; }
    }

    static class HidingSetter extends Setter {
        protected int value = 2;

        int own() { return value; }
    }

    public static void main(String[] args) {
        Derived d = new Derived();
        Base b = d;
        System.out.println(d.name + " " + b.name + " " + ((Base) d).name + " " + ((Derived) b).name);
        System.out.println(d.fromBase() + " " + d.fromDerived() + " " + b.fromBase() + " " + d.both());
        System.out.println(d.size + " " + b.size + " " + (d.size + b.size));
        System.out.println(Base.kind + ", " + Derived.kind);
        System.out.println(d.tell() + ", " + d.secret() + ", " + b.tell() + ", " + b.secret());
        System.out.println(Base.label() + ", " + Derived.label() + ", " + d.instanceLabel());

        d.rename("x");
        System.out.println(d.both() + " " + b.name);
        b.name = "through base";
        System.out.println(d.both());

        Last last = new Last();
        System.out.println(last.all() + " " + last.both() + " " + ((Derived) last).name);
        Base[] list = {new Base(), new Derived(), new Last()};
        for (Base each : list) System.out.print(each.name + "," + each.fromBase() + " ");
        System.out.println();

        Shadow s = new Shadow();
        System.out.println(s.local(3) + " " + s.x);
        s.set(8);
        s.broken(9);
        System.out.println(s.local(3) + " " + s.x);
        System.out.println(new Nested().show("parameter"));

        HidingSetter h = new HidingSetter();
        h.set(50);
        System.out.println(h.get() + " " + h.own() + " " + h.value + " " + ((Setter) h).value);
    }
}
