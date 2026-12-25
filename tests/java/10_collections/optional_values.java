// style: class
import java.util.*;

public class OptionalValues {
    record Address(String city, String street) { }

    record Person(String name, Address address, Integer age) {
        Optional<Address> home() { return Optional.ofNullable(address); }
    }

    static Optional<Integer> parse(String s) {
        try {
            return Optional.of(Integer.parseInt(s));
        } catch (NumberFormatException e) {
            return Optional.empty();
        }
    }

    static Optional<Person> find(List<Person> people, String name) {
        for (Person p : people) if (p.name().equals(name)) return Optional.of(p);
        return Optional.empty();
    }

    static int calls = 0;

    static String expensive() {
        calls++;
        return "expensive";
    }

    public static void main(String[] args) {
        Optional<String> full = Optional.of("text");
        Optional<String> empty = Optional.empty();
        System.out.println(full.isPresent() + " " + empty.isPresent() + " " + full.isEmpty() + " " + empty.isEmpty());
        System.out.println(full.get() + " " + full.orElse("other") + " " + empty.orElse("other") + " " + empty.orElse(null));
        System.out.println(full + " " + empty + " " + Optional.of(5) + " " + Optional.ofNullable(null) + " "
            + Optional.of(List.of(1)));

        // The argument of orElse is always worked out, that of orElseGet only when it is needed.
        full.orElse(expensive());
        full.orElseGet(() -> expensive());
        System.out.println(calls + " " + empty.orElseGet(() -> expensive()) + " " + calls);

        System.out.println(full.map(String::length) + " " + empty.map(String::length) + " " + full.map(s -> (String) null) + " "
            + full.map(s -> s + "!").map(String::toUpperCase).get());
        System.out.println(full.filter(s -> s.startsWith("t")) + " " + full.filter(s -> s.isEmpty()) + " "
            + empty.filter(s -> true));
        System.out.println(parse("42").flatMap(n -> parse("" + n / 2)) + " " + parse("x").flatMap(n -> parse("1")) + " "
            + parse("12").or(() -> parse("13")) + " " + parse("").or(() -> parse("13")));

        full.ifPresent(s -> System.out.print("have " + s + ", "));
        empty.ifPresent(s -> System.out.print("never"));
        full.ifPresentOrElse(s -> System.out.print("again " + s + ", "), () -> System.out.print("never"));
        empty.ifPresentOrElse(s -> System.out.print("never"), () -> System.out.println("nothing"));

        List<Person> people = List.of(new Person("Ann", new Address("Rome", null), 30), new Person("Bob", null, null));
        for (String name : new String[] {"Ann", "Bob", "Zoe"}) {
            String city = find(people, name).flatMap(Person::home).map(Address::city).orElse("unknown");
            String street = find(people, name).flatMap(Person::home).map(Address::street).orElse("no street");
            int age = find(people, name).map(Person::age).orElse(-1);
            System.out.println(name + ": " + city + ", " + street + ", " + age);
        }

        for (Optional<String> o : List.of(full, empty)) {
            try {
                System.out.print(o.orElseThrow() + " ");
                System.out.println(o.orElseThrow(() -> new IllegalStateException("own")));
            } catch (NoSuchElementException e) {
                System.out.println(e.getMessage());
            }
        }
        try {
            empty.orElseThrow(() -> new IllegalStateException("own exception"));
        } catch (IllegalStateException e) {
            System.out.println(e.getMessage());
        }
        try {
            String nothing = null;
            Optional.of(nothing);
        } catch (NullPointerException e) {
            System.out.println("of does not take null");
        }
        System.out.println(full.equals(Optional.of("text")) + " " + empty.equals(Optional.empty()) + " " + full.equals(empty)
            + " " + full.equals("text"));

        int sum = 0;
        for (String s : "1 2 x 4 five 6".split(" ")) sum += parse(s).orElse(0);
        System.out.println("sum " + sum);
        OptionalInt number = OptionalInt.of(7);
        OptionalDouble decimal = OptionalDouble.empty();
        System.out.println(number.getAsInt() + " " + decimal.isPresent() + " " + decimal.orElse(0.5) + " " + number + " "
            + decimal);
    }
}
