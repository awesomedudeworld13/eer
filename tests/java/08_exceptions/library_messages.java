// style: class
import java.util.*;

// The messages of the exceptions that come out of the library. The words are those of Java 21.
public class LibraryMessages {
    interface Action {
        Object run();
    }

    static void show(String label, Action action) {
        try {
            System.out.println(label + " -> no exception, " + action.run());
        } catch (StringIndexOutOfBoundsException e) {
            System.out.println(label + " -> StringIndexOutOfBoundsException: " + e.getMessage());
        } catch (IndexOutOfBoundsException e) {
            System.out.println(label + " -> IndexOutOfBoundsException: " + e.getMessage());
        } catch (NegativeArraySizeException e) {
            System.out.println(label + " -> NegativeArraySizeException: " + e.getMessage());
        } catch (NumberFormatException e) {
            System.out.println(label + " -> NumberFormatException: " + e.getMessage());
        } catch (IllegalArgumentException e) {
            System.out.println(label + " -> IllegalArgumentException: " + e.getMessage());
        } catch (NoSuchElementException e) {
            System.out.println(label + " -> NoSuchElementException: " + e.getMessage());
        } catch (EmptyStackException e) {
            System.out.println(label + " -> EmptyStackException: " + e.getMessage());
        } catch (UnsupportedOperationException e) {
            System.out.println(label + " -> UnsupportedOperationException: " + e.getMessage());
        } catch (NullPointerException e) {
            System.out.println(label + " -> NullPointerException");
        }
    }

    public static void main(String[] args) {
        int[] a = {1, 2, 3};
        String noText = null;
        List<Integer> list = new ArrayList<>(List.of(1, 2, 3));

        show("charAt(5)", () -> "abc".charAt(5));
        show("charAt(-1)", () -> "abc".charAt(-1));
        show("substring(3)", () -> "abc".substring(3).length());
        show("substring(4)", () -> "abc".substring(4));
        show("substring(2, 1)", () -> "abc".substring(2, 1));
        show("substring(-1, 2)", () -> "abc".substring(-1, 2));
        show("substring(0, 9)", () -> "abc".substring(0, 9));
        show("repeat(-1)", () -> "abc".repeat(-1));
        show("parseInt(null)", () -> Integer.parseInt(null));
        show("parseInt(xyz, 16)", () -> Integer.parseInt("xyz", 16));

        show("list.get(3)", () -> list.get(3));
        show("list.get(-1)", () -> list.get(-1));
        show("list.set(5, 0)", () -> list.set(5, 0));
        show("list.remove(9)", () -> list.remove(9));
        show("list.add(7, 0)", () -> {
            list.add(7, 0);
            return list;
        });
        show("subList(2, 1)", () -> list.subList(2, 1));
        show("empty list get(0)", () -> new ArrayList<String>().get(0));
        show("linked get(2)", () -> new LinkedList<>(List.of(1)).get(2));
        show("List.of().add", () -> List.of(1).add(2));
        show("Arrays.asList().add", () -> Arrays.asList(1, 2).add(3));
        show("iterator at the end", () -> new ArrayList<Integer>().iterator().next());

        show("empty stack", () -> new Stack<Integer>().pop());
        show("empty deque pop", () -> new ArrayDeque<Integer>().pop());
        show("empty deque peek", () -> new ArrayDeque<Integer>().peek());
        show("empty queue remove", () -> new LinkedList<Integer>().remove());
        show("empty queue poll", () -> new LinkedList<Integer>().poll());
        show("empty map first", () -> new TreeMap<String, Integer>().firstKey());
        show("empty set last", () -> new TreeSet<String>().last());
        show("max of nothing", () -> Collections.max(new ArrayList<Integer>()));
        show("empty optional", () -> Optional.empty().get());
        show("null in ArrayDeque", () -> new ArrayDeque<String>().add(null));
        show("null in TreeMap", () -> new TreeMap<String, Integer>().put(null, 1));

        show("copyOfRange(3, 1)", () -> Arrays.copyOfRange(a, 3, 1).length);
        show("copyOf(-2)", () -> Arrays.copyOf(a, -2).length);
        show("requireNonNull", () -> Objects.requireNonNull(noText));
        try {
            Objects.requireNonNull(noText, "text is missing");
        } catch (NullPointerException e) {
            System.out.println("own message: " + e.getMessage());
        }
        System.out.println("list still " + list);
    }
}
