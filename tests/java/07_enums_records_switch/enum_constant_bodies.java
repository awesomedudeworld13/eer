// style: top-level
// Constants with methods of their own.

enum Operation {
    PLUS("+") {
        @Override
        double apply(double a, double b) { return a + b; }
    },
    MINUS("-") {
        @Override
        double apply(double a, double b) { return a - b; }
    },
    TIMES("*") {
        @Override
        double apply(double a, double b) { return a * b; }

        @Override
        int priority() { return 2; }
    },
    POWER("^") {
        private int calls = 0;

        @Override
        double apply(double a, double b) {
            calls++;
            double result = 1;
            for (int i = 0; i < b; i++) result *= a;
            return result;
        }

        @Override
        int priority() { return 3; }

        @Override
        public String toString() { return super.toString() + " used " + calls + " times"; }
    };

    private final String symbol;

    Operation(String symbol) { this.symbol = symbol; }

    abstract double apply(double a, double b);

    int priority() { return 1; }

    @Override
    public String toString() { return symbol; }

    static Operation of(char c) {
        for (Operation o : values()) if (o.symbol.charAt(0) == c) return o;
        return null;
    }
}

interface Rule {
    boolean allows(int n);
}

enum Filter implements Rule {
    ALL,
    EVEN {
        @Override
        public boolean allows(int n) { return n % 2 == 0; }
    },
    PRIME {
        @Override
        public boolean allows(int n) {
            for (int i = 2; i * i <= n; i++) if (n % i == 0) return false;
            return n > 1;
        }
    },
    NONE {
        @Override
        public boolean allows(int n) { return !ALL.allows(n); }
    };

    @Override
    public boolean allows(int n) { return true; }

    int count(int limit) {
        int count = 0;
        for (int i = 0; i < limit; i++) if (allows(i)) count++;
        return count;
    }
}

enum Animal {
    DOG("woof") {
        @Override
        String speak() { return super.speak().toUpperCase() + "!"; }
    },
    CAT("meow"),
    FISH(null) {
        @Override
        String speak() { return "..."; }
    };

    private final String sound;

    Animal(String sound) { this.sound = sound; }

    String speak() { return sound; }
}

enum Phase {
    SOLID {
        Phase next() { return LIQUID; }
    },
    LIQUID {
        Phase next() { return GAS; }
    },
    GAS {
        Phase next() { return this; }
    };

    abstract Phase next();
}

int calculate(String text) {
    double result = text.charAt(0) - '0';
    for (int i = 1; i < text.length(); i += 2) result = Operation.of(text.charAt(i)).apply(result, text.charAt(i + 1) - '0');
    return (int) result;
}

void main() {
    for (Operation o : Operation.values()) {
        System.out.println(o.name() + " " + o + " " + o.apply(6, 3) + " priority " + o.priority() + " at " + o.ordinal());
    }
    System.out.println(calculate("2+3*4") + " " + calculate("2^9-1") + " " + Operation.of('^') + " " + Operation.of('?'));
    System.out.println(Operation.valueOf("TIMES").apply(7, 6) + " " + (Operation.of('*') == Operation.TIMES));
    Object o = Operation.PLUS;
    System.out.println((o instanceof Operation) + " " + Operation.PLUS.equals(Operation.of('+')) + " "
        + Operation.PLUS.compareTo(Operation.TIMES));

    for (Filter f : Filter.values()) System.out.print(f + " " + f.count(50) + " " + f.allows(9) + ", ");
    System.out.println();
    Rule rule = Filter.EVEN;
    System.out.println(rule.allows(4) + " " + rule.allows(5) + " " + rule);

    for (Animal a : Animal.values()) System.out.print(a + " says " + a.speak() + ", ");
    System.out.println();
    for (Phase p = Phase.SOLID; ; p = p.next()) {
        System.out.print(p + " ");
        if (p == p.next()) break;
    }
    System.out.println();

    // A switch works on constants with bodies too.
    for (Operation op : Operation.values()) {
        switch (op) {
            case PLUS, MINUS -> System.out.print("line ");
            case TIMES -> System.out.print("dot ");
            case POWER -> System.out.print("raised ");
        }
    }
    System.out.println();
}
