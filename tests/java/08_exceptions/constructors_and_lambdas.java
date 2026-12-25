// style: class
import java.util.*;
import java.util.function.*;

// Exceptions out of constructors, field initialisers and lambdas.
public class ConstructorsAndLambdas {
    static List<String> log = new ArrayList<>();

    static class Part {
        static int alive = 0;
        final int size;

        Part(int size) {
            alive++;
            if (size < 0) throw new IllegalArgumentException("size " + size);
            this.size = size;
            log.add("part " + size);
        }
    }

    static class Parent {
        Parent(boolean fail) {
            log.add("Parent");
            if (fail) throw new IllegalStateException("parent failed");
        }
    }

    static class Child extends Parent {
        final Part part = new Part(7);

        Child(boolean fail) {
            super(fail);
            log.add("Child");
        }
    }

    static class Lazy {
        final int number;
        final Part part = new Part(limit);
        static int limit = 1;

        Lazy(String s) { number = Integer.parseInt(s); }
    }

    interface Reader {
        String read(String name) throws Missing;
    }

    static class Missing extends Exception {
        Missing(String name) { super(name + " is missing"); }
    }

    static Supplier<String> unchecked(Reader reader, String name) {
        return () -> {
            try {
                return reader.read(name);
            } catch (Missing e) {
                throw new RuntimeException("wrapped", e);
            }
        };
    }

    static <T> T orElse(Supplier<T> action, T fallback) {
        try {
            return action.get();
        } catch (RuntimeException e) {
            return fallback;
        }
    }

    static <T> Optional<T> attempt(Supplier<T> action) {
        try {
            return Optional.of(action.get());
        } catch (RuntimeException e) {
            log.add(e.getMessage());
            return Optional.empty();
        }
    }

    static String takeLog() {
        String s = log.toString();
        log.clear();
        return s;
    }

    public static void main(String[] args) {
        Part part = new Part(1);
        try {
            part = new Part(-1);
        } catch (IllegalArgumentException e) {
            System.out.println(e.getMessage() + ", part still " + part.size + ", made " + Part.alive);
        }
        takeLog();

        new Child(false);
        System.out.println(takeLog());
        Child child = null;
        try {
            child = new Child(true);
        } catch (IllegalStateException e) {
            System.out.println(e.getMessage() + " " + takeLog() + " " + (child == null));
        }
        try {
            new Lazy("x");
        } catch (NumberFormatException e) {
            System.out.println("the field was made first: " + takeLog());
        }
        Lazy.limit = -1;
        try {
            new Lazy("x");
        } catch (NumberFormatException e) {
            System.out.println("never");
        } catch (IllegalArgumentException e) {
            System.out.println("now the field fails first: " + e.getMessage());
        }

        Reader reader = name -> {
            if (name.isEmpty()) throw new Missing("name");
            return "content of " + name;
        };
        try {
            System.out.println(reader.read("a"));
            System.out.println(reader.read(""));
        } catch (Missing e) {
            System.out.println(e.getMessage());
        }
        System.out.println(unchecked(reader, "b").get());
        try {
            unchecked(reader, "").get();
        } catch (RuntimeException e) {
            System.out.println(e.getMessage() + ": " + e.getCause().getMessage());
        }

        System.out.println(orElse(() -> Integer.parseInt("12"), 0) + " " + orElse(() -> Integer.parseInt("zz"), -1) + " "
            + orElse(() -> "abc".substring(5), "none"));
        System.out.println(attempt(() -> 6 / 2).isPresent() + " " + attempt(() -> 6 / Integer.parseInt("0")).isPresent() + " "
            + takeLog());

        // The loop inside forEach ends where the exception was thrown.
        List<Integer> seen = new ArrayList<>();
        try {
            List.of(1, 2, 3, 4).forEach(x -> {
                if (x == 3) throw new RuntimeException("three");
                seen.add(x);
            });
        } catch (RuntimeException e) {
            System.out.println(e.getMessage() + " after " + seen);
        }
        Function<Integer, Integer> half = x -> {
            if (x % 2 != 0) throw new ArithmeticException(x + " is odd");
            return x / 2;
        };
        int n = 48;
        try {
            while (true) n = half.andThen(x -> x).apply(n);
        } catch (ArithmeticException e) {
            System.out.println(e.getMessage() + ", n " + n);
        }

        Runnable cleanup = () -> log.add("cleanup");
        Consumer<Runnable> guarded = r -> {
            try {
                r.run();
            } catch (IllegalStateException e) {
                log.add("handled " + e.getMessage());
            } finally {
                cleanup.run();
            }
        };
        guarded.accept(() -> log.add("fine"));
        guarded.accept(() -> { throw new IllegalStateException("bad"); });
        try {
            guarded.accept(() -> { throw new UnsupportedOperationException("worse"); });
        } catch (UnsupportedOperationException e) {
            log.add("outside " + e.getMessage());
        }
        System.out.println(takeLog());

        Map<String, Integer> cache = new HashMap<>();
        try {
            cache.computeIfAbsent("k", k -> { throw new IllegalStateException("no value for " + k); });
        } catch (IllegalStateException e) {
            System.out.println(e.getMessage() + ", size " + cache.size());
        }
        Comparator<String> picky = (x, y) -> {
            if (x.isEmpty() || y.isEmpty()) throw new IllegalArgumentException("empty word");
            return x.compareTo(y);
        };
        try {
            Collections.max(List.of("a", "", "b"), picky);
        } catch (IllegalArgumentException e) {
            System.out.println(e.getMessage());
        }
    }
}
