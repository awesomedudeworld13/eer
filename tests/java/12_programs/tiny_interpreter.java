// style: class
import java.util.*;

// A small language with variables, if, while, functions and print. The program is parsed into a tree and then run.
public class TinyInterpreter {
    sealed interface Expr permits Num, Text, Name, Op, Not, CallFunction { }

    record Num(long value) implements Expr { }

    record Text(String value) implements Expr { }

    record Name(String name) implements Expr { }

    record Op(String op, Expr left, Expr right) implements Expr { }

    record Not(Expr inner) implements Expr { }

    record CallFunction(String name, List<Expr> arguments) implements Expr { }

    sealed interface Stmt permits Let, Print, If, While, Return, Function, Do { }

    record Let(String name, Expr value) implements Stmt { }

    record Print(Expr value) implements Stmt { }

    record If(Expr condition, List<Stmt> then, List<Stmt> otherwise) implements Stmt { }

    record While(Expr condition, List<Stmt> body) implements Stmt { }

    record Return(Expr value) implements Stmt { }

    record Function(String name, List<String> parameters, List<Stmt> body) implements Stmt { }

    record Do(Expr value) implements Stmt { }

    static class ScriptError extends RuntimeException {
        ScriptError(String message) { super(message); }
    }

    // Leaves a function from any depth of nested blocks
    static class ReturnSignal extends RuntimeException {
        final Object value;

        ReturnSignal(Object value) {
            super("return outside of a function");
            this.value = value;
        }
    }

    static class Parser {
        private final List<String> tokens = new ArrayList<>();
        private int at = 0;

        Parser(String source) {
            int i = 0;
            while (i < source.length()) {
                char c = source.charAt(i);
                int start = i;
                if (Character.isWhitespace(c)) {
                    i++;
                    continue;
                }
                if (c == '"') {
                    i = source.indexOf('"', i + 1) + 1;
                } else if (Character.isLetterOrDigit(c)) {
                    while (i < source.length() && Character.isLetterOrDigit(source.charAt(i))) i++;
                } else {
                    boolean two = "=!<>&|".indexOf(c) >= 0 && i + 1 < source.length() && "=&|".indexOf(source.charAt(i + 1)) >= 0;
                    i += two ? 2 : 1;
                }
                tokens.add(source.substring(start, i));
            }
            tokens.add("<end>");
        }

        private String peek() { return tokens.get(at); }

        private boolean accept(String token) {
            if (!peek().equals(token)) return false;
            at++;
            return true;
        }

        private void expect(String token) {
            if (!accept(token)) throw new ScriptError("expected " + token + " but found " + peek());
        }

        List<Stmt> program() {
            List<Stmt> statements = new ArrayList<>();
            while (!peek().equals("<end>")) statements.add(statement());
            return statements;
        }

        private List<Stmt> block() {
            expect("{");
            List<Stmt> statements = new ArrayList<>();
            while (!accept("}")) {
                if (peek().equals("<end>")) throw new ScriptError("a block is not closed");
                statements.add(statement());
            }
            return statements;
        }

        private Stmt statement() {
            String first = tokens.get(at++);
            switch (first) {
                case "print" -> { return new Print(endOfLine(expression(0))); }
                case "return" -> { return new Return(endOfLine(expression(0))); }
                case "while" -> { return new While(expression(0), block()); }
                case "if" -> {
                    Expr condition = expression(0);
                    List<Stmt> then = block();
                    if (!accept("else")) return new If(condition, then, List.of());
                    return new If(condition, then, peek().equals("if") ? List.of(statement()) : block());
                }
                case "fun" -> {
                    String name = tokens.get(at++);
                    expect("(");
                    List<String> parameters = new ArrayList<>();
                    while (!accept(")")) {
                        parameters.add(tokens.get(at++));
                        accept(",");
                    }
                    return new Function(name, parameters, block());
                }
                default -> {
                    if (accept("=")) return new Let(first, endOfLine(expression(0)));
                    at--;
                    return new Do(endOfLine(expression(0)));
                }
            }
        }

        private <T> T endOfLine(T t) {
            expect(";");
            return t;
        }

        private static int strength(String op) {
            return switch (op) {
                case "||" -> 1;
                case "&&" -> 2;
                case "==", "!=" -> 3;
                case "<", ">", "<=", ">=" -> 4;
                case "+", "-" -> 5;
                case "*", "/", "%" -> 6;
                default -> 0;
            };
        }

        private Expr expression(int weakest) {
            Expr left = atom();
            while (strength(peek()) > weakest) {
                String op = tokens.get(at++);
                left = new Op(op, left, expression(strength(op)));
            }
            return left;
        }

        private Expr atom() {
            String t = tokens.get(at++);
            char c = t.charAt(0);
            if (t.equals("(")) {
                Expr inner = expression(0);
                expect(")");
                return inner;
            }
            if (t.equals("!")) return new Not(atom());
            if (t.equals("-")) return new Op("-", new Num(0), atom());
            if (c == '"') return new Text(t.substring(1, t.length() - 1));
            if (Character.isDigit(c)) return new Num(Long.parseLong(t));
            if (!Character.isLetter(c)) throw new ScriptError("unexpected " + t);
            if (!accept("(")) return new Name(t);
            List<Expr> arguments = new ArrayList<>();
            while (!accept(")")) {
                arguments.add(expression(0));
                accept(",");
            }
            return new CallFunction(t, arguments);
        }
    }

    static class Machine {
        private final Map<String, Function> functions = new HashMap<>();
        private final Deque<Map<String, Object>> frames = new ArrayDeque<>();
        private final StringBuilder output = new StringBuilder();
        private long steps = 0;

        Machine() { frames.push(new TreeMap<>()); }

