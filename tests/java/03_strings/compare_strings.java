// style: top-level
import java.util.*;

// Strings are ordered by the numeric values of their characters.

void compare(String a, String b) {
    int c = a.compareTo(b);
    System.out.println("[" + a + "] [" + b + "] " + c + " " + b.compareTo(a) + " " + a.compareToIgnoreCase(b) + " "
        + a.equals(b) + " " + a.equalsIgnoreCase(b));
}

String first(String... words) {
    String best = words[0];
    for (String w : words) if (w.compareTo(best) < 0) best = w;
    return best;
}

boolean anagram(String a, String b) {
    char[] x = a.replace(" ", "").toLowerCase().toCharArray();
    char[] y = b.replace(" ", "").toLowerCase().toCharArray();
    Arrays.sort(x);
    Arrays.sort(y);
    return new String(x).equals(new String(y));
}

void main() {
    compare("apple", "banana");
    compare("apple", "apple");
    compare("apple", "Apple");
    compare("a", "c");
    compare("abc", "abcdef");
    compare("abc", "ab");
    compare("", "abc");
    compare("", "");
    compare("Z", "a");
    compare("a", "B");
    compare("10", "9");
    compare("a b", "a_b");
    compare("hello", "help");

    // equals looks at the text, however the string was made.
    String literal = "hello";
    String built = new StringBuilder("hel").append("lo").toString();
    String copied = new String("hello");
    String cut = "say hello".substring(4);
    System.out.println(literal.equals(built) + " " + literal.equals(copied) + " " + cut.equals(built) + " "
        + "Hello".equals(cut));
    Object asObject = "hello";
    System.out.println(asObject.equals(cut) + " " + cut.equals(asObject) + " " + asObject.equals(5));
    String missing = null;
    System.out.println("x".equals(missing) + " " + Objects.equals(missing, null) + " " + Objects.equals(missing, "x") + " "
        + Objects.equals("x", "x") + " " + (missing == null));

    System.out.println("hash " + "Hello".hashCode() + " " + built.hashCode() + " " + (built.hashCode() == literal.hashCode()));
    System.out.println("first " + first("pear", "fig", "apple", "Banana") + " " + first("b", "ab", "aab"));

    String[] words = {"pear", "Fig", "apple", "Cherry", "fig", "banana", "10", "9", "", "_x", "apples"};
    String[] sorted = words.clone();
    Arrays.sort(sorted);
    System.out.println(Arrays.toString(sorted));
    sorted = words.clone();
    Arrays.sort(sorted, String.CASE_INSENSITIVE_ORDER);
    System.out.println(Arrays.toString(sorted));
    sorted = words.clone();
    Arrays.sort(sorted, String::compareToIgnoreCase);
    System.out.println(Arrays.toString(sorted));
    sorted = words.clone();
    Arrays.sort(sorted, (a, b) -> a.length() != b.length() ? a.length() - b.length() : b.compareTo(a));
    System.out.println(Arrays.toString(sorted));
    sorted = words.clone();
    Arrays.sort(sorted, (a, b) -> b.compareTo(a));
    System.out.println(Arrays.toString(sorted));

    // Insertion sort by hand.
    String[] names = {"Dan", "Al", "Cy", "Bo", "Al"};
    for (int i = 1; i < names.length; i++) {
        String x = names[i];
        int j = i - 1;
        while (j >= 0 && names[j].compareTo(x) > 0) {
            names[j + 1] = names[j];
            j--;
        }
        names[j + 1] = x;
    }
    System.out.println(String.join(" ", names));

    System.out.println(anagram("Dormitory", "dirty room") + " " + anagram("abc", "abd"));
    int smaller = 0;
    for (String w : words) if (w.compareTo("b") < 0) smaller++;
    System.out.println("smaller than b: " + smaller);
    System.out.println("prefix order: " + ("abc".compareTo("abcd") < 0) + " " + ("abd".compareTo("abcd") > 0));
}
