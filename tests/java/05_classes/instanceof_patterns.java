// style: top-level
// uses: wildcard
import java.util.*;

interface Animal { }

interface Pet extends Animal {
    String name();
}

class Dog implements Pet {
    public String name() { return "Rex"; }

    String bark() { return "woof"; }
}

class Puppy extends Dog {
    @Override
    String bark() { return "yip"; }
}

class Wolf implements Animal {
    int pack = 7;
}

String describe(Object o) {
    if (o instanceof Integer i && i > 100) return "large integer " + i;
    if (o instanceof Integer i) return "integer " + (i + 1);
    if (o instanceof String s && !s.isEmpty()) return "string starting with " + s.charAt(0);
    if (o instanceof String) return "empty string";
    if (o instanceof Double d) return "double " + d / 2;
    if (o instanceof Character c) return "character " + (char) (c + 1);
    if (o instanceof Boolean b) return b ? "yes" : "no";
    if (o instanceof Long l) return "long " + l * 2;
    if (o instanceof int[] a) return "array of " + a.length;
    if (o instanceof List<?> list) return "list of " + list.size();
    return "unknown";
}

// The variable is in scope wherever the test must have succeeded.
int lengthOf(Object o) {
    if (!(o instanceof String s)) return -1;
    return s.length();
}

int sumWhileNumbers(Object[] values) {
    int sum = 0;
    int i = 0;
    while (i < values.length && values[i] instanceof Integer n) {
        sum += n;
        i++;
    }
    return sum;
}

String afterLoop(Iterator<Object> it) {
    Object current = it.next();
    while (!(current instanceof String found)) current = it.next();
    return "found " + found.toUpperCase();
}

String pet(Animal a) {
    return a instanceof Pet p ? p.name() + (p instanceof Dog d ? " " + d.bark() : "")
        : a instanceof Wolf w ? "pack of " + w.pack
        : "?";
}

void main() {
    Object[] values = {5, 500, "hello", "", 3.0, 'x', true, false, 10L, new int[3], List.of(1, 2), 1.5f, null};
    for (Object v : values) System.out.println(describe(v));

    System.out.println(lengthOf("four") + " " + lengthOf(4) + " " + lengthOf(null));
    System.out.println(sumWhileNumbers(new Object[] {1, 2, 3, "stop", 4}));
    List<Object> list = new ArrayList<>(List.of(1, 2.0, "text", "more"));
    System.out.println(afterLoop(list.iterator()));

    Animal[] animals = {new Dog(), new Puppy(), new Wolf()};
    for (Animal a : animals) {
        System.out.println(pet(a) + ": " + (a instanceof Animal) + " " + (a instanceof Pet) + " " + (a instanceof Dog) + " "
            + (a instanceof Puppy) + " " + (a instanceof Wolf));
    }
    Animal none = null;
    System.out.println("null: " + (none instanceof Animal) + " " + (none instanceof Object));

    Object o = new Puppy();
    if (o instanceof Dog d && d.name().equals("Rex") && d.bark().length() == 3) System.out.println("small Rex");
    if (o instanceof Wolf || o instanceof Dog) System.out.println("wolf or dog");
    boolean longText = o instanceof String s && s.length() > 3;
    System.out.println("long text " + longText);
    ((Dog) o).bark();
    System.out.println(((Dog) o).bark() + " " + ((Pet) o).name());

    // The pattern variable is an ordinary variable.
    Object count = 5;
    if (count instanceof Integer n) {
        n += 10;
        System.out.println("n " + n + ", count " + count);
    }
    Number number = 3.75;
    if (number instanceof Double x) System.out.println("double " + (x + 0.25));
    System.out.println((number instanceof Integer) + " " + number.intValue() + " " + number);
    Comparable<String> comparable = "abc";
    System.out.println(comparable instanceof String text ? text + text : "no text");

    int strings = 0;
    int numbers = 0;
    int total = 0;
    for (Object v : values) {
        if (v instanceof String) strings++;
        else if (v instanceof Number n) {
            numbers++;
            total += n.intValue();
        }
    }
    System.out.println(strings + " strings, " + numbers + " numbers, total " + total);
    for (Object v : values) {
        if (!(v instanceof Boolean b)) continue;
        System.out.print(!b + " ");
    }
    System.out.println();
}
