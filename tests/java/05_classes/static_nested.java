// style: class
import java.util.ArrayList;
import java.util.Collections;
import java.util.Comparator;
import java.util.List;

// Static nested classes: builders, nodes and helpers that share private members with their outer class.
public class StaticNested {
    private static int secret = 7;
    private final String name;
    private final int size;
    private final List<String> toppings;

    private StaticNested(Builder b) {
        name = b.name;
        size = b.size;
        toppings = b.toppings;
    }

    static class Builder {
        private final String name;
        private int size = 1;
        private final List<String> toppings = new ArrayList<>();

        Builder(String name) { this.name = name; }

        Builder size(int size) {
            this.size = size;
            return this;
        }

        Builder add(String topping) {
            toppings.add(topping);
            return this;
        }

        StaticNested build() { return new StaticNested(this); }
    }

    @Override
    public String toString() { return name + " size " + size + " " + toppings; }

    static class Spy {
        int look() { return secret * 2; }

        void change() { secret++; }

        private int hidden = 3;

        static class Deeper {
            static int depth = 2;

            String where() { return "level " + depth + ", secret " + secret; }

            static class Deepest {
                String where() { return new Deeper().where() + ", level " + (depth + 1); }
            }
        }
    }

    private static class Node {
        int value;
        Node next;

        Node(int value, Node next) {
            this.value = value;
            this.next = next;
        }
    }

    static class Chain {
        private Node head;
        private int size;

        void push(int x) {
            head = new Node(x, head);
            size++;
        }

        void reverse() {
            Node previous = null;
            while (head != null) {
                Node next = head.next;
                head.next = previous;
                previous = head;
                head = next;
            }
            head = previous;
        }

        @Override
        public String toString() {
            StringBuilder sb = new StringBuilder("<");
            for (Node n = head; n != null; n = n.next) sb.append(n.value).append(n.next == null ? "" : " ");
            return sb.append('>').toString();
        }
    }

    static class Person {
        final String name;
        final int age;

        Person(String name, int age) {
            this.name = name;
            this.age = age;
        }

        static class ByAge implements Comparator<Person> {
            public int compare(Person a, Person b) { return Integer.compare(a.age, b.age); }
        }

        static class ByName implements Comparator<Person> {
            private final boolean backwards;

            ByName(boolean backwards) { this.backwards = backwards; }

            public int compare(Person a, Person b) {
                int order = a.name.compareTo(b.name);
                return backwards ? -order : order;
            }
        }

        @Override
        public String toString() { return name + age; }
    }

    static class Settings {
        enum Mode { FAST, SAFE }

        interface Listener { void changed(Mode mode); }

        static final int DEFAULT = 3;
        private Mode mode = Mode.SAFE;
        private final List<Listener> listeners = new ArrayList<>();

        void listen(Listener l) { listeners.add(l); }

        void set(Mode m) {
            mode = m;
            for (Listener l : listeners) l.changed(m);
        }
    }

    public static void main(String[] args) {
        StaticNested pizza = new StaticNested.Builder("Funghi").size(3).add("mushrooms").add("cheese").build();
        System.out.println(pizza + ", " + new Builder("Plain").build());
        System.out.println(pizza.name + pizza.size);

        Spy spy = new Spy();
        System.out.println(spy.look() + " " + spy.hidden);
        spy.change();
        System.out.println(secret + " " + new Spy.Deeper().where() + "; " + new Spy.Deeper.Deepest().where());

        Chain chain = new Chain();
        for (int i = 1; i <= 5; i++) chain.push(i * i);
        System.out.print(chain + " ");
        chain.reverse();
        System.out.println(chain + " size " + chain.size + " head " + chain.head.value);
        System.out.println(new Chain());

        List<Person> people = new ArrayList<>(List.of(new Person("Bo", 30), new Person("Al", 40), new Person("Cy", 20)));
        Collections.sort(people, new Person.ByAge());
        System.out.println(people);
        Collections.sort(people, new Person.ByName(true));
        System.out.println(people);
        people.sort(new Person.ByName(false));
        System.out.println(people);

        Settings settings = new Settings();
        settings.listen(m -> System.out.println("changed to " + m));
        settings.set(Settings.Mode.FAST);
        System.out.println(settings.mode + " " + Settings.DEFAULT + " " + Settings.Mode.values().length);
    }
}
