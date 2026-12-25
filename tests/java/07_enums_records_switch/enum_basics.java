// style: class
import java.util.Arrays;

public class EnumBasics {
    enum Color { RED, GREEN, BLUE }

    enum Day {
        MONDAY, TUESDAY, WEDNESDAY, THURSDAY, FRIDAY, SATURDAY, SUNDAY;

        boolean isWeekend() { return this == SATURDAY || this == SUNDAY; }

        Day next() { return values()[(ordinal() + 1) % values().length]; }

        Day plus(int days) { return values()[Math.floorMod(ordinal() + days, 7)]; }

        static Day first() { return MONDAY; }
    }

    enum Size {
        SMALL, LARGE;

        @Override
        public String toString() { return name().charAt(0) + name().substring(1).toLowerCase(); }
    }

    enum Single { ONLY }

    enum Empty { }

    static Color field;

    static String oldSwitch(Color c) {
        switch (c) {
            case RED:
                return "stop";
            case GREEN:
                return "go";
            default:
                return "what?";
        }
    }

    static int arrowSwitch(Day d) {
        return switch (d) {
            case SATURDAY, SUNDAY -> 0;
            case FRIDAY -> 6;
            default -> 8;
        };
    }

    // Without a default, because every constant is covered.
    static char letter(Color c) {
        return switch (c) {
            case RED -> 'r';
            case GREEN -> 'g';
            case BLUE -> 'b';
        };
    }

    public static void main(String[] args) {
        System.out.println(Color.RED + " " + Color.GREEN.name() + " " + Color.BLUE.toString() + " " + Color.BLUE.ordinal());
        System.out.println(Color.values().length + " " + Arrays.toString(Color.values()));
        for (Color c : Color.values()) System.out.print(c + "=" + c.ordinal() + oldSwitch(c) + letter(c) + " ");
        System.out.println();

        Color c = Color.valueOf("GREEN");
        System.out.println((c == Color.GREEN) + " " + (c != Color.RED) + " " + c.equals(Color.GREEN) + " " + c.equals("GREEN")
            + " " + (field == null) + " " + field);
        System.out.println(Color.RED.compareTo(Color.BLUE) + " " + Color.BLUE.compareTo(Color.RED) + " " + c.compareTo(c));
        for (String s : new String[] {"BLUE", "blue", "PINK", "", " RED"}) {
            try {
                System.out.print(Color.valueOf(s) + "; ");
            } catch (IllegalArgumentException e) {
                System.out.print("[" + s + "] is no color; ");
            }
        }
        System.out.println();

        Day d = Day.FRIDAY;
        for (int i = 0; i < 4; i++) {
            System.out.print(d + (d.isWeekend() ? "* " : " "));
            d = d.next();
        }
        System.out.println(Day.first().plus(-1) + " " + Day.TUESDAY.plus(15));
        int hours = 0;
        for (Day day : Day.values()) hours += arrowSwitch(day);
        System.out.println("hours " + hours);

        System.out.println(Size.SMALL + " " + Size.LARGE.name() + " " + Size.valueOf("LARGE") + " " + ("size: " + Size.SMALL));
        System.out.println(String.format("%s %10s|%-8s|", Size.SMALL, Color.RED, Size.LARGE));
        System.out.println(Single.values().length + " " + Single.ONLY + " " + Empty.values().length);

        // values() makes a new array every time.
        Color[] mine = Color.values();
        mine[0] = null;
        System.out.println(Color.values()[0] + " " + mine[0]);

        int[] counts = new int[Color.values().length];
        for (int i = 0; i < 10; i++) counts[Color.values()[i * i % 3].ordinal()]++;
        System.out.println(Arrays.toString(counts));
        Color[] mixed = {Color.BLUE, Color.RED, Color.GREEN, Color.RED};
        Arrays.sort(mixed);
        System.out.println(Arrays.toString(mixed));

        Object o = Color.RED;
        System.out.println((o instanceof Color) + " " + (o instanceof Enum) + " " + (o == Color.RED) + " "
            + (o instanceof Comparable));
        try {
            oldSwitch(null);
        } catch (NullPointerException e) {
            System.out.println("a switch on null fails");
        }
        String text = "";
        for (Day day : Day.values()) text += day.name().charAt(0);
        System.out.println(text);
    }
}
