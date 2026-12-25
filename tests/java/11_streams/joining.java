// style: top-level
import java.util.*;
import java.util.function.*;
import java.util.stream.*;

record Column(String name, String type, boolean required) {
    String sql() { return name + " " + type + (required ? " NOT NULL" : ""); }
}

String box(int size) {
    IntPredicate edge = i -> i == 0 || i == size - 1;
    return IntStream.range(0, size)
        .mapToObj(r -> IntStream.range(0, size).mapToObj(c -> edge.test(r) || edge.test(c) ? "*" : " ")
            .collect(Collectors.joining()))
        .collect(Collectors.joining("|\n", "", "|"));
}

String fizz(int i) {
    return i % 15 == 0 ? "FizzBuzz" : i % 5 == 0 ? "Buzz" : i % 3 == 0 ? "Fizz" : "" + i;
}

void main() {
    List<String> words = List.of("one", "two", "three");
    System.out.println(words.stream().collect(Collectors.joining()) + " " + words.stream().collect(Collectors.joining(", ")) + " "
        + words.stream().collect(Collectors.joining("|", "<", ">")));
    List<String> none = new ArrayList<>();
    System.out.println("[" + none.stream().collect(Collectors.joining(", ")) + "] "
        + none.stream().collect(Collectors.joining(", ", "(", ")")) + " " + Stream.of("alone").collect(Collectors.joining(", ")));
    System.out.println(IntStream.rangeClosed(1, 5).mapToObj(Integer::toString).collect(Collectors.joining("+")) + "="
        + IntStream.rangeClosed(1, 5).sum());
    System.out.println(Stream.of(1, 2.5, 'c', true, "s").map(String::valueOf).collect(Collectors.joining("/")));
    System.out.println(words.stream().map(w -> w.charAt(0) + w.substring(1).toUpperCase()).collect(Collectors.joining(" ")));
    System.out.println(Arrays.stream("a-b-c".split("-")).map(s -> s + s).collect(Collectors.joining("", "{", "}")));
    System.out.println(box(4));

    List<Column> columns = List.of(new Column("id", "INT", true), new Column("name", "TEXT", false));
    System.out.println(columns.stream().map(Column::sql).collect(Collectors.joining(", ", "CREATE TABLE t (", ")")));
    int[][] matrix = {{1, 2, 3}, {4, 5, 6}};
    System.out.println(Arrays.stream(matrix)
        .map(row -> Arrays.stream(row).mapToObj(String::valueOf).collect(Collectors.joining(" ")))
        .collect(Collectors.joining("\n")));
    Map<String, Integer> query = new TreeMap<>(Map.of("page", 2, "size", 50, "max", 9));
    System.out.println(query.entrySet().stream().map(e -> e.getKey() + "=" + e.getValue())
        .collect(Collectors.joining("&", "?", "")));

    // Run lengths, there and back
    String text = "aaabccdddd";
    IntPredicate starts = i -> i == 0 || text.charAt(i) != text.charAt(i - 1);
    String packed = IntStream.range(0, text.length()).filter(starts).mapToObj(i -> {
        int end = i;
        while (end < text.length() && text.charAt(end) == text.charAt(i)) end++;
        return "" + text.charAt(i) + (end - i);
    }).collect(Collectors.joining());
    String unpacked = IntStream.range(0, packed.length() / 2)
        .mapToObj(i -> packed.substring(2 * i, 2 * i + 1).repeat(packed.charAt(2 * i + 1) - '0')).collect(Collectors.joining());
    System.out.println(packed + " " + unpacked + " " + unpacked.equals(text));
    System.out.println(Stream.of("x", null, "z").map(s -> s + "").collect(Collectors.joining(",")));
    System.out.println(IntStream.rangeClosed(1, 15).mapToObj(this::fizz).collect(Collectors.joining(" ")));
}
