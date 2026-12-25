// style: class
// uses: toString of exceptions, which contains the full name of the class
import java.util.*;

public class ExceptionText {
    enum Color { RED }

    static void show(Runnable r) {
        try {
            r.run();
        } catch (RuntimeException e) {
            System.out.println(e);
        }
    }

    public static void main(String[] args) {
        int[] a = {1, 2, 3};
        int zero = args.length;
        show(() -> System.out.println(1 / zero));
        show(() -> System.out.println(a[3]));
        show(() -> System.out.println("abc".charAt(7)));
        show(() -> System.out.println(Integer.parseInt("x")));
        show(() -> System.out.println(new ArrayList<Integer>().get(0)));
        show(() -> System.out.println(new int[-1].length));
        show(() -> System.out.println(new ArrayDeque<Integer>().pop()));
        show(() -> System.out.println(new Stack<Integer>().pop()));
        show(() -> System.out.println(List.of(1).add(2)));
        show(() -> System.out.println(Color.valueOf("PINK")));
        show(() -> { throw new IllegalArgumentException("given message"); });
        show(() -> { throw new IllegalStateException(); });
        show(() -> { throw new RuntimeException((String) null); });
        show(() -> { throw new RuntimeException(""); });

        show(() -> { throw new Custom("own"); });
        show(() -> { throw new Custom(null); });
        show(() -> { throw new Shouting("quiet"); });
        System.out.println("joined: " + new Custom("text") + "!");
        System.out.println(new Exception("checked") + " " + new Error("error") + " " + new Throwable("both"));

        // A wrapped exception takes over the text of its cause.
        RuntimeException wrapper = new RuntimeException(new IllegalStateException("inside"));
        System.out.println(wrapper.getMessage());
        System.out.println(wrapper);
        System.out.println(wrapper.getCause());
        System.out.println(new RuntimeException("with both", wrapper).getMessage());
        System.out.println(new RuntimeException((Throwable) null).getMessage());
        String text = new Custom("as a value").toString();
        System.out.println(text.length() + " " + text.endsWith("value"));
        System.out.println(new Localized("x"));
    }
}

class Custom extends RuntimeException {
    Custom(String message) { super(message); }
}

class Shouting extends Custom {
    Shouting(String message) { super(message); }

    @Override
    public String getMessage() { return super.getMessage().toUpperCase(); }
}

class Localized extends Exception {
    Localized(String message) { super(message); }

    @Override
    public String toString() { return "Localized<" + getMessage() + ">"; }
}
