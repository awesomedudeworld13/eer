// style: class
import java.util.*;
import java.util.function.*;
import java.util.stream.*;

public class Reduce {
    record Item(String name, int count, double price) { }

    public static void main(String[] args) {
        List<Integer> numbers = List.of(4, 7, 1, 8);
        System.out.println(numbers.stream().reduce(0, (a, b) -> a + b) + " " + numbers.stream().reduce(1, (a, b) -> a * b) + " "
            + numbers.stream().reduce(0, Integer::sum) + " " + numbers.stream().reduce(Integer.MIN_VALUE, Math::max));
        System.out.println(numbers.stream().reduce((a, b) -> a - b).get() + " " + numbers.stream().reduce(100, (a, b) -> a - b)
            + " "
            + new ArrayList<Integer>().stream().reduce(Integer::sum) + " "
            + new ArrayList<Integer>().stream().reduce(5, Integer::sum));

        // The elements are combined from left to right.
        List<String> words = List.of("a", "b", "c", "d");
        System.out.println(words.stream().reduce("", (a, b) -> "(" + a + b + ")") + " "
            + words.stream().reduce((a, b) -> b + a).get());
        System.out.println(words.stream().reduce("", String::concat));
        BinaryOperator<String> longer = (a, b) -> b.length() > a.length() ? b : a;
        System.out.println(Stream.of("one", "three", "seven", "two").reduce("", longer));

        // The form with a result of another type
        System.out.println(words.stream().reduce(0, (n, w) -> n + w.charAt(0), Integer::sum) + " "
            + Stream.of("x", "yy", "zzz").reduce(1L, (n, w) -> n * w.length(), (a, b) -> a * b));

        List<Item> cart = List.of(new Item("pen", 3, 1.5), new Item("book", 1, 12.25), new Item("cup", 2, 4));
        System.out.println(cart.stream().mapToDouble(i -> i.count() * i.price()).sum() + " "
            + cart.stream().mapToInt(Item::count).sum()
            + " " + cart.stream().map(Item::name).reduce((a, b) -> a + "+" + b).orElse(""));
        System.out.println(cart.stream().map(Item::price).reduce(0.0, Double::sum) + " "
            + cart.stream().map(i -> (long) i.count()).reduce(0L, Long::sum));

        // Building other things with reduce
        System.out.println(IntStream.rangeClosed(1, 30).boxed().reduce(1, (a, b) -> a / gcd(a, b) * b % 1_000_003));
        Function<Integer, Integer> all = Stream.<Function<Integer, Integer>>of(x -> x + 1, x -> x * 2, x -> x - 3)
            .reduce(Function.identity(), Function::andThen);
        System.out.println(all.apply(10));
        Predicate<Integer> every = Stream.<Predicate<Integer>>of(x -> x > 0, x -> x < 100, x -> x % 5 == 0)
            .reduce(x -> true, Predicate::and);
        System.out.println(every.test(35) + " " + every.test(36) + " " + every.test(-5));
        long binary = "1011001".chars().mapToLong(c -> c - '0').reduce(0, (n, bit) -> n * 2 + bit);
        System.out.println(binary);
        int horner = IntStream.of(2, 0, -3, 5).reduce(0, (value, c) -> value * 4 + c);
        System.out.println(horner);
        System.out.println(numbers.stream().collect(Collectors.reducing(0, n -> n * n, Integer::sum)));

        // collect with three functions
        StringBuilder sb = words.stream().collect(StringBuilder::new, (b, w) -> b.append(w).append('.'), StringBuilder::append);
        System.out.println(sb.reverse());
        List<Integer> doubled = numbers.stream().collect(ArrayList::new, (list, n) -> {
            list.add(n);
            list.add(n);
        }, ArrayList::addAll);
        System.out.println(doubled);
        int[] minMax = numbers.stream().collect(() -> new int[] {99, -99}, (p, n) -> {
            p[0] = Math.min(p[0], n);
            p[1] = Math.max(p[1], n);
        }, (p, q) -> { });
        System.out.println(Arrays.toString(minMax));
    }

    static int gcd(int a, int b) { return b == 0 ? a : gcd(b, a % b); }
}
