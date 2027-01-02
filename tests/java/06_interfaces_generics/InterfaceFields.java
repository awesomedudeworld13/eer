// style: class
import java.util.*;
import java.util.function.*;

// Fields of interfaces that are used first by a method of an object.
public class InterfaceFields {
    static int made = 0;
    static Set<String> make(String... all) { made++; return new TreeSet<>(List.of(all)); }

    interface Shape {
        Set<String> KINDS = make("dot", "line");
        int[] USES = new int[2];
        String kind();
        default boolean isKnown() { USES[0]++; return KINDS.contains(kind()); }
        default Supplier<Integer> later() { return () -> KINDS.size() + USES[0]; }
        private int hidden() { return KINDS.size(); }
        default int all() { return hidden() * 10; }
    }
    record Dot(String kind) implements Shape {}
    enum Tool implements Shape { PEN, line; public String kind() { return name(); } }

    sealed interface Tree {
        Map<String, Integer> SIZES = new HashMap<>();
        record Leaf(String name) implements Tree {}
        record Two(Tree a, Tree b) implements Tree {}
        default int size() {
            return switch (this) {
                case Leaf l -> SIZES.merge(l.name(), 1, Integer::sum);
                case Two(Tree a, Tree b) -> a.size() + b.size();
            };
        }
    }
    interface Lazy { List<String> LOG = new ArrayList<>(List.of("start")); default void log(String s) { LOG.add(s); System.out.println(LOG); } }
    interface Lazier extends Lazy { String NAME = String.valueOf(LOG.size()); default String name() { return NAME; } }

    public static void main(String[] args) {
        System.out.println(new Dot("dot").isKnown() + " " + new Dot("square").isKnown() + " " + Tool.PEN.isKnown() + " " + Tool.line.isKnown() + " " + made);
        System.out.println(new Dot("x").later().get() + " " + new Dot("x").all());
        System.out.println(new Tree.Two(new Tree.Two(new Tree.Leaf("a"), new Tree.Leaf("b")), new Tree.Leaf("a")).size() + " " + new TreeMap<>(Tree.SIZES));
        new Lazy() {}.log("one");
        Lazier z = new Lazier() {};
        System.out.println(z.name());
        z.log("two");
    }
}
