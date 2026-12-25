// style: class
import java.util.*;

// Two machines: a traffic light with the logic in the enum, and a vending machine with it in a switch.
public class StateMachine {
    enum Light {
        RED(30) {
            Light next() { return RED_AMBER; }
        },
        RED_AMBER(2) {
            Light next() { return GREEN; }
        },
        GREEN(25) {
            Light next() { return AMBER; }
        },
        AMBER(3) {
            Light next() { return RED; }
        };

        final int seconds;

        Light(int seconds) { this.seconds = seconds; }

        abstract Light next();

        static Light at(int time) {
            Light light = RED;
            int left = time;
            while (left >= light.seconds) {
                left -= light.seconds;
                light = light.next();
            }
            return light;
        }
    }

    enum State { IDLE, PAYING, READY, BROKEN }

    sealed interface Event { }

    record Coin(int cents) implements Event { }

    record Select(String item) implements Event { }

    enum Action implements Event { TAKE, CANCEL, KICK }

    static class Machine {
        private static final Map<String, Integer> PRICES = new TreeMap<>(Map.of("tea", 150, "soup", 200));
        private State state = State.IDLE;
        private int paid = 0;
        private int earned = 0;
        private final List<String> log = new ArrayList<>();

        void handle(Event event) {
            State before = state;
            state = switch (state) {
                case IDLE -> switch (event) {
                    case Coin c -> {
                        paid = c.cents();
                        yield State.PAYING;
                    }
                    case Action.KICK -> State.BROKEN;
                    default -> State.IDLE;
                };
                case PAYING -> switch (event) {
                    case Coin c -> {
                        paid += c.cents();
                        yield State.PAYING;
                    }
                    case Select(String item) when !PRICES.containsKey(item) -> {
                        log.add("no " + item);
                        yield State.PAYING;
                    }
                    case Select(String item) when PRICES.get(item) > paid -> {
                        log.add(item + " needs " + (PRICES.get(item) - paid) + " more");
                        yield State.PAYING;
                    }
                    case Select(String item) -> {
                        earned += PRICES.get(item);
                        log.add("change " + (paid - PRICES.get(item)));
                        paid = 0;
                        yield State.READY;
                    }
                    case Action.CANCEL -> {
                        log.add("returned " + paid);
                        paid = 0;
                        yield State.IDLE;
                    }
                    case Action a -> a == Action.KICK ? State.BROKEN : State.PAYING;
                };
                case READY -> event == Action.TAKE ? State.IDLE : State.READY;
                case BROKEN -> State.BROKEN;
            };
            if (before != state) log.add(before + ">" + state);
        }
    }

    public static void main(String[] args) {
        int cycle = 0;
        for (Light l : Light.values()) cycle += l.seconds;
        System.out.println("cycle " + cycle);
        for (int time : new int[] {0, 29, 30, 32, 56, 57, 59, 60, 200}) System.out.print(time + ":" + Light.at(time) + " ");
        System.out.println();

        Machine machine = new Machine();
        Event[] events = {
            new Select("tea"), new Coin(100), new Select("tea"), new Select("cake"), new Coin(100), new Select("tea"),
            new Coin(5), Action.TAKE, new Coin(200), Action.TAKE, Action.CANCEL, new Coin(200), new Select("soup"),
            Action.TAKE, Action.KICK, new Coin(100)
        };
        for (Event e : events) machine.handle(e);
        for (String line : machine.log) System.out.println(line);
        System.out.println(machine.state + ", earned " + machine.earned);

        // A table of transitions instead of code.
        String text = "ab-12 c3 --7";
        int[][] next = {
            // letter, digit, other
            {1, 2, 0},
            {1, 1, 0},
            {0, 2, 0},
        };
        String[] names = {"outside", "word", "number"};
        int state = 0;
        int[] visits = new int[3];
        for (char c : text.toCharArray()) {
            int input = Character.isLetter(c) ? 0 : Character.isDigit(c) ? 1 : 2;
            state = next[state][input];
            visits[state]++;
        }
        for (int i = 0; i < 3; i++) System.out.print(names[i] + " " + visits[i] + " ");
        System.out.println();
    }
}
