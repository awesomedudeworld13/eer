// style: top-level
import java.util.*;
import java.util.function.*;

// Lambdas in fields, arrays, lists and maps

class Button {
    private final String label;
    private Runnable action = () -> { };
    private final List<Consumer<String>> listeners = new ArrayList<>();
    static int clicks = 0;

    Button(String label) { this.label = label; }

    Button onClick(Runnable action) {
        this.action = action;
        return this;
    }

    void listen(Consumer<String> listener) { listeners.add(listener); }

    void click() {
        clicks++;
        action.run();
        for (Consumer<String> l : listeners) l.accept(label);
    }
}

class Strategy {
    BinaryOperator<Integer> combine = (a, b) -> a + b;
    final IntPredicate accept;
    static final IntUnaryOperator PENALTY = x -> x < 0 ? x * 2 : x;

    Strategy(IntPredicate accept) { this.accept = accept; }

    int score(int... values) {
        int result = 0;
        for (int v : values) if (accept.test(v)) result = combine.apply(result, PENALTY.applyAsInt(v));
        return result;
    }
}

enum Unit {
    CELSIUS(x -> x, x -> x), FAHRENHEIT(x -> (x - 32) * 5 / 9, x -> x * 9 / 5 + 32), KELVIN(x -> x - 273.15, x -> x + 273.15);

    final DoubleUnaryOperator toCelsius;
    final DoubleUnaryOperator fromCelsius;

    Unit(DoubleUnaryOperator to, DoubleUnaryOperator from) {
        toCelsius = to;
        fromCelsius = from;
    }

    double convert(double value, Unit target) { return target.fromCelsius.applyAsDouble(toCelsius.applyAsDouble(value)); }
}

record Command(String name, String help, BiFunction<Integer, Integer, Integer> action) { }

IntBinaryOperator operator(char c) {
    return switch (c) {
        case '+' -> (a, b) -> a + b;
        case '-' -> (a, b) -> a - b;
        case '*' -> (a, b) -> a * b;
        default -> throw new IllegalArgumentException("no operator " + c);
    };
}

void main() {
    // A table of functions
    Map<String, IntBinaryOperator> operators = new TreeMap<>();
    operators.put("+", (a, b) -> a + b);
    operators.put("-", (a, b) -> a - b);
    operators.put("max", Math::max);
    operators.put("pow", (a, b) -> {
        int result = 1;
        for (int i = 0; i < b; i++) result *= a;
        return result;
    });
    for (Map.Entry<String, IntBinaryOperator> e : operators.entrySet()) {
        System.out.print(e.getKey() + ":" + e.getValue().applyAsInt(3, 4) + " ");
    }
    System.out.println(operators.get("pow").applyAsInt(2, 10) + " " + operators.containsKey("/"));
    System.out.println(operators.getOrDefault("/", (a, b) -> -1).applyAsInt(1, 2));
    operators.computeIfAbsent("mod", k -> (a, b) -> a % b);
    operators.computeIfPresent("+", (k, old) -> (a, b) -> old.applyAsInt(a, b) * 100);
    System.out.println(operators.get("mod").applyAsInt(17, 5) + " " + operators.get("+").applyAsInt(1, 2) + " "
        + operators.keySet());
    System.out.println(operator('*').applyAsInt(6, 7) + " " + operator('-').applyAsInt(6, 7));

    // Arrays
    Runnable[] steps = {() -> System.out.print("one "), () -> System.out.print("two "), null, () -> System.out.println("four")};
    for (Runnable step : steps) if (step != null) step.run();
    DoubleUnaryOperator[] functions = {x -> x, x -> x * x, x -> 1 / x, Math::sqrt};
    for (DoubleUnaryOperator f : functions) System.out.print(f.applyAsDouble(4) + " ");
    System.out.println();
    IntUnaryOperator[][] grid = new IntUnaryOperator[2][3];
    for (int r = 0; r < 2; r++) {
        for (int c = 0; c < 3; c++) {
            int row = r;
            int column = c;
            grid[r][c] = x -> x * (row + 1) + column;
        }
    }
    System.out.println(grid[0][2].applyAsInt(10) + " " + grid[1][1].applyAsInt(10));

    // Fields
    StringBuilder log = new StringBuilder();
    Button save = new Button("save").onClick(() -> log.append("saved "));
    Button quit = new Button("quit");
    save.listen(label -> log.append(label.length()).append(' '));
    save.listen(log::append);
    quit.listen(label -> save.click());
    save.click();
    quit.click();
    quit.click();
    System.out.println(log + " clicks " + Button.clicks);
    Strategy strategy = new Strategy(x -> x != 5);
    System.out.print(strategy.score(1, 5, -3, 10) + " ");
    strategy.combine = (a, b) -> a * 2 + b;
    System.out.println(strategy.score(1, 5, -3, 10) + " " + strategy.combine.apply(1, 1) + " " + Strategy.PENALTY.applyAsInt(-4));

    for (Unit from : Unit.values()) for (Unit to : Unit.values()) System.out.printf("%.2f ", from.convert(100, to));
    System.out.println();

    List<Command> commands = List.of(new Command("add", "a+b", Integer::sum),
        new Command("diff", "|a-b|", (a, b) -> Math.abs(a - b)), new Command("first", "a", (a, b) -> a));
    for (Command c : commands) System.out.print(c.name() + " " + c.help() + " = " + c.action().apply(5, 8) + "; ");
    System.out.println();

    // Work that is collected first and done later
    ArrayDeque<Runnable> tasks = new ArrayDeque<>();
    StringBuilder order = new StringBuilder();
    tasks.add(() -> {
        order.append("a");
        tasks.add(() -> order.append("d"));
        tasks.addFirst(() -> order.append("b"));
    });
    tasks.add(() -> order.append("c"));
    while (!tasks.isEmpty()) tasks.poll().run();
    System.out.println(order);

    Map<Character, UnaryOperator<String>> edits = new HashMap<>();
    edits.put('u', String::toUpperCase);
    edits.put('r', s -> new StringBuilder(s).reverse().toString());
    edits.put('d', s -> s + s);
    edits.put('x', s -> s.substring(1));
    String text = "abc";
    for (char c : "urdx?".toCharArray()) text = edits.getOrDefault(c, s -> s + "?").apply(text);
    System.out.println(text);
    boolean loud = text.length() > 3;
    UnaryOperator<String> voice = loud ? s -> s + "!" : s -> s;
    System.out.println(voice.apply("hey"));
}
