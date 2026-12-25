// style: class
// Which overload is chosen: first by widening alone, then with boxing, then with `...`.
public class Overloading {
    static String wide(short x) { return "short"; }
    static String wide(int x) { return "int"; }
    static String wide(long x) { return "long"; }
    static String wide(double x) { return "double"; }
    static String wide(Object x) { return "Object"; }

    static String gaps(long x) { return "long"; }
    static String gaps(float x) { return "float"; }
    static String gaps(Integer x) { return "Integer"; }

    static String boxed(Integer x) { return "Integer"; }
    static String boxed(Object x) { return "Object"; }
    static String boxed(int... x) { return "int..."; }

    static String parent(Number x) { return "Number"; }
    static String parent(CharSequence x) { return "CharSequence"; }
    static String parent(Object x) { return "Object"; }

    static String text(Object x) { return "Object"; }
    static String text(String x) { return "String"; }

    static String character(char x) { return "char"; }
    static String character(int x) { return "int"; }
    static String character(String x) { return "String"; }

    static String pair(int a, double b) { return "int double"; }
    static String pair(double a, int b) { return "double int"; }
    static String pair(long a, long b) { return "long long"; }

    static String floats(float x) { return "float"; }
    static String floats(double x) { return "double"; }

    static String array(int[] a) { return "int[]"; }
    static String array(char[] a) { return "char[]"; }
    static String array(Object a) { return "Object"; }

    static class Animal { }
    static class Dog extends Animal { }
    static class Puppy extends Dog { }

    static String pet(Animal a) { return "Animal"; }
    static String pet(Dog d) { return "Dog"; }

    static String two(Animal a, Dog d) { return "Animal Dog"; }
    static String two(Animal a, Animal b) { return "Animal Animal"; }

    static int size(int a) { return 1; }
    static int size(int a, int b) { return 2; }
    static int size(int a, int b, int c) { return 3; }
    static String size(String s) { return "text " + s.length(); }

    String instance(int x) { return "instance " + twice(x); }
    static int twice(int x) { return 2 * x; }
    static String twice(String x) { return x + x; }

    static <T> String generic(T x) { return "generic"; }
    static String generic(String x) { return "String"; }

    public static void main(String[] args) {
        byte b = 1;
        short s = 2;
        char c = 'c';
        int i = 3;
        long l = 4;
        float f = 5;
        double d = 6;
        System.out.println("wide: " + wide(b) + " " + wide(s) + " " + wide(c) + " " + wide(i) + " " + wide(l) + " " + wide(f)
            + " " + wide(d) + " " + wide(true) + " " + wide("s") + " " + wide(Integer.valueOf(1)));
        System.out.println("gaps: " + gaps(b) + " " + gaps(c) + " " + gaps(i) + " " + gaps(l) + " " + gaps(f) + " "
            + gaps(Integer.valueOf(1)));
        System.out.println("boxed: " + boxed(i) + " " + boxed(b) + " " + boxed(l) + " " + boxed() + " " + boxed(1, 2) + " "
            + boxed("s"));
        System.out.println("parent: " + parent(1) + " " + parent(1.5) + " " + parent("s") + " " + parent('c') + " "
            + parent(true) + " " + parent(new StringBuilder()));
        System.out.println("text: " + text("s") + " " + text(null) + " " + text((Object) "s") + " " + text(1) + " " + text(c));
        Object hidden = "really a String";
        System.out.println("static type: " + text(hidden) + " " + text((String) hidden));
        System.out.println("character: " + character('a') + " " + character('a' + 1) + " " + character((char) ('a' + 1)) + " "
            + character(97) + " " + character("a") + " " + character(b));
        System.out.println("pair: " + pair(1, 2.0) + ", " + pair(1.0, 2) + ", " + pair(1L, 2L) + ", " + pair('c', 1f) + ", "
            + pair(1f, b));
        System.out.println("floats: " + floats(i) + " " + floats(l) + " " + floats(f) + " " + floats(d) + " " + floats(1.0)
            + " " + floats('c'));
        System.out.println("array: " + array(new int[0]) + " " + array(new char[0]) + " " + array(new long[0]) + " "
            + array(new int[0][]) + " " + array("s"));

        Animal asAnimal = new Dog();
        Dog dog = new Dog();
        System.out.println("pet: " + pet(asAnimal) + " " + pet(dog) + " " + pet(new Puppy()) + " " + pet((Animal) dog) + " "
            + pet((Dog) asAnimal) + " " + pet(null));
        System.out.println("two: " + two(dog, dog) + ", " + two(dog, asAnimal) + ", " + two(asAnimal, new Puppy()));

        System.out.println("size: " + size(1) + size(1, 2) + size(1, 2, 3) + " " + size("four"));
        System.out.println(new Overloading().instance(4) + " " + twice("ab") + " " + twice('a'));
        System.out.println("generic: " + generic("s") + " " + generic(1) + " " + generic(new int[0]) + " "
            + generic((Object) "s"));

        // println itself is overloaded.
        System.out.println('a');
        System.out.println((int) 'a');
        System.out.println(new char[] {'a', 'b'});
        System.out.println((Object) "object");
        System.out.println(1L);
        System.out.println(1f);
        System.out.println(i == 3 ? 'y' : 'n');
        StringBuilder sb = new StringBuilder();
        sb.append(c).append((int) c).append(new char[] {'x'}).append(1.0f).append((Object) null);
        System.out.println(sb);
        System.out.println(String.valueOf(c) + String.valueOf(1) + String.valueOf(new char[] {'o', 'k'}) + String.valueOf(2.0));
        System.out.println(Math.abs(-1) + " " + Math.abs(-1L) + " " + Math.abs(-1f) + " " + Math.abs(-1.0) + " " + Math.max(1, 2L)
            + " " + Math.max('a', 1f));
    }
}
