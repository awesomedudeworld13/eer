// style: class
import java.util.*;
import java.util.stream.*;

public class FlatMapIterate {
    record Order(int id, List<String> items) { }

    static class Node {
        final int value;
        final List<Node> children;

        Node(int value, Node... children) {
            this.value = value;
            this.children = List.of(children);
        }

        Stream<Node> all() { return Stream.concat(Stream.of(this), children.stream().flatMap(Node::all)); }
    }

    static Stream<List<Integer>> permutations(List<Integer> list) {
        if (list.isEmpty()) return Stream.of(List.of());
        return IntStream.range(0, list.size()).boxed().flatMap(i -> {
            List<Integer> rest = new ArrayList<>(list);
            Integer first = rest.remove((int) i);
            return permutations(rest).map(p -> {
                List<Integer> whole = new ArrayList<>(List.of(first));
                whole.addAll(p);
                return whole;
            });
        });
    }

    public static void main(String[] args) {
        List<List<Integer>> nested = List.of(List.of(1, 2), List.of(), List.of(3), List.of(4, 5, 6));
        System.out.println(nested.stream().flatMap(l -> l.stream()).toList() + " "
            + nested.stream().flatMap(List::stream).mapToInt(x -> x).sum());
        System.out.println(nested.stream().map(List::size).toList());
        System.out.println(Stream.of("to be", "or not", "", "to be").flatMap(s -> Arrays.stream(s.split(" "))).toList());

        List<Order> orders = List.of(new Order(1, List.of("tea", "cup")), new Order(2, List.of("tea")), new Order(3, List.of()));
        System.out.println(orders.stream().flatMap(o -> o.items().stream().map(i -> o.id() + ":" + i)).toList());
        System.out.println(orders.stream().flatMap(o -> o.items().stream()).distinct().sorted().toList());
        System.out.println(IntStream.rangeClosed(1, 3).boxed().flatMap(a -> Stream.of("x", "y").map(b -> b + a)).toList());
        System.out.println(IntStream.rangeClosed(1, 4).flatMap(n -> IntStream.range(0, n)).boxed().toList());
        System.out.println(Stream.of(5, -1, 7).flatMap(n -> n > 0 ? Stream.of(n, n) : Stream.empty()).toList());

        System.out.println(IntStream.rangeClosed(1, 20).boxed()
            .flatMap(a -> IntStream.rangeClosed(a, 20).boxed()
                .flatMap(b -> IntStream.rangeClosed(b, 20).filter(c -> a * a + b * b == c * c)
                    .mapToObj(c -> a + "-" + b + "-" + c)))
            .toList());
        System.out.println(permutations(List.of(1, 2, 3)).toList() + " " + permutations(List.of(1, 2, 3, 4, 5)).count());

        Node tree = new Node(1, new Node(2, new Node(4)), new Node(3, new Node(5), new Node(6, new Node(7))));
        System.out.println(tree.all().map(n -> n.value).toList() + " " + tree.all().filter(n -> n.children.isEmpty()).count());

        // Endless streams need a limit or a condition.
        System.out.println(Stream.iterate(1, x -> x * 2).limit(10).toList());
        System.out.println(Stream.iterate("a", s -> s.length() < 6, s -> s + s.length()).toList());
        System.out.println(Stream.iterate(new int[] {0, 1}, p -> new int[] {p[1], p[0] + p[1]})
            .limit(12).map(p -> p[0]).toList());
        System.out.println(Stream.iterate(27, x -> x != 1, x -> x % 2 == 0 ? x / 2 : 3 * x + 1).count() + " steps");
        int[] next = {0};
        System.out.println(Stream.generate(() -> next[0] += 7).limit(5).toList() + " "
            + Stream.generate(() -> "z").limit(3).toList());
        System.out.println(Stream.iterate(1L, x -> x * 3).filter(x -> x % 10 == 7).skip(2).findFirst().get());
        System.out.println(Stream.iterate(10, x -> x - 3).takeWhile(x -> x > 0).toList());
        System.out.println(IntStream.iterate(1, x -> x + 1).filter(x -> x % 7 == 0 && x % 11 == 5).limit(3).boxed().toList());

        List<int[]> grid = List.of(new int[] {3, 1}, new int[] {2, 9});
        System.out.println(grid.stream().flatMapToInt(Arrays::stream).max().getAsInt());
        System.out.println(Stream.of("ab", "cd").flatMap(s -> s.chars().mapToObj(c -> (char) c)).toList());
    }
}
