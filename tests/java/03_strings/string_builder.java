// style: class
// StringBuilder: text that can change.
public class StringBuilderTest {
    static void addTwice(StringBuilder sb, String s) {
        sb.append(s).append(s);
    }

    static StringBuilder replaced(StringBuilder sb) {
        sb = new StringBuilder("new");
        return sb;
    }

    static boolean isPalindrome(String s) {
        StringBuilder letters = new StringBuilder();
        for (char c : s.toCharArray()) if (Character.isLetter(c)) letters.append(Character.toLowerCase(c));
        String forward = letters.toString();
        return forward.equals(letters.reverse().toString());
    }

    public static void main(String[] args) {
        StringBuilder sb = new StringBuilder();
        System.out.println("empty [" + sb + "] " + sb.length() + " " + sb.isEmpty());
        sb.append("text").append('c').append(1).append(2L).append(3.0f).append(4.5).append(true).append((Object) null);
        System.out.println(sb);
        System.out.println("length " + sb.length());
        sb.setLength(0);
        sb.append('a' + 1).append(' ').append((char) ('a' + 1)).append(' ').append(new char[] {'x', 'y'});
        sb.append(' ').append("0123456789", 3, 6).append(new char[] {'a', 'b', 'c', 'd'}, 1, 2).append(new StringBuilder("!?"));
        sb.append((String) null).append(new int[2].length);
        System.out.println(sb.toString());

        sb = new StringBuilder("hello");
        System.out.println("insert at 0: " + sb.insert(0, "oh "));
        System.out.println("insert at end: " + sb.insert(sb.length(), '!'));
        System.out.println("insert inside: " + sb.insert(2, 42).insert(2, ',').insert(3, 1.5).insert(0, false));

        sb = new StringBuilder("0123456789");
        System.out.println("deleteCharAt(0): " + sb.deleteCharAt(0));
        System.out.println("deleteCharAt(last): " + sb.deleteCharAt(sb.length() - 1));
        System.out.println("delete(2, 4): " + sb.delete(2, 4));
        System.out.println("delete(3, 100): " + sb.delete(3, 100));
        System.out.println("delete(1, 1): " + sb.delete(1, 1));
        System.out.println("reverse: " + sb.reverse());

        sb = new StringBuilder("jello world");
        sb.setCharAt(0, 'H');
        sb.setCharAt(6, Character.toUpperCase(sb.charAt(6)));
        System.out.println("setCharAt: " + sb);
        System.out.println("replace: " + sb.replace(0, 5, "Goodbye"));
        System.out.println("replace past the end: " + sb.replace(8, 50, "Moon"));
        System.out.println("indexOf " + sb.indexOf("o") + " " + sb.indexOf("o", 3) + " " + sb.indexOf("z") + " "
            + sb.lastIndexOf("o"));
        System.out.println("substring " + sb.substring(8) + " " + sb.substring(0, 4) + " charAt " + sb.charAt(3));
        sb.setLength(4);
        System.out.println("setLength(4): " + sb + "|");
        sb.setLength(6);
        System.out.println("setLength(6): " + sb.length() + " " + (int) sb.charAt(5));

        // Methods change the object itself and return it.
        StringBuilder first = new StringBuilder("a");
        StringBuilder second = first.append("b");
        second.append("c");
        System.out.println(first + " " + second + " " + (first == second));
        addTwice(first, "-");
        System.out.println(first + " " + replaced(first) + " " + first);
        String frozen = first.toString();
        first.append("more");
        System.out.println(frozen + " " + first);

        StringBuilder x = new StringBuilder("same");
        StringBuilder y = new StringBuilder("same");
        System.out.println(x.equals(y) + " " + x.toString().equals(y.toString()) + " " + "same".contentEquals(x) + " "
            + "same".equals(x) + " " + x.compareTo(y));

        // A char is taken as a capacity here, not as content.
        System.out.println("[" + new StringBuilder('x') + "] [" + new StringBuilder("x") + "] [" + new StringBuilder(50) + "]");

        System.out.println(isPalindrome("A man, a plan, a canal: Panama") + " " + isPalindrome("Not a palindrome"));
        StringBuilder numbers = new StringBuilder();
        for (int i = 0; i < 10; i++) {
            if (numbers.length() > 0) numbers.append(", ");
            numbers.append(i * i);
        }
        System.out.println(numbers);
        numbers.delete(numbers.length() - 2, numbers.length());
        System.out.println(numbers);
        for (int i = numbers.length() - 1; i >= 0; i--) if (numbers.charAt(i) == ' ') numbers.deleteCharAt(i);
        System.out.println(numbers);

        StringBuilder grown = new StringBuilder();
        for (int i = 0; i < 5000; i++) grown.append((char) ('a' + i % 26));
        int hash = 0;
        for (int i = 0; i < grown.length(); i++) hash = hash * 31 + grown.charAt(i);
        System.out.println(grown.length() + " " + hash + " " + (hash == grown.toString().hashCode()));

        StringBuilder[] lines = new StringBuilder[3];
        for (int i = 0; i < lines.length; i++) lines[i] = new StringBuilder(".....");
        lines[1].setCharAt(2, '#');
        lines[2] = lines[1];
        lines[2].setCharAt(0, '@');
        for (StringBuilder line : lines) System.out.println(line);

        StringBuffer buffer = new StringBuffer("old");
        buffer.append(" but ").append("fine").reverse();
        System.out.println(buffer);
        System.out.println(String.join("+", new StringBuilder("a"), "b", new StringBuilder("c")));
    }
}
