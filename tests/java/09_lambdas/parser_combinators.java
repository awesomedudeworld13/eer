// style: top-level
// uses: wildcard
import java.util.*;
import java.util.function.*;

// Small parsers that are combined into larger ones. Nearly everything here is a generic lambda.

record Result<T>(T value, int next) { }

interface Parser<T> {
    // Returns null when the text does not fit.
    Result<T> parse(String text, int at);

    default <R> Parser<R> map(Function<T, R> f) {
        return (text, at) -> {
            Result<T> r = parse(text, at);
            return r == null ? null : new Result<>(f.apply(r.value()), r.next());
        };
    }

    default Parser<T> or(Parser<T> other) {
        return (text, at) -> {
            Result<T> r = parse(text, at);
            return r != null ? r : other.parse(text, at);
        };
    }

    default <U, R> Parser<R> then(Parser<U> second, BiFunction<T, U, R> join) {
        return (text, at) -> {
            Result<T> a = parse(text, at);
            if (a == null) return null;
            Result<U> b = second.parse(text, a.next());
            return b == null ? null : new Result<>(join.apply(a.value(), b.value()), b.next());
        };
    }

    default Parser<List<T>> many() {
        return (text, at) -> {
            List<T> values = new ArrayList<>();
            int position = at;
            while (true) {
                Result<T> r = parse(text, position);
                if (r == null) return new Result<>(values, position);
                values.add(r.value());
                position = r.next();
            }
        };
    }

    default Parser<List<T>> separatedBy(char c) {
        Parser<T> next = Parser.is(c).then(this, (comma, t) -> t);
        return then(next.many(), (first, rest) -> {
            List<T> all = new ArrayList<>();
            all.add(first);
            all.addAll(rest);
            return all;
        });
    }

    static Parser<Character> one(Predicate<Character> test) {
        return (text, at) -> at < text.length() && test.test(text.charAt(at)) ? new Result<>(text.charAt(at), at + 1) : null;
    }

    static Parser<Character> is(char c) { return one(x -> x == c); }

    static <T> Parser<T> lazy(Supplier<Parser<T>> later) { return (text, at) -> later.get().parse(text, at); }

    static <T> Parser<T> inside(char open, Parser<T> inner, char close) {
        return is(open).then(inner, (o, t) -> t).then(is(close), (t, c) -> t);
    }
}

Parser<Integer> number() {
    return Parser.one(Character::isDigit).many().then(success(0), (digits, zero) -> digits)
        .map(digits -> {
            int n = 0;
            for (char c : digits) n = n * 10 + (c - '0');
            return digits.isEmpty() ? null : n;
        });
}

<T> Parser<T> success(T value) {
    return (text, at) -> new Result<>(value, at);
}

// a op b op c, worked out from the left
Parser<Integer> chain(Parser<Integer> operand, Map<Character, IntBinaryOperator> operators) {
    return (text, at) -> {
        Result<Integer> left = operand.parse(text, at);
        while (left != null && left.next() < text.length() && operators.containsKey(text.charAt(left.next()))) {
            IntBinaryOperator op = operators.get(text.charAt(left.next()));
            Result<Integer> right = operand.parse(text, left.next() + 1);
            if (right == null) return null;
            left = new Result<>(op.applyAsInt(left.value(), right.value()), right.next());
        }
        return left;
    };
}

Parser<Integer> expression = null;

String show(Parser<?> parser, String text) {
    Result<?> r = parser.parse(text, 0);
    return r == null ? "no match" : r.value() + (r.next() < text.length() ? " and rest " + text.substring(r.next()) : "");
}

void main() {
    Parser<Character> letter = Parser.one(Character::isLetter);
    Parser<String> word = letter.then(letter.many(), (first, rest) -> {
        StringBuilder sb = new StringBuilder().append(first);
        for (char c : rest) sb.append(c);
        return sb.toString();
    });
    System.out.println(show(letter, "abc") + ", " + show(letter, "1") + ", " + show(word, "hello world") + ", " + show(word, ""));
    System.out.println(show(number(), "123") + ", " + show(number(), "12ab") + ", " + show(Parser.is('x').many(), "xxxy"));

    Parser<String> value = word.or(number().map(n -> "#" + n));
    System.out.println(show(value, "abc") + ", " + show(value, "42") + ", " + show(value.separatedBy(','), "a,1,b,22"));
    Parser<Map<String, Integer>> settings = word.then(Parser.is('=').then(number(), (e, n) -> n), (k, v) -> Map.entry(k, v))
        .separatedBy(';').map(entries -> {
            Map<String, Integer> map = new TreeMap<>();
            for (Map.Entry<String, Integer> e : entries) map.put(e.getKey(), e.getValue());
            return map;
        });
    System.out.println(show(settings, "width=20;height=5;depth=1"));

    Parser<Integer> factor = Parser.inside('(', Parser.lazy(() -> expression), ')').or(number());
    Parser<Integer> term = chain(factor, Map.of('*', (a, b) -> a * b, '/', (a, b) -> a / b));
    expression = chain(term, Map.of('+', (a, b) -> a + b, '-', (a, b) -> a - b));
    for (String s : new String[] {"1+2*3", "(1+2)*3", "20-5-5", "100/5/2", "2*(3+4*(5-1))", "((7))", "1+2)"}) {
        System.out.println(s + " = " + show(expression, s));
    }
}
