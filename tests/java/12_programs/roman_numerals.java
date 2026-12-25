// style: top-level
import java.util.*;

enum Numeral {
    M(1000), CM(900), D(500), CD(400), C(100), XC(90), L(50), XL(40), X(10), IX(9), V(5), IV(4), I(1);

    final int value;

    Numeral(int value) { this.value = value; }
}

String toRoman(int n) {
    if (n < 1 || n > 3999) throw new IllegalArgumentException(n + " cannot be written");
    StringBuilder sb = new StringBuilder();
    for (Numeral r : Numeral.values()) {
        while (n >= r.value) {
            sb.append(r);
            n -= r.value;
        }
    }
    return sb.toString();
}

int valueOf(char c) {
    return switch (c) {
        case 'I' -> 1;
        case 'V' -> 5;
        case 'X' -> 10;
        case 'L' -> 50;
        case 'C' -> 100;
        case 'D' -> 500;
        case 'M' -> 1000;
        default -> throw new IllegalArgumentException("not a numeral: " + c);
    };
}

// A smaller letter in front of a larger one is taken away.
int fromRoman(String s) {
    int total = 0;
    for (int i = 0; i < s.length(); i++) {
        int value = valueOf(s.charAt(i));
        if (i + 1 < s.length() && value < valueOf(s.charAt(i + 1))) total -= value;
        else total += value;
    }
    return total;
}

boolean isValid(String s) {
    try {
        int n = fromRoman(s);
        return n > 0 && n < 4000 && toRoman(n).equals(s);
    } catch (IllegalArgumentException e) {
        return false;
    }
}

String calculate(String expression) {
    String[] parts = expression.split(" ");
    int a = fromRoman(parts[0]);
    int b = fromRoman(parts[2]);
    int result = switch (parts[1]) {
        case "+" -> a + b;
        case "-" -> a - b;
        case "*" -> a * b;
        case "/" -> a / b;
        default -> throw new IllegalArgumentException("operator " + parts[1]);
    };
    return toRoman(result);
}

String inWords(int n) {
    String[] small = {"zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
        "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen"};
    String[] tens = {"", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"};
    if (n < 0) return "minus " + inWords(-n);
    if (n < 20) return small[n];
    if (n < 100) return tens[n / 10] + (n % 10 > 0 ? "-" + small[n % 10] : "");
    if (n < 1000) return small[n / 100] + " hundred" + (n % 100 > 0 ? " and " + inWords(n % 100) : "");
    String[] scales = {"thousand", "million", "billion"};
    int scale = 1000;
    int i = 0;
    while (i < 2 && n / 1000 >= scale) {
        scale *= 1000;
        i++;
    }
    return inWords(n / scale) + " " + scales[i] + (n % scale > 0 ? " " + inWords(n % scale) : "");
}

void main() {
    for (int n : new int[] {1, 4, 9, 14, 40, 90, 400, 444, 1666, 1994, 2024, 3999}) System.out.print(n + "=" + toRoman(n) + " ");
    System.out.println();

    int wrong = 0;
    int longest = 0;
    int total = 0;
    Set<String> all = new HashSet<>();
    for (int n = 1; n < 4000; n++) {
        String r = toRoman(n);
        if (fromRoman(r) != n || !isValid(r)) wrong++;
        if (r.length() > toRoman(Math.max(longest, 1)).length()) longest = n;
        total += r.length();
        all.add(r);
    }
    System.out.println("wrong " + wrong + ", different " + all.size() + ", longest " + longest + " " + toRoman(longest)
        + ", letters " + total);

    String[] candidates = {"XIV", "IIII", "IC", "VX", "", "MMMCMXCIX", "MMMM", "ABC", "iv"};
    for (String s : candidates) System.out.print(s + " " + isValid(s) + ", ");
    System.out.println();
    for (String e : new String[] {"XX + II", "M - I", "XII * XII", "C / III", "I - I", "X ^ II", "X + Q", "MMM + MMM"}) {
        try {
            System.out.println(e + " = " + calculate(e));
        } catch (IllegalArgumentException problem) {
            System.out.println(e + ": " + problem.getMessage());
        }
    }
    List<String> kings = new ArrayList<>(List.of("Louis IX", "Louis VIII", "Louis XIV", "George V", "George II", "Louis IV"));
    kings.sort(Comparator.comparing((String k) -> k.split(" ")[0]).thenComparing(k -> fromRoman(k.split(" ")[1])));
    System.out.println(kings);
    int[] numbers = {0, 13, 21, 80, 100, 342, 1000, 12_345, 1_000_001, 2_147_483_647, -7};
    for (int n : numbers) System.out.println(n + " " + inWords(n));
}
