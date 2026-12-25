// style: class
import java.util.*;
import java.util.stream.*;

// When the steps of a stream run
public class Laziness {
    static final List<String> LOG = new ArrayList<>();

    static <T> T log(String step, T value) {
        LOG.add(step + value);
        return value;
    }

    static void show(String label, Object result) {
        System.out.println(label + ": " + result + " " + LOG);
        LOG.clear();
    }

    public static void main(String[] args) {
        // Every element goes through all steps before the next one starts.
        show("one by one", Stream.of(1, 2, 3).map(x -> log("a", x)).map(x -> log("b", x)).toList());
        show("filter", Stream.of(1, 2, 3, 4).filter(x -> log("f", x) % 2 == 0).map(x -> log("m", x * 10)).toList());

        // Nothing runs without a last step.
        Stream<Integer> waiting = Stream.of(1, 2).map(x -> log("w", x));
        show("waiting", "nothing");
        show("started", waiting.toList());

        // As soon as the answer is known, the rest is not looked at.
        show("findFirst", Stream.of(5, 6, 7, 8).map(x -> log("m", x)).filter(x -> x % 2 == 0).findFirst().get());
        show("anyMatch", Stream.of(5, 6, 7).anyMatch(x -> log("t", x) == 6));
        show("allMatch", Stream.of(5, 6, 7).allMatch(x -> log("t", x) < 6));
        show("noneMatch", Stream.of(5, 6, 7).noneMatch(x -> log("t", x) > 5));
        show("limit", Stream.iterate(1, x -> log("i", x + 1)).map(x -> log("m", x)).limit(3).toList());
        show("takeWhile", Stream.of(1, 2, 9, 1).takeWhile(x -> log("t", x) < 5).map(x -> log("m", x)).toList());
        show("skip", Stream.of(1, 2, 3).map(x -> log("m", x)).skip(2).toList());

        // sorted has to see everything first.
        show("sorted", Stream.of(3, 1, 2).map(x -> log("a", x)).sorted().map(x -> log("b", x)).toList());
        show("sorted, first", Stream.of(3, 1, 2).map(x -> log("a", x)).sorted().map(x -> log("b", x)).findFirst().get());
        show("distinct", Stream.of(1, 1, 2).map(x -> log("a", x)).distinct().map(x -> log("b", x)).toList());

        show("peek", Stream.of("x", "yy").peek(s -> LOG.add("p" + s)).map(String::length).toList());
        show("flatMap", Stream.of(1, 2).flatMap(x -> Stream.of(log("o", x), log("o", -x)).map(y -> log("i", y))).toList());
        show("reduce", Stream.of(1, 2, 3).map(x -> log("m", x)).reduce(0, (a, b) -> log("r", a + b)));
        Iterator<Integer> it = Stream.of(1, 2, 3).map(x -> log("m", x)).iterator();
        show("iterator", it.next());
        show("iterator", it.next() + it.next());

        // The source is read when the last step starts.
        List<Integer> source = new ArrayList<>(List.of(1, 2));
        Stream<Integer> later = source.stream().map(x -> x * 100);
        source.add(3);
        show("source", later.toList());
        int[] factor = {2};
        IntStream scaled = IntStream.rangeClosed(1, 3).map(x -> x * factor[0]);
        factor[0] = 10;
        show("captured", scaled.boxed().toList());
        try {
            Stream.of(4, 2, 0, 1).map(x -> log("d", 8 / x)).forEach(x -> log("e", x));
        } catch (ArithmeticException e) {
            show("exception", e.getMessage());
        }
    }
}
