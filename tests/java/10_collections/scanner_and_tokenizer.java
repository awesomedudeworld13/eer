// style: class
// uses: Scanner on a text, StringTokenizer, StringJoiner
import java.util.*;

public class ScannerAndTokenizer {
    public static void main(String[] args) {
        Scanner numbers = new Scanner("3 10 -20\n  30 2.5 word true");
        int n = numbers.nextInt();
        int sum = 0;
        for (int i = 0; i < n; i++) sum += numbers.nextInt();
        System.out.println(sum + " " + numbers.hasNextInt() + " " + numbers.nextDouble() + " " + numbers.next() + " "
            + numbers.nextBoolean() + " " + numbers.hasNext());

        // nextInt leaves the end of the line, so the next nextLine is empty.
        Scanner lines = new Scanner("2\nfirst line\nsecond line\n\nlast");
        int count = lines.nextInt();
        System.out.println(count + " [" + lines.nextLine() + "] [" + lines.nextLine() + "] [" + lines.nextLine() + "] ["
            + lines.nextLine() + "] " + lines.hasNextLine() + " [" + lines.nextLine() + "] " + lines.hasNextLine());

        Scanner words = new Scanner("to be or 2 be");
        int texts = 0;
        int ints = 0;
        while (words.hasNext()) {
            if (words.hasNextInt()) ints += words.nextInt();
            else texts += words.next().length();
        }
        System.out.println(texts + " " + ints);
        try {
            words.next();
        } catch (NoSuchElementException e) {
            System.out.println("nothing left");
        }
        try {
            new Scanner("abc").nextInt();
        } catch (InputMismatchException e) {
            System.out.println("not a number");
        }

        StringTokenizer tokens = new StringTokenizer("  the quick  brown fox ");
        System.out.print(tokens.countTokens() + " ");
        while (tokens.hasMoreTokens()) System.out.print("[" + tokens.nextToken() + "]");
        System.out.println();
        StringTokenizer parts = new StringTokenizer("a,b;c,,d", ",;");
        System.out.print(parts.countTokens() + " ");
        while (parts.hasMoreTokens()) System.out.print("[" + parts.nextToken() + "]");
        System.out.println();
        StringTokenizer sum2 = new StringTokenizer("12+7-3", "+-", true);
        int total = Integer.parseInt(sum2.nextToken());
        while (sum2.hasMoreTokens()) {
            boolean plus = sum2.nextToken().equals("+");
            int value = Integer.parseInt(sum2.nextToken());
            total += plus ? value : -value;
        }
        System.out.println(total);

        StringJoiner joiner = new StringJoiner(", ", "{", "}");
        joiner.setEmptyValue("nothing");
        System.out.print(joiner + " ");
        joiner.add("a").add("b");
        System.out.println(joiner + " " + joiner.length() + " " + new StringJoiner("-").add("x").add("").add("y"));
    }
}
