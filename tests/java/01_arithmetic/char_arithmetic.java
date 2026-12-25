// style: top-level
// A char is an unsigned 16-bit number that prints as a letter.

char shift(char c, int by) {
    if (c >= 'a' && c <= 'z') return (char) ('a' + (c - 'a' + by + 26) % 26);
    if (c >= 'A' && c <= 'Z') return (char) ('A' + (c - 'A' + by + 26) % 26);
    return c;
}

void main() {
    char c = 'a';
    System.out.println("c = " + c);
    System.out.println("c + 1 = " + (c + 1));
    System.out.println("(char) (c + 1) = " + (char) (c + 1));
    System.out.println(c + 1);
    System.out.println(c);
    System.out.println('a' + 'b');
    System.out.println((char) ('a' + 2));
    System.out.println("" + 'a' + 'b');
    System.out.println('a' + 'b' + "" + 'a' + 'b');
    c++;
    System.out.println("after c++: " + c);
    c += 2;
    System.out.println("after c += 2: " + c);
    c -= 1;
    System.out.println("after c -= 1: " + c);
    c *= 1.1;
    System.out.println("after c *= 1.1: " + c + " " + (int) c);
    System.out.println("c++ gives " + c++ + ", then " + c);
    System.out.println("++c gives " + ++c);

    char zero = '\0';
    zero--;
    System.out.println("'\\0' - 1 = " + (zero & 0xFFFF));
    zero++;
    System.out.println("and back = " + (zero & 0xFFFF));
    System.out.println("-'a' = " + -'a' + ", +'a' = " + +'a' + ", ~'a' = " + ~'a');

    System.out.println("'7' - '0' = " + ('7' - '0'));
    System.out.println("(char) ('0' + 7) = " + (char) ('0' + 7));
    System.out.println("'Z' - 'A' = " + ('Z' - 'A'));
    System.out.println("'a' - 'A' = " + ('a' - 'A'));
    System.out.println("'a' < 'b' = " + ('a' < 'b') + ", 'a' == 97 = " + ('a' == 97) + ", 'Z' > 'a' = " + ('Z' > 'a'));
    System.out.println("'a' * 2 = " + 'a' * 2 + ", 'a' / 2.0 = " + 'a' / 2.0);
    System.out.println("'a' + 0L = " + ('a' + 0L) + ", 'a' + 0.5f = " + ('a' + 0.5f));

    for (char x = 'a'; x <= 'z'; x++) System.out.print(x);
    System.out.println();
    for (char x = 'z'; x >= 'a'; x -= 5) System.out.print(x + " ");
    System.out.println();
    for (char x = 'A'; x < 'F'; x++) System.out.print(x + 0 + " ");
    System.out.println();

    int[] counts = new int[26];
    String text = "the quick brown fox jumps over the lazy dog";
    for (int i = 0; i < text.length(); i++) {
        char x = text.charAt(i);
        if (x != ' ') counts[x - 'a']++;
    }
    for (int i = 0; i < counts.length; i++) {
        if (counts[i] > 1) System.out.print((char) (i + 'a') + "" + counts[i] + " ");
    }
    System.out.println();

    String word = "Hello, World";
    String shifted = "";
    for (int i = 0; i < word.length(); i++) shifted += shift(word.charAt(i), 3);
    System.out.println(shifted);
    String restored = "";
    for (int i = 0; i < shifted.length(); i++) restored += shift(shifted.charAt(i), -3);
    System.out.println(restored);

    // The type of the conditional decides whether a letter or a number appears.
    boolean yes = true;
    int number = 0;
    System.out.println(yes ? 'x' : 0);
    System.out.println(yes ? 'x' : number);
    System.out.println(yes ? c : '-');
    System.out.println(!yes ? 1.5 : 'x');

    char[] letters = {'j', 'a', 'v', 'a'};
    letters[0] -= 32;
    letters[1]++;
    System.out.println(letters);
    System.out.println(letters.length + " letters, last " + letters[letters.length - 1]);
    System.out.println(String.valueOf(letters) + "!");
    System.out.println("sum " + (letters[0] + letters[1]));
    int asInt = 'A';
    long asLong = 'A';
    double asDouble = 'A';
    System.out.println(asInt + " " + asLong + " " + asDouble);
    char fromHex = 0x41;
    char fromEscape = '\u0042';
    char fromOctal = '\103';
    System.out.println(fromHex + "" + fromEscape + fromOctal);
}
