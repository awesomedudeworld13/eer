// style: class
// uses: static initialiser block
import java.util.*;
import java.util.function.DoubleBinaryOperator;
import java.util.function.DoubleUnaryOperator;

// Parses formulas into a tree, prints the tree and works out its value.
public class ExpressionEvaluator {
    static class SyntaxError extends RuntimeException {
        final int position;

        SyntaxError(String message, int position) {
            super(message + " at " + position);
            this.position = position;
        }
    }

    static abstract class Node {
        abstract double value(Map<String, Double> variables);

        abstract String show();

        boolean isConstant() { return false; }

        Node simplify() { return this; }

        double value() { return value(new HashMap<>()); }
    }

    static class Constant extends Node {
        private final double number;

        Constant(double number) { this.number = number; }

        double value(Map<String, Double> variables) { return number; }

        String show() { return number == (long) number ? "" + (long) number : "" + number; }

        @Override
        boolean isConstant() { return true; }
    }

    static class Variable extends Node {
        private final String name;

        Variable(String name) { this.name = name; }

        double value(Map<String, Double> variables) {
            Double v = variables.get(name);
            if (v == null) throw new NoSuchElementException("unknown variable " + name);
            return v;
        }

        String show() { return name; }
    }

    static class Binary extends Node {
        private static final Map<Character, DoubleBinaryOperator> OPERATORS = new HashMap<>();

        static {
            OPERATORS.put('+', (a, b) -> a + b);
            OPERATORS.put('-', (a, b) -> a - b);
            OPERATORS.put('*', (a, b) -> a * b);
            OPERATORS.put('/', (a, b) -> a / b);
            OPERATORS.put('%', (a, b) -> a % b);
            OPERATORS.put('^', (a, b) -> {
                double result = 1;
                for (int i = 0; i < Math.abs(b); i++) result *= a;
                return b < 0 ? 1 / result : result;
            });
        }

        private final char operator;
        private final Node left;
        private final Node right;

        Binary(char operator, Node left, Node right) {
            this.operator = operator;
            this.left = left;
            this.right = right;
        }

        double value(Map<String, Double> variables) {
            return OPERATORS.get(operator).applyAsDouble(left.value(variables), right.value(variables));
        }

        String show() { return "(" + left.show() + " " + operator + " " + right.show() + ")"; }

        @Override
        Node simplify() {
            Node l = left.simplify();
            Node r = right.simplify();
            if (l.isConstant() && r.isConstant()) return new Constant(new Binary(operator, l, r).value());
            boolean rightZero = r.isConstant() && r.value() == 0;
            boolean rightOne = r.isConstant() && r.value() == 1;
            if (rightZero && (operator == '+' || operator == '-')) return l;
            if (rightZero && operator == '*') return r;
            if (rightOne && (operator == '*' || operator == '/' || operator == '^')) return l;
            return new Binary(operator, l, r);
        }
    }

    static class Call extends Node {
        private final String name;
        private final DoubleUnaryOperator function;
        private final Node argument;

        Call(String name, DoubleUnaryOperator function, Node argument) {
            this.name = name;
            this.function = function;
            this.argument = argument;
        }

        double value(Map<String, Double> variables) { return function.applyAsDouble(argument.value(variables)); }

        String show() { return argument instanceof Binary ? name + argument.show() : name + "(" + argument.show() + ")"; }

        @Override
        Node simplify() {
            Node a = argument.simplify();
            return a.isConstant() ? new Constant(function.applyAsDouble(a.value())) : new Call(name, function, a);
        }
    }

    static class Parser {
        private static final Map<String, DoubleUnaryOperator> FUNCTIONS
            = Map.of("sqrt", Math::sqrt, "abs", Math::abs, "neg", x -> -x, "floor", Math::floor);
        private final String text;
        private int at = 0;

        Parser(String text) { this.text = text; }

        Node parse() {
            Node n = sum();
            if (peek() != 0) throw new SyntaxError("unexpected '" + peek() + "'", at);
            return n;
        }

        private char peek() {
            while (at < text.length() && text.charAt(at) == ' ') at++;
            return at < text.length() ? text.charAt(at) : 0;
        }

        private boolean accept(char c) {
            if (peek() != c) return false;
            at++;
            return true;
        }

        private Node sum() {
            Node left = product();
            while (peek() == '+' || peek() == '-') left = new Binary(text.charAt(at++), left, product());
            return left;
        }

        private Node product() {
            Node left = unary();
            while (peek() == '*' || peek() == '/' || peek() == '%') left = new Binary(text.charAt(at++), left, unary());
            return left;
        }

        private Node unary() {
            if (accept('-')) return new Binary('-', new Constant(0), unary());
            return power();
        }

        // 2^3^2 is 2^(3^2).
        private Node power() {
            Node base = atom();
            return accept('^') ? new Binary('^', base, unary()) : base;
        }

        private Node atom() {
            char c = peek();
            int start = at;
            if (accept('(')) {
                Node inner = sum();
                if (!accept(')')) throw new SyntaxError("missing )", at);
                return inner;
            }
            if (Character.isDigit(c) || c == '.') {
                while (at < text.length() && (Character.isDigit(text.charAt(at)) || text.charAt(at) == '.')) at++;
                return new Constant(Double.parseDouble(text.substring(start, at)));
            }
            if (Character.isLetter(c)) {
                while (at < text.length() && Character.isLetterOrDigit(text.charAt(at))) at++;
                String name = text.substring(start, at);
                if (peek() != '(') return new Variable(name);
                if (!FUNCTIONS.containsKey(name)) throw new SyntaxError("unknown function " + name, start);
                at++;
                Node argument = sum();
                if (!accept(')')) throw new SyntaxError("missing )", at);
                return new Call(name, FUNCTIONS.get(name), argument);
            }
            throw new SyntaxError(c == 0 ? "unexpected end" : "unexpected '" + c + "'", at);
        }
    }

    public static void main(String[] args) {
        Map<String, Double> variables = new HashMap<>();
        variables.put("x", 3.0);
        variables.put("rate", 0.25);
        String[] formulas = {"1 + 2 * 3", "(1 + 2) * 3", "10 - 4 - 3", "2 ^ 3 ^ 2", "-2 ^ 2", "7 % 4 + .5", "x * x - 1",
            "100 * (1 + rate) ^ 2", "sqrt(16) + abs(2 - 5) * neg(1)", "1 / 0", "0 / 0", "2 ^ -2", "--x",
            "floor(x / 2) * (1 + 0)", "x + 0 * 5 + 2 * 3"};
        for (String f : formulas) {
            Node n = new Parser(f).parse();
            System.out.println(f + " = " + n.value(variables) + "   " + n.show() + "   " + n.simplify().show());
        }
        for (String f : new String[] {"1 +", "(1 + 2", "1 2", "foo(1)", "3 * * 4", "", "y + 1", "1..2 + 1"}) {
            try {
                System.out.println(f + " = " + new Parser(f).parse().value(variables));
            } catch (SyntaxError e) {
                System.out.println("[" + f + "] " + e.getMessage() + ", column " + (e.position + 1));
            } catch (NoSuchElementException | NumberFormatException e) {
                System.out.println("[" + f + "] " + e.getMessage());
            }
        }
        Node curve = new Parser("x^2 - 2*x + 1").parse();
        StringBuilder table = new StringBuilder();
        for (double x = -1; x <= 2; x += 0.5) {
            variables.put("x", x);
            table.append(x).append(':').append(curve.value(variables)).append(' ');
        }
        System.out.println(table.toString().trim());
    }
}
