// style: class
public class SuperCalls {
    static class Account {
        protected double balance;
        protected final String owner;

        Account(String owner, double balance) {
            this.owner = owner;
            this.balance = balance;
        }

        void withdraw(double amount) {
            if (amount > limit()) {
                System.out.println("  refused " + amount);
                return;
            }
            balance -= amount;
            System.out.println("  withdrew " + amount);
        }

        double limit() { return balance; }

        String describe() { return owner + " has " + balance; }

        @Override
        public String toString() { return "Account[" + describe() + "]"; }
    }

    static class Checking extends Account {
        private final double overdraft;

        Checking(String owner, double balance, double overdraft) {
            super(owner.trim(), balance);
            this.overdraft = overdraft;
        }

        @Override
        double limit() { return super.limit() + overdraft; }

        @Override
        String describe() { return super.describe() + ", overdraft " + overdraft; }
    }

    static class Premium extends Checking {
        private int gifts = 0;

        Premium(String owner) { super(owner, 1000, 500); }

        // Skips a generation: Checking does not override withdraw.
        @Override
        void withdraw(double amount) {
            System.out.println("  premium");
            super.withdraw(amount);
            gifts++;
        }

        @Override
        double limit() { return super.limit() * 2; }

        @Override
        String describe() { return super.describe() + ", gifts " + gifts; }

        @Override
        public String toString() { return "Premium " + super.toString(); }
    }

    static class First {
        String chain() { return "First"; }
        String path(int n) { return n == 0 ? "end" : "F" + path(n - 1); }
    }

    static class Second extends First {
        @Override String chain() { return "Second>" + super.chain(); }
        @Override String path(int n) { return "S" + super.path(n); }
    }

    static class Third extends Second { }

    static class Fourth extends Third {
        @Override String chain() { return "Fourth>" + super.chain(); }
        @Override String path(int n) { return "4" + super.path(n); }
        String parentOnly() { return super.chain(); }
    }

    static class Counter {
        int added = 0;

        void add(int x) { added++; }

        void addAll(int... xs) { for (int x : xs) add(x); }
    }

    // The inherited addAll calls the overridden add, so everything is counted twice.
    static class CountingCounter extends Counter {
        int counted = 0;

        @Override
        void add(int x) {
            counted++;
            super.add(x);
        }

        @Override
        void addAll(int... xs) {
            counted += xs.length;
            super.addAll(xs);
        }
    }

    static class Person {
        String name;

        Person(String name) { this.name = name; }

        String greet(String other) { return "Hello " + other + ", I am " + name; }
    }

    static class Pirate extends Person {
        Pirate(String name) { super("Captain " + name); }

        @Override
        String greet(String other) { return super.greet(other.toUpperCase()).replace("Hello", "Ahoy") + "!"; }

        String rename(String newName) {
            String old = super.name;
            super.name = newName;
            return old + " is now " + this.name;
        }
    }

    public static void main(String[] args) {
        Account[] accounts = {new Account("Ann", 100), new Checking(" Bob ", 100, 50), new Premium("Cid")};
        for (Account a : accounts) {
            System.out.println(a);
            a.withdraw(120);
            a.withdraw(2500);
            System.out.println("  " + a.describe() + ", limit " + a.limit());
        }

        First[] chain = {new First(), new Second(), new Third(), new Fourth()};
        for (First f : chain) System.out.println(f.chain() + " " + f.path(2));
        System.out.println(new Fourth().parentOnly());

        CountingCounter counter = new CountingCounter();
        counter.addAll(1, 2, 3);
        System.out.println("added " + counter.added + ", counted " + counter.counted);

        Pirate pirate = new Pirate("Hook");
        System.out.println(pirate.greet("Peter"));
        System.out.println(pirate.rename("Smee") + ", " + pirate.greet("you"));
    }
}
