// style: class
// uses: static initialiser block
import java.util.*;

public class EnumFields {
    enum Planet {
        MERCURY(3.303e+23, 2.4397e6), EARTH(5.976e+24, 6.37814e6), JUPITER(1.9e+27, 7.1492e7);

        private static final double G = 6.67300E-11;
        private final double mass;
        private final double radius;

        Planet(double mass, double radius) {
            this.mass = mass;
            this.radius = radius;
        }

        double gravity() { return G * mass / (radius * radius); }

        double weight(double onEarth) { return onEarth / EARTH.gravity() * gravity(); }
    }

    enum Coin {
        CENT(1), NICKEL(5), DIME(10, "ten"), QUARTER(25, "quarter", "dollar/4");

        final int value;
        final String[] names;

        Coin(int value, String... names) {
            this.value = value;
            this.names = names;
        }

        static int[] change(int amount) {
            int[] result = new int[values().length];
            for (int i = values().length - 1; i >= 0; i--) {
                result[i] = amount / values()[i].value;
                amount %= values()[i].value;
            }
            return result;
        }
    }

    // The constants are made first, then the static fields and blocks run.
    enum Status {
        OK(200), NOT_FOUND(404), ERROR(500);

        private static final Map<Integer, Status> BY_CODE = new HashMap<>();
        static int lookups;

        static {
            for (Status s : values()) BY_CODE.put(s.code, s);
        }

        private final int code;

        Status(int code) { this.code = code; }

        static Status of(int code) {
            lookups++;
            return BY_CODE.getOrDefault(code, ERROR);
        }

        int code() { return code; }
    }

    interface Priced {
        int price();

        default String tag() { return this + " for " + price(); }
    }

    enum Drink implements Priced {
        TEA(2), COFFEE(3), WATER;

        private final int price;
        private int sold = 0;

        Drink(int price) { this.price = price; }

        Drink() { this(0); }

        @Override
        public int price() { return price; }

        void sell(int n) { sold += n; }

        int income() { return sold * price; }
    }

    enum Level {
        LOW(1), MIDDLE(LOW.weight * 5), HIGH(MIDDLE.weight * 5);

        final int weight;

        Level(int weight) { this.weight = weight; }

        static Level of(int points) {
            Level best = LOW;
            for (Level l : values()) if (points >= l.weight) best = l;
            return best;
        }
    }

    enum Direction {
        NORTH(0, -1), EAST(1, 0), SOUTH(0, 1), WEST(-1, 0);

        final int dx;
        final int dy;

        Direction(int dx, int dy) {
            this.dx = dx;
            this.dy = dy;
        }

        Direction right() { return values()[(ordinal() + 1) % 4]; }

        Direction opposite() { return right().right(); }
    }

    public static void main(String[] args) {
        for (Planet p : Planet.values()) System.out.printf("%-8s gravity %.3f, 70 kg weigh %.2f%n", p, p.gravity(), p.weight(70));

        System.out.println(Arrays.toString(Coin.change(94)) + " " + Coin.DIME.names.length + " " + Coin.CENT.names.length + " "
            + Coin.QUARTER.names[1]);
        System.out.println(Status.of(404) + " " + Status.of(200).code() + " " + Status.of(1) + " " + Status.lookups);

        Drink.TEA.sell(3);
        Drink.COFFEE.sell(2);
        Drink.TEA.sell(1);
        int total = 0;
        for (Drink d : Drink.values()) total += d.income();
        System.out.println("total " + total + ", " + Drink.COFFEE.tag() + ", " + Drink.WATER.tag());
        Priced priced = Drink.TEA;
        System.out.println(priced.price() + " " + (priced == Drink.TEA));

        System.out.println(Level.HIGH.weight + " " + Level.of(0) + " " + Level.of(7) + " " + Level.of(99));

        int x = 0;
        int y = 0;
        Direction d = Direction.NORTH;
        for (char c : "FFRFFRFLLF".toCharArray()) {
            if (c == 'R') {
                d = d.right();
            } else if (c == 'L') {
                d = d.right().right().right();
            } else {
                x += d.dx;
                y += d.dy;
            }
        }
        System.out.println(x + "," + y + " facing " + d + ", behind is " + d.opposite());
    }
}
