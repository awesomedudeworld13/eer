// style: class
import java.util.*;
import java.util.stream.*;

public class CharsAndLines {
    static boolean palindrome(String s) {
        List<Character> letters = s.toLowerCase().chars().filter(Character::isLetter).mapToObj(c -> (char) c).toList();
        int n = letters.size();
        return IntStream.range(0, n / 2).allMatch(i -> letters.get(i).equals(letters.get(n - 1 - i)));
    }

    static String caesar(String s, int by) {
        return s.chars().map(c -> Character.isLowerCase(c) ? (c - 'a' + by + 26) % 26 + 'a' : c)
            .mapToObj(c -> String.valueOf((char) c)).collect(Collectors.joining());
    }

    static String text(IntStream chars) {
        return chars.mapToObj(c -> "" + (char) c).collect(Collectors.joining());
    }

    public static void main(String[] args) {
        String text = "Hello, World 42";
        // chars gives int values.
        System.out.println(text.chars().limit(4).boxed().toList() + " " + "abc".chars().sum() + " " + text.chars().count());
        System.out.println(text.chars().filter(Character::isLetter).count() + " "
            + text.chars().filter(Character::isDigit).map(c -> c - '0').sum() + " "
            + text.chars().filter(c -> "aeiou".indexOf(c) >= 0).count() + " " + text.chars().filter(c -> c == 'l').count());
        System.out.println(text.chars().mapToObj(c -> (char) c).filter(Character::isUpperCase).toList());
        TreeMap<Character, Long> counts = "banana".chars().mapToObj(c -> (char) c)
            .collect(Collectors.groupingBy(c -> c, TreeMap::new, Collectors.counting()));
        System.out.println(counts);

        System.out.println(text("banana".chars().distinct()) + " " + text("listen".chars().sorted()) + " "
            + Arrays.equals("listen".chars().sorted().toArray(), "silent".chars().sorted().toArray()));
        System.out.println(text("hello".chars().map(Character::toUpperCase)) + " "
            + text("a1b22".chars().filter(Character::isDigit)));
        System.out.println("zebra".chars().max().getAsInt() + " " + (char) "zebra".chars().min().getAsInt() + " "
            + "".chars().max().isPresent());
        System.out.println(palindrome("A man, a plan, a canal: Panama") + " " + palindrome("not one"));
        System.out.println(caesar("hello, world", 3) + " " + caesar(caesar("hello, world", 3), -3));

        String poem = """
            Roses are red
              violets are blue

            the end
            """;
        System.out.println(poem.lines().count() + " " + poem.lines().map(String::length).toList());
        System.out.println(poem.lines().map(String::strip).toList());
        System.out.println(poem.lines().filter(l -> !l.isBlank()).map(l -> l.strip().split(" ").length).toList());
        System.out.println(IntStream.range(0, poem.length()).filter(i -> poem.charAt(i) == 'r').boxed().toList());
        System.out.println(Arrays.stream(poem.split("\\s+")).map(String::length).toList());
        String longest = Arrays.stream(poem.split("\\s+")).max(Comparator.comparing(String::length)).get();
        System.out.println(longest);

        // Every second letter, letters in pairs, all windows
        String s = "abcdefg";
        System.out.println(IntStream.iterate(0, i -> i < s.length(), i -> i + 2).mapToObj(s::charAt).toList());
        System.out.println(IntStream.range(0, s.length() - 2).mapToObj(i -> s.substring(i, i + 3)).toList());
        System.out.println(IntStream.rangeClosed('a', 'g').mapToObj(c -> (char) c + "" + (char) (c - 32)).toList());
        System.out.println(new StringBuilder("xyz").chars().map(c -> c + 1).boxed().toList());
        String bits = "10011100";
        System.out.println(bits.chars().reduce(0, (n, c) -> 2 * n + c - '0') + " " + bits.chars().filter(c -> c == '1').count());
    }
}
