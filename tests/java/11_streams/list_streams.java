// style: class
import java.util.*;
import java.util.function.*;
import java.util.stream.*;

public class ListStreams {
    record Person(String name, int age, String city) { }

    public static void main(String[] args) {
        List<Integer> numbers = List.of(5, 3, 8, 1, 9, 2, 8);
        System.out.println(numbers.stream().filter(n -> n > 4).collect(Collectors.toList()));
        System.out.println(numbers.stream().map(n -> n * n).toList() + " " + numbers);
        System.out.println(numbers.stream().filter(n -> n % 2 == 0).map(n -> "n" + n).toList());
        numbers.stream().map(n -> n + 0.5).forEach(d -> System.out.print(d + " "));
        System.out.println();
        System.out.println(numbers.stream().count() + " " + numbers.stream().filter(n -> n > 100).count());

        System.out.println(numbers.stream().anyMatch(n -> n > 8) + " " + numbers.stream().allMatch(n -> n > 8) + " "
            + numbers.stream().noneMatch(n -> n > 9));
        List<Integer> none = new ArrayList<>();
        System.out.println(none.stream().anyMatch(n -> true) + " " + none.stream().allMatch(n -> false) + " "
            + none.stream().noneMatch(n -> true) + " " + none.stream().map(n -> n + 1).toList());

        System.out.println(numbers.stream().min(Integer::compare).get() + " "
            + numbers.stream().max(Comparator.naturalOrder()).get()
            + " " + numbers.stream().max(Comparator.comparing(n -> n % 5)).get() + " " + none.stream().max(Integer::compare));
        System.out.println(numbers.stream().findFirst().get() + " " + numbers.stream().filter(n -> n < 3).findFirst().get() + " "
            + numbers.stream().filter(n -> n > 9).findFirst().isPresent() + " " + none.stream().findFirst().orElse(-1));
        System.out.println(numbers.stream().limit(3).toList() + " " + numbers.stream().skip(5).toList() + " "
            + numbers.stream().skip(2).limit(2).toList() + " " + numbers.stream().limit(2).skip(1).toList() + " "
            + numbers.stream().limit(99).count() + " " + numbers.stream().skip(99).count() + " "
            + numbers.stream().limit(0).count());

        List<Person> people = List.of(new Person("Ann", 34, "Rome"), new Person("Bob", 17, "Oslo"), new Person("Cid", 51, "Rome"),
            new Person("Dan", 17, "Bern"));
        System.out.println(people.stream().map(Person::name).toList());
        System.out.println(people.stream().filter(p -> p.age() >= 18).map(p -> p.name() + " from " + p.city()).toList());
        System.out.println(people.stream().mapToInt(Person::age).sum() + " "
            + people.stream().mapToInt(Person::age).max().getAsInt()
            + " " + people.stream().mapToInt(Person::age).average().getAsDouble());
        System.out.println(people.stream().min(Comparator.comparing(Person::age).thenComparing(Person::city)).get().name());
        Person oldest = people.stream().reduce((a, b) -> a.age() >= b.age() ? a : b).orElseThrow();
        System.out.println(oldest);

        // Other sources
        System.out.println(Stream.of("a", "b", "c").map(String::toUpperCase).toList() + " " + Stream.empty().count());
        String[] words = {"delta", "alpha", "echo", "bravo"};
        System.out.println(Arrays.stream(words).map(String::length).toList() + " " + Arrays.stream(words, 1, 3).toList());
        Set<Integer> set = new TreeSet<>(numbers);
        System.out.println(set.stream().map(n -> n * 10).toList() + " " + new ArrayDeque<>(numbers).stream().skip(6).toList());
        Map<String, Integer> map = new TreeMap<>(Map.of("x", 1, "y", 2, "z", 3));
        System.out.println(map.entrySet().stream().filter(e -> e.getValue() != 2).map(e -> e.getKey() + e.getValue()).toList()
            + " " + map.keySet().stream().toList() + " " + map.values().stream().mapToInt(v -> v).sum());

        // What a stream makes
        List<Integer> open = numbers.stream().collect(Collectors.toList());
        open.add(77);
        System.out.println(open.size());
        try {
            numbers.stream().toList().add(1);
        } catch (UnsupportedOperationException e) {
            System.out.println("toList is read-only");
        }
        Integer[] array = numbers.stream().filter(n -> n > 5).toArray(Integer[]::new);
        int[] plain = numbers.stream().mapToInt(Integer::intValue).toArray();
        System.out.println(Arrays.toString(array) + " " + Arrays.toString(plain) + " " + numbers.stream().toArray().length);
        ArrayList<Integer> list = numbers.stream().collect(Collectors.toCollection(ArrayList::new));
        list.remove(0);
        System.out.println(list);
        System.out.println(numbers.stream().collect(Collectors.toSet()).size() + " "
            + numbers.stream().collect(Collectors.toCollection(TreeSet::new)));

        // A stream can only be used once.
        Stream<Integer> once = numbers.stream();
        System.out.print(once.count() + " ");
        try {
            once.count();
            System.out.println("never");
        } catch (IllegalStateException e) {
            System.out.println("used up");
        }
        Predicate<Integer> small = n -> n < 5;
        Function<Integer, Integer> square = n -> n * n;
        System.out.println(numbers.stream().filter(small.negate()).map(square.andThen(n -> -n)).toList());
        System.out.println(numbers.stream().map(n -> n > 4 ? null : n).filter(Objects::nonNull).toList());
    }
}
