// style: class
// uses: inner class
import java.util.*;

// Customers of a shop with several counters. Events are handled in the order of their time.
public class EventSimulation {
    static abstract class Event implements Comparable<Event> {
        private static int created = 0;
        final int time;
        private final int number = created++;

        Event(int time) { this.time = time; }

        abstract void happen();

        @Override
        public int compareTo(Event o) {
            return time != o.time ? Integer.compare(time, o.time) : Integer.compare(number, o.number);
        }
    }

    static class Generator {
        private int state;

        Generator(int seed) { state = seed; }

        int next(int from, int to) {
            state ^= state << 13;
            state ^= state >>> 17;
            state ^= state << 5;
            return from + Math.floorMod(state, to - from + 1);
        }
    }

    static class Customer {
        final String name;
        final int arrived;
        final int items;

        Customer(String name, int arrived, int items) {
            this.name = name;
            this.arrived = arrived;
            this.items = items;
        }
    }

    static class Shop {
        private final PriorityQueue<Event> events = new PriorityQueue<>();
        private final Queue<Customer> line = new ArrayDeque<>();
        private final Customer[] counters;
        private final int[] busy;
        private final Generator generator;
        private final boolean verbose;
        private final List<Integer> waits = new ArrayList<>();
        private int now = 0;
        private int left = 0;
        private int longestLine = 0;

        // Inner classes work directly on the shop they belong to.
        class Arrival extends Event {
            private final Customer customer;

            Arrival(int time, Customer customer) {
                super(time);
                this.customer = customer;
            }

            @Override
            void happen() {
                if (line.size() >= 4) {
                    left++;
                    log(customer.name + " sees the line and leaves");
                    return;
                }
                line.add(customer);
                longestLine = Math.max(longestLine, line.size());
                log(customer.name + " arrives with " + customer.items + " items");
                callNext();
            }
        }

        class Departure extends Event {
            private final int counter;

            Departure(int time, int counter) {
                super(time);
                this.counter = counter;
            }

            @Override
            void happen() {
                log(counters[counter].name + " leaves counter " + counter);
                counters[counter] = null;
                callNext();
            }
        }

        Shop(int counters, int seed, boolean verbose) {
            this.counters = new Customer[counters];
            busy = new int[counters];
            generator = new Generator(seed);
            this.verbose = verbose;
        }

        private void log(String text) { if (verbose) System.out.printf("%3d  %-34s line %d%n", now, text, line.size()); }

        private void callNext() {
            for (int i = 0; i < counters.length && !line.isEmpty(); i++) {
                if (counters[i] != null) continue;
                Customer c = line.remove();
                counters[i] = c;
                waits.add(now - c.arrived);
                int needed = 2 + 3 * c.items;
                busy[i] += needed;
                log(c.name + " goes to counter " + i);
                events.add(new Departure(now + needed, i));
            }
        }

        Shop run(int customers, int longestGap) {
            int time = 0;
            for (int i = 0; i < customers; i++) {
                time += generator.next(0, longestGap);
                String name = i < 26 ? "" + (char) ('A' + i) : "#" + i;
                events.add(new Arrival(time, new Customer(name, time, generator.next(1, 6))));
            }
            while (!events.isEmpty()) {
                Event e = events.poll();
                now = e.time;
                e.happen();
            }
            return this;
        }

        String report() {
            Collections.sort(waits);
            int sum = 0;
            for (int w : waits) sum += w;
            StringBuilder use = new StringBuilder();
            for (int b : busy) use.append(' ').append(100 * b / now).append('%');
            int n = waits.size();
            String wait = String.format("%.2f on average, %d in the middle, %d at most", (double) sum / n, waits.get(n / 2),
                waits.get(n - 1));
            return "end " + now + ", served " + n + ", left " + left + ", longest line " + longestLine + ", wait " + wait
                + ", busy" + use;
        }
    }

    public static void main(String[] args) {
        System.out.println(new Shop(2, 2024, true).run(9, 5).report());
        for (int counters = 1; counters <= 4; counters++) {
            System.out.println(counters + " counters: " + new Shop(counters, 99, false).run(500, 8).report());
        }

        // Lambdas as events: a clock that starts again by itself
        PriorityQueue<Map.Entry<Integer, Runnable>> plan = new PriorityQueue<>(Map.Entry.comparingByKey());
        StringBuilder sb = new StringBuilder();
        Runnable[] tick = new Runnable[1];
        int[] clock = {0};
        tick[0] = () -> {
            sb.append("tick").append(clock[0]).append(' ');
            if (clock[0] < 20) plan.add(Map.entry(clock[0] + 5, tick[0]));
        };
        plan.add(Map.entry(5, tick[0]));
        plan.add(Map.entry(12, () -> sb.append("bell ")));
        plan.add(Map.entry(1, () -> plan.add(Map.entry(clock[0] + 17, () -> sb.append("late ")))));
        while (!plan.isEmpty()) {
            Map.Entry<Integer, Runnable> e = plan.poll();
            clock[0] = e.getKey();
            e.getValue().run();
        }
        System.out.println(sb.toString().trim() + " at " + clock[0]);
    }
}
