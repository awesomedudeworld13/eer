// style: top-level
import java.util.*;

record Item(String name, int count, double price) {
    @Override
    public String toString() { return name + "x" + count; }
}

String cell(Object value, int width) {
    return String.format("%" + width + "s|", value);
}

void main() {
    System.out.println(String.format("[%s] [%10s] [%-10s]", "abc", "abc", "abc"));
    System.out.println(String.format("[%2s] [%-2s]", "abcdef", "abcdef"));
    System.out.println(String.format("[%s] [%s] [%s] [%s] [%s]", 1, 2.50, 'c', true, 10000000000L));
    System.out.println(String.format("[%s] [%5s] [%-5s]", null, null, null));
    System.out.println(String.format("[%s] [%8s]", new Item("nail", 3, 0.5), new Item("saw", 1, 9.0)));
    System.out.println(String.format("[%s] [%12s]", List.of(1, 2, 3), Arrays.asList("a", null)));
    System.out.println(String.format("%s", new StringBuilder("builder")));

    System.out.println(String.format("[%c] [%c] [%c] [%3c] [%-3c]", 'x', 65, (char) 66, 'y', 'z'));
    Character none = null;
    System.out.println(String.format("[%c] [%5c]", none, none));
    System.out.println(String.format("[%b] [%b] [%b] [%b] [%b]", true, false, null, "false", 0));
    System.out.println(String.format("[%6b] [%-6b]", true, false));

    System.out.println(String.format("100%% [%5s%%]", 7));
    System.out.println(String.format("a%nb%n").equals("a\nb\n"));
    System.out.println(String.format("%s%s%s", "x", "y", "z"));
    System.out.println(String.format("%s has %d items at %.2f each", "cart", 3, 9.99));
    System.out.println(String.format("%s", "%d %s"));
    System.out.println("%s and %d".formatted("text", 5));
    System.out.println("%5s".formatted("ab").length());

    System.out.printf("no newline, ");
    System.out.printf("%s, ", "then more");
    System.out.printf("done%n");
    System.out.printf("%s%n", "a\tb");
    String format = "%d,%d;";
    for (int i = 0; i < 3; i++) System.out.printf(format, i, i * i);
    System.out.println();
    Object[] values = {"array", 1, 2.0};
    System.out.printf("%s %s %s%n", values);
    System.out.println(String.format("%s-%s", new Object[] {"p", "q"}));

    Item[] items = {new Item("hammer", 2, 12.5), new Item("screws", 1000, 0.049), new Item("very long name", 7, 1234.5)};
    System.out.printf("%-10s %6s %10s%n", "Name", "Count", "Price");
    System.out.println("-".repeat(28));
    double total = 0;
    for (Item item : items) {
        System.out.printf("%-10s %6d %10.2f%n", item.name(), item.count(), item.price());
        total += item.count() * item.price();
    }
    System.out.printf("%-10s %6s %10.2f%n", "Total", "", total);

    // The format may be put together while the program runs.
    int width = 0;
    for (Item item : items) width = Math.max(width, item.name().length());
    for (Item item : items) System.out.println(String.format("%-" + width + "s = %0" + 5 + "d", item.name(), item.count()));
    System.out.println(cell("a", 5) + cell(12, 5) + cell(1.5, 5) + cell(null, 5));

    int[][] table = new int[4][4];
    for (int r = 0; r < 4; r++) for (int c = 0; c < 4; c++) table[r][c] = (r + 1) * (c + 1) * (c % 2 == 0 ? 1 : -1);
    for (int[] row : table) {
        StringBuilder line = new StringBuilder();
        for (int v : row) line.append(String.format("%4d", v));
        System.out.println(line);
    }
    boolean ok = true;
    System.out.printf("%s is %b, %c%n", "ok", ok, ok ? 'Y' : 'N');
}
