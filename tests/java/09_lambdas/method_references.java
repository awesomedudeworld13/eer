// style: class
import java.util.*;
import java.util.function.*;

public class MethodReferences {
    static class Person {
        final String name;
        final int age;

        Person() { this("nobody", 0); }

        Person(String name) { this(name, 1); }

        Person(String name, int age) {
            this.name = name;
            this.age = age;
        }

        String name() { return name; }

        boolean olderThan(Person other) { return age > other.age; }

        static int byAge(Person a, Person b) { return a.age - b.age; }

        String greet(String word) { return word + ", " + name; }

        @Override
        public String toString() { return name + age; }
    }

    static class Base {
        String who() { return "base"; }

        String title(int n) { return "base" + n; }
    }

    static class Derived extends Base {
        @Override
        String who() { return "derived"; }

        Supplier<String> own() { return this::who; }

        Supplier<String> parent() { return super::who; }

        IntFunction<String> title() { return super::title; }
    }

    static int made = 0;

    static StringBuilder make(String s) {
        made++;
        return new StringBuilder(s);
    }

    static String kind(int x) { return "int"; }
    static String kind(String x) { return "String"; }
    static String kind(Object x) { return "Object"; }

    static int sum(int... numbers) {
        int sum = 0;
        for (int n : numbers) sum += n;
        return sum;
    }

    static boolean isVowel(char c) { return "aeiou".indexOf(c) >= 0; }

    static <T> T same(T t) { return t; }

    static <T, R> List<R> map(List<T> list, Function<T, R> f) {
        List<R> result = new ArrayList<>();
        for (T t : list) result.add(f.apply(t));
        return result;
    }

    public static void main(String[] args) {
        // 1. A static method
        Function<String, Integer> parse = Integer::parseInt;
        IntBinaryOperator max = Math::max;
        BiFunction<Integer, Integer, Integer> add = Integer::sum;
        Function<Object, String> text = String::valueOf;
        System.out.println(parse.apply("12") + 1 + " " + max.applyAsInt(3, 9) + " " + add.apply(2, 3) + " " + text.apply(null)
            + " " + map(List.of(1, -2, 3), Math::abs));

        // 2. A method of a certain object
        String word = "hello";
        Supplier<Integer> length = word::length;
        IntFunction<Character> letter = word::charAt;
        Predicate<String> equal = word::equals;
        System.out.println(length.get() + " " + letter.apply(1) + " " + equal.test("hell" + "o") + " " + equal.test("x"));
        List<String> list = new ArrayList<>();
        Consumer<String> add2 = list::add;
        add2.accept("one");
        add2.andThen(list::add).accept("two");
        Consumer<Object> print = System.out::println;
        print.accept(list);
        list.forEach(System.out::print);
        System.out.println();

        // 3. A method of whatever object comes as the first argument
        Function<String, Integer> size = String::length;
        BiFunction<String, String, Boolean> starts = String::startsWith;
        BinaryOperator<String> concat = String::concat;
        Comparator<String> order = String::compareTo;
        BiPredicate<Person, Person> older = Person::olderThan;
        BiFunction<Person, String, String> greet = Person::greet;
        Person ann = new Person("Ann", 40);
        Person bob = new Person("Bob", 7);
        System.out.println(size.apply("four") + " " + starts.apply("hello", "he") + " " + concat.apply("a", "b") + " "
            + (order.compare("a", "b") < 0) + " " + older.test(ann, bob) + " " + greet.apply(ann, "Hi"));
        System.out.println(map(List.of("a", "bc"), String::toUpperCase) + " " + map(List.of(ann, bob), Person::name) + " "
            + map(List.of(1.9, -1.9), Double::intValue));

        // 4. A constructor
        Supplier<Person> none = Person::new;
        Function<String, Person> named = Person::new;
        BiFunction<String, Integer, Person> full = Person::new;
        System.out.println(none.get() + " " + named.apply("x") + " " + full.apply("y", 5));
        Supplier<List<String>> lists = ArrayList::new;
        lists.get().add("lost");
        System.out.println(lists.get().size() + " " + map(List.of("ab", "cd"), StringBuilder::new).get(1).reverse());
        IntFunction<int[]> array = int[]::new;
        Function<Integer, String[]> texts = String[]::new;
        System.out.println(array.apply(4).length + " " + texts.apply(2)[1] + " " + list.toArray(String[]::new).length);

        Person[] people = {ann, new Person("Cid", 20), bob};
        Arrays.sort(people, Person::byAge);
        System.out.println(Arrays.toString(people));

        Derived derived = new Derived();
        Base asBase = derived;
        Supplier<String> who = asBase::who;
        Function<Base, String> any = Base::who;
        System.out.println(derived.own().get() + " " + derived.parent().get() + " " + derived.title().apply(3) + " " + who.get()
            + " " + any.apply(derived) + " " + any.apply(new Base()));

        // The object is worked out once, when the reference is made; in a lambda every time.
        Supplier<Integer> reference = make("abc")::length;
        System.out.print("made " + made + " ");
        System.out.println(reference.get() + reference.get() + " made " + made);
        Supplier<Integer> lambda = () -> make("abc").length();
        System.out.print("made " + made + " ");
        System.out.println(lambda.get() + lambda.get() + " made " + made);
        String changing = "first";
        Supplier<String> upper = changing::toUpperCase;
        changing = "second";
        System.out.println(upper.get() + " " + changing);
        try {
            String nothing = null;
            Supplier<Integer> never = nothing::length;
            System.out.println("never " + never);
        } catch (NullPointerException e) {
            System.out.println("fails when the reference is made");
        }

        // The types decide which overload is meant.
        IntFunction<String> ofInt = MethodReferences::kind;
        Function<String, String> ofText = MethodReferences::kind;
        Function<Double, String> ofDouble = MethodReferences::kind;
        Function<Integer, String> ofBoxed = MethodReferences::kind;
        System.out.println(ofInt.apply(1) + " " + ofText.apply("") + " " + ofDouble.apply(1.0) + " " + ofBoxed.apply(1));
        IntBinaryOperator two = MethodReferences::sum;
        IntUnaryOperator one = MethodReferences::sum;
        IntSupplier zero = MethodReferences::sum;
        System.out.println(two.applyAsInt(3, 4) + " " + one.applyAsInt(5) + " " + zero.getAsInt());
        Function<int[], Integer> all = MethodReferences::sum;
        System.out.println(all.apply(new int[] {1, 2, 3, 4}));
        Predicate<Character> vowel = MethodReferences::isVowel;
        System.out.println(vowel.test('e') + " " + vowel.negate().test('e') + " " + Predicate.not(String::isEmpty).test(""));
        Function<String, String> generic = MethodReferences::same;
        Function<Integer, Integer> generic2 = MethodReferences::<Integer>same;
        System.out.println(generic.apply("same") + generic2.apply(8));

        Map<String, Integer> counts = new TreeMap<>();
        for (String w : "b a b c b a".split(" ")) counts.merge(w, 1, Integer::sum);
        Function<String, Integer> lookup = counts::get;
        System.out.println(counts + " " + lookup.apply("b") + " " + lookup.apply("z"));
        Runnable run = MethodReferences::hello;
        run.run();
        IntFunction<IntUnaryOperator> maker = n -> new int[] {n, n * n}[1] > 10 ? Math::negateExact : Math::abs;
        System.out.println(maker.apply(4).applyAsInt(6) + " " + maker.apply(3).applyAsInt(-6));
    }

    static int hello() {
        System.out.println("the result of the method is ignored");
        return 1;
    }
}
