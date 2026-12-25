// style: top-level
import java.util.*;
import java.util.stream.*;

record Card(String suit, int value) { }

void main() {
    List<Integer> numbers = List.of(5, 2, 9, 2, 7, 5, 1);
    System.out.println(numbers.stream().sorted().toList() + " " + numbers.stream().sorted(Comparator.reverseOrder()).toList()
        + " " + numbers);
    System.out.println(numbers.stream().distinct().toList() + " " + numbers.stream().distinct().sorted().toList() + " "
        + numbers.stream().distinct().count());
    System.out.println(numbers.stream().sorted((a, b) -> b - a).limit(3).toList() + " "
        + numbers.stream().limit(3).sorted().toList());

    List<String> words = List.of("pear", "Fig", "apple", "kiwi", "fig", "plum");
    System.out.println(words.stream().sorted().toList());
    System.out.println(words.stream().sorted(String::compareToIgnoreCase).toList());
    // Words of the same length keep their order.
    System.out.println(words.stream().sorted(Comparator.comparing(String::length)).toList());
    Comparator<String> longFirst = Comparator.comparing(String::length).reversed();
    System.out.println(words.stream().sorted(longFirst.thenComparing(Comparator.reverseOrder())).toList());
    System.out.println(words.stream().map(String::toLowerCase).distinct().sorted().toList());
    System.out.println(words.stream().map(w -> w.charAt(0)).distinct().sorted().toList());

    List<Card> cards = List.of(new Card("spades", 3), new Card("hearts", 9), new Card("spades", 1), new Card("hearts", 9),
        new Card("clubs", 9));
    System.out.println(cards.stream().distinct().count() + " " + cards.stream().map(Card::suit).distinct().toList());
    cards.stream().sorted(Comparator.comparing(Card::value).thenComparing(Card::suit)).distinct()
        .forEach(c -> System.out.print(c.suit().charAt(0) + "" + c.value() + " "));
    System.out.println();

    System.out.println(numbers.stream().takeWhile(n -> n != 7).toList() + " " + numbers.stream().dropWhile(n -> n != 7).toList()
        + " " + numbers.stream().takeWhile(n -> n > 100).toList() + " " + numbers.stream().dropWhile(n -> n < 100).toList());
    System.out.println(numbers.stream().sorted().skip(2).limit(3).toList() + " "
        + numbers.stream().sorted().skip(numbers.size() / 2).findFirst().get());
    System.out.println(Stream.concat(numbers.stream(), Stream.of(100, 2)).distinct().toList());
    System.out.println(Stream.of(2.5, -0.0, 0.0, -1.0, 2.5).sorted().distinct().toList());
    System.out.println(Stream.of(List.of(1, 2), List.of(1), List.of(1, 2)).distinct().toList());
    System.out.println(IntStream.of(3, 1, 2, 3).sorted().boxed().toList() + " "
        + IntStream.of(3, 1, 2, 3).boxed().sorted(Collections.reverseOrder()).toList());

    // Second largest, median, and the positions in sorted order
    System.out.println(numbers.stream().distinct().sorted(Comparator.reverseOrder()).skip(1).findFirst().get());
    double[] values = {7, 1, 4, 10};
    double[] sorted = Arrays.stream(values).sorted().toArray();
    System.out.println((sorted[1] + sorted[2]) / 2);
    System.out.println(IntStream.range(0, numbers.size()).boxed().sorted(Comparator.comparing(numbers::get)).toList());
    System.out.println(words.stream().sorted(Comparator.comparing(w -> new StringBuilder(w).reverse().toString())).toList());

    long steps = IntStream.range(0, 3000).map(i -> i * 7919 % 1009).distinct().sorted().filter(i -> i % 2 == 1).count();
    System.out.println(steps);
}
