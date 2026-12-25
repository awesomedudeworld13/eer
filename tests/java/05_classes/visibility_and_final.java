// style: class
import java.util.*;

// Private, protected and final, with several classes next to each other in one file.
public class VisibilityAndFinal {
    static final String VERSION = "v" + 2;
    final int limit = 3;

    int limited(final int x) {
        final int result;
        if (x > limit) result = limit;
        else result = x;
        return result;
    }

    public static void main(String[] args) {
        Money a = Money.of(19.99);
        Money b = Money.of(0.01);
        System.out.println(a + " " + b + " " + a.plus(b) + " " + a.times(3) + " " + b.lessThan(a));
        System.out.println("unchanged " + a + ", negative " + Money.of(-1.5));

        Thermostat t = new Thermostat();
        System.out.println(t.setDegrees(20) + " " + t.setDegrees(50) + " " + t.setDegrees(20) + " " + t.setDegrees(21));
        System.out.println(t.getDegrees() + " after " + t.getChanges() + " changes");
        HotThermostat hot = new HotThermostat();
        System.out.println(hot.setDegrees(87) + " " + hot.state() + " " + hot.setDegrees(100) + " " + hot.state());
        Thermostat asParent = hot;
        asParent.setDegrees(55);
        System.out.println(asParent.getDegrees() + " " + asParent.maximum);

        Map<String, String> source = new HashMap<>();
        source.put("color", "red");
        int[] numbers = {1, 2};
        Settings settings = new Settings(source, numbers);
        source.put("color", "blue");
        source.put("shape", "round");
        numbers[0] = 100;
        System.out.println(settings + " " + settings.number(0) + " " + settings.get("shape") + " " + settings.size);
        Settings more = settings.with("shape", "square");
        System.out.println(settings + " / " + more + " " + more.size);

        Stamp[] stamps = {new Stamp("now!!"), new Stamp(null), new Stamp("later")};
        for (Stamp s : stamps) System.out.print(s.id() + ":" + s.label + ":" + s.priority + " ");
        System.out.println();

        // `final` fixes the variable, not the object behind it.
        final List<Integer> list = new ArrayList<>();
        list.add(1);
        list.add(2);
        final int[] array = {1, 2, 3};
        array[0] = 50;
        final StringBuilder sb = new StringBuilder("a");
        sb.append("b");
        System.out.println(list + " " + array[0] + " " + sb);
        VisibilityAndFinal object = new VisibilityAndFinal();
        for (final int x : array) System.out.print(object.limited(x) + " ");
        System.out.println(VERSION + " " + object.limit);
    }
}

class Money {
    private final long cents;

    private Money(long cents) { this.cents = cents; }

    static Money of(double amount) { return new Money(Math.round(amount * 100)); }

    // Private members are private to the class, not to the object.
    Money plus(Money other) { return new Money(cents + other.cents); }

    Money times(int n) { return new Money(cents * n); }

    boolean lessThan(Money other) { return cents < other.cents; }

    @Override
    public String toString() { return String.format("%d.%02d", cents / 100, Math.abs(cents % 100)); }
}

class Thermostat {
    private int degrees;
    private int changes;
    protected int maximum = 30;

    public int getDegrees() { return degrees; }

    public boolean setDegrees(int degrees) {
        if (degrees < 5 || degrees > maximum) return false;
        if (degrees != this.degrees) changes++;
        this.degrees = degrees;
        return true;
    }

    public int getChanges() { return changes; }

    protected final int spare() { return maximum - degrees; }
}

class HotThermostat extends Thermostat {
    HotThermostat() { maximum = 90; }

    @Override
    public boolean setDegrees(int degrees) { return super.setDegrees(degrees / 10 * 10); }

    String state() { return getDegrees() + " with " + spare() + " to spare"; }
}

final class Settings {
    private final Map<String, String> values;
    private final int[] numbers;
    final int size;

    Settings(Map<String, String> values, int... numbers) {
        this.values = new TreeMap<>(values);
        this.numbers = numbers.clone();
        size = values.size() + numbers.length;
    }

    Settings with(String key, String value) {
        Map<String, String> copy = new TreeMap<>(values);
        copy.put(key, value);
        return new Settings(copy, numbers);
    }

    int number(int i) { return numbers[i]; }

    String get(String key) { return values.getOrDefault(key, "unset"); }

    @Override
    public String toString() { return values + " " + Arrays.toString(numbers); }
}

class Stamp {
    private static int next = 1;
    private final int id = next++;
    final String label;
    final int priority;

    Stamp(String label) {
        this.label = label == null ? "none" : label;
        int p = 0;
        for (char c : this.label.toCharArray()) p += c == '!' ? 1 : 0;
        priority = p;
    }

    int id() { return id; }
}