        void run(List<Stmt> statements) {
            for (Stmt s : statements) run(s);
        }

        private void countStep() {
            if (++steps > 100_000) throw new ScriptError("too many steps");
        }

        private void run(Stmt s) {
            countStep();
            switch (s) {
                case Let let -> frames.peek().put(let.name(), value(let.value()));
                case Print p -> output.append(value(p.value())).append('\n');
                case If(Expr test, List<Stmt> then, List<Stmt> otherwise) -> run(isTrue(value(test)) ? then : otherwise);
                case While w -> {
                    while (isTrue(value(w.condition()))) {
                        countStep();
                        run(w.body());
                    }
                }
                case Return r -> throw new ReturnSignal(value(r.value()));
                case Function f -> functions.put(f.name(), f);
                case Do(Expr e) -> value(e);
            }
        }

        private static boolean isTrue(Object value) {
            return value instanceof Long n ? n != 0 : !value.equals("");
        }

        private static long number(Object value) {
            if (value instanceof Long n) return n;
            throw new ScriptError("not a number: " + value);
        }

        private Object value(Expr e) {
            return switch (e) {
                case Num n -> n.value();
                case Text t -> t.value();
                case Name n -> {
                    Object v = frames.peek().get(n.name());
                    if (v == null) v = frames.peekLast().get(n.name());
                    if (v == null) throw new ScriptError("unknown name " + n.name());
                    yield v;
                }
                case Not(Expr inner) -> isTrue(value(inner)) ? 0L : 1L;
                case Op(String op, Expr l, Expr r) when op.equals("&&") -> isTrue(value(l)) ? value(r) : 0L;
                case Op(String op, Expr l, Expr r) when op.equals("||") -> {
                    Object left = value(l);
                    yield isTrue(left) ? left : value(r);
                }
                case Op o -> operate(o.op(), value(o.left()), value(o.right()));
                case CallFunction c -> call(c);
            };
        }

        private Object operate(String op, Object a, Object b) {
            if (op.equals("+") && (a instanceof String || b instanceof String)) return "" + a + b;
            if (op.equals("==")) return a.equals(b) ? 1L : 0L;
            if (op.equals("!=")) return a.equals(b) ? 0L : 1L;
            long x = number(a);
            long y = number(b);
            if (y == 0 && (op.equals("/") || op.equals("%"))) throw new ScriptError("division of " + x + " by zero");
            return switch (op) {
                case "+" -> x + y;
                case "-" -> x - y;
                case "*" -> x * y;
                case "/" -> x / y;
                case "%" -> x % y;
                case "<" -> x < y ? 1L : 0L;
                case ">" -> x > y ? 1L : 0L;
                case "<=" -> x <= y ? 1L : 0L;
                case ">=" -> x >= y ? 1L : 0L;
                default -> throw new ScriptError("operator " + op);
            };
        }

        private Object call(CallFunction c) {
            Function f = functions.get(c.name());
            if (f == null) throw new ScriptError("unknown function " + c.name());
            if (f.parameters().size() != c.arguments().size()) {
                throw new ScriptError(c.name() + " takes " + f.parameters().size() + " values, not " + c.arguments().size());
            }
            Map<String, Object> frame = new TreeMap<>();
            for (int i = 0; i < c.arguments().size(); i++) frame.put(f.parameters().get(i), value(c.arguments().get(i)));
            frames.push(frame);
            try {
                run(f.body());
                return 0L;
            } catch (ReturnSignal signal) {
                return signal.value;
            } finally {
                frames.pop();
            }
        }
    }

    static void execute(String title, String source) {
        Machine machine = new Machine();
        String end = "";
        try {
            machine.run(new Parser(source).program());
        } catch (ScriptError | ReturnSignal e) {
            end = "error: " + e.getMessage() + "\n";
        }
        System.out.print("-- " + title + "\n" + machine.output + end);
        System.out.println(machine.steps + " steps, " + machine.frames.size() + " frame, names " + machine.frames.peek());
    }

    public static void main(String[] args) {
        execute("loop", """
            sum = 0; i = 1;
            while i <= 10 {
                if i % 2 == 0 { sum = sum + i; } else if i == 7 { print "seven"; } else { sum = sum - 1; }
                i = i + 1;
            }
            print "sum " + sum;
            print 2 + 3 * 4 - 10 / 2 - 1;
            print (2 + 3) * -4;
            """);
        execute("functions", """
            fun fib(n) { if n < 2 { return n; } return fib(n - 1) + fib(n - 2); }
            fun gcd(a, b) { while b != 0 { t = a % b; a = b; b = t; } return a; }
            fun stars(n) { s = ""; while n > 0 { s = s + "*"; n = n - 1; } return s; }
            fun nothing() { }
            print fib(15);
            print gcd(1071, 462) + " " + stars(5) + " " + nothing();
            """);
        execute("logic", """
            fun noisy(x) { calls = 1; print "noisy " + x; return x; }
            print noisy(0) && noisy(1);
            print noisy(2) || noisy(3);
            print !(1 < 2) || "text";
            print 1 == 1 && "a" != "b";
            """);
        execute("primes", """
            n = 2; found = "";
            while n < 40 {
                d = 2; prime = 1;
                while d * d <= n && prime { if n % d == 0 { prime = 0; } d = d + 1; }
                if prime { found = found + n + " "; }
                n = n + 1;
            }
            print found;
            """);
        String[] broken = {"print 1 / (2 - 2);", "print missing;", "x = 1", "f(1);", "fun f(a) { return a; } print f();",
            "print \"a\" * 2;", "while 1 { }", "return 5;", "if 1 { print 1;", "print );"};
        for (String b : broken) execute(b, b);
    }
}
