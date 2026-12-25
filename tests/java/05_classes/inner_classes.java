// style: class
// uses: inner class
import java.util.Iterator;

public class InnerClasses {
    private int total = 0;
    private final String name;

    InnerClasses(String name) { this.name = name; }

    // An object of an inner class belongs to an object of the outer class.
    class Counter {
        private int count = 0;
        private final String name;

        Counter(String name) { this.name = name; }

        void add(int n) {
            count += n;
            total += n;
        }

        String describe() { return name + " of " + InnerClasses.this.name + ": " + count + " of " + total; }

        class Undo {
            private final int amount;

            Undo(int amount) { this.amount = amount; }

            void run() {
                Counter.this.count -= amount;
                InnerClasses.this.total -= amount;
                log("undone " + amount);
            }
        }
    }

    private void log(String s) { System.out.println("[" + name + "] " + s); }

    Counter newCounter(String name) { return new Counter(name); }

    static class Numbers implements Iterable<Integer> {
        private final int[] values;

        Numbers(int... values) { this.values = values; }

        private class Forward implements Iterator<Integer> {
            private int at = 0;

            public boolean hasNext() { return at < values.length; }

            public Integer next() { return values[at++]; }
        }

        private class Backward implements Iterator<Integer> {
            private int at = values.length;

            public boolean hasNext() { return at > 0; }

            public Integer next() { return values[--at]; }
        }

        public Iterator<Integer> iterator() { return new Forward(); }

        Iterator<Integer> backward() { return new Backward(); }
    }

    static class Bank {
        private int balance = 100;

        class Card {
            private int limit = 50;

            boolean pay(int amount) {
                if (amount > limit || amount > balance) return false;
                balance -= amount;
                limit -= amount;
                return true;
            }
        }

        class GoldCard extends Card {
            GoldCard() { super.limit = 1000; }

            @Override
            boolean pay(int amount) {
                boolean done = super.pay(amount);
                if (done) balance += amount / 10;
                return done;
            }
        }
    }

    class Shadowing {
        int total = 5;

        String show(int total) { return total + " " + this.total + " " + InnerClasses.this.total; }
    }

    public static void main(String[] args) {
        InnerClasses outer = new InnerClasses("outer");
        Counter a = outer.newCounter("a");
        Counter b = outer.new Counter("b");
        a.add(5);
        b.add(10);
        a.add(1);
        System.out.println(a.describe());
        System.out.println(b.describe());
        System.out.println(a.count + b.count + " " + outer.total);

        InnerClasses other = new InnerClasses("other");
        Counter c = other.new Counter("c");
        c.add(100);
        System.out.println(c.describe() + ", outer still " + outer.total);

        Counter.Undo undo = a.new Undo(4);
        undo.run();
        undo.run();
        System.out.println(a.describe());
        c.new Undo(1).run();
        System.out.println(c.describe());

        Numbers numbers = new Numbers(3, 1, 4, 1, 5);
        for (int x : numbers) System.out.print(x + " ");
        System.out.println();
        for (int x : numbers) for (int y : numbers) if (x < y) System.out.print(x + "" + y + " ");
        System.out.println();
        Iterator<Integer> it = numbers.backward();
        while (it.hasNext()) System.out.print(it.next() + " ");
        System.out.println();

        Bank bank = new Bank();
        Bank.Card card = bank.new Card();
        Bank.Card gold = bank.new GoldCard();
        System.out.println(card.pay(30) + " " + card.pay(30) + " " + gold.pay(50) + " " + gold.pay(50) + " " + bank.balance);
        System.out.println(outer.new Shadowing().show(9));

        // Every round makes its own object with its own captured outer object.
        Counter[] counters = new Counter[3];
        for (int i = 0; i < 3; i++) counters[i] = new InnerClasses("n" + i).new Counter("c" + i);
        for (Counter each : counters) each.add(each.name.charAt(1) - '0');
        for (Counter each : counters) System.out.println(each.describe());
    }
}
