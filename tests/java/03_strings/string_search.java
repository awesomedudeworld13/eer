// style: top-level
// indexOf, lastIndexOf, regionMatches and friends, with every kind of start position.

int count(String text, String part) {
    int count = 0;
    for (int at = text.indexOf(part); at >= 0; at = text.indexOf(part, at + 1)) count++;
    return count;
}

int countApart(String text, String part) {
    int count = 0;
    int at = 0;
    while ((at = text.indexOf(part, at)) != -1) {
        count++;
        at += part.length();
    }
    return count;
}

String between(String text, String open, String close) {
    int from = text.indexOf(open);
    if (from < 0) return null;
    int to = text.indexOf(close, from + open.length());
    return to < 0 ? null : text.substring(from + open.length(), to);
}

String fileName(String path) {
    int dot = path.lastIndexOf('.');
    int slash = path.lastIndexOf('/');
    return path.substring(slash + 1, dot > slash ? dot : path.length());
}

void main() {
    String s = "abracadabra";
    System.out.println("indexOf('a') " + s.indexOf('a'));
    System.out.println("indexOf('a', 1) " + s.indexOf('a', 1));
    System.out.println("indexOf('a', 10) " + s.indexOf('a', 10));
    System.out.println("indexOf('a', 11) " + s.indexOf('a', 11));
    System.out.println("indexOf('a', -5) " + s.indexOf('a', -5));
    System.out.println("indexOf('a', 100) " + s.indexOf('a', 100));
    System.out.println("indexOf(97) " + s.indexOf(97));
    System.out.println("indexOf(bra) " + s.indexOf("bra"));
    System.out.println("indexOf(bra, 2) " + s.indexOf("bra", 2));
    System.out.println("indexOf(bra, 9) " + s.indexOf("bra", 9));
    System.out.println("indexOf(brb) " + s.indexOf("brb"));
    System.out.println("indexOf(all) " + s.indexOf("abracadabra"));
    System.out.println("indexOf(longer) " + s.indexOf("abracadabra!"));
    System.out.println("indexOf(empty) " + s.indexOf("") + " " + s.indexOf("", 4) + " " + s.indexOf("", 50));

    System.out.println("lastIndexOf('a') " + s.lastIndexOf('a'));
    System.out.println("lastIndexOf('a', 9) " + s.lastIndexOf('a', 9));
    System.out.println("lastIndexOf('a', 0) " + s.lastIndexOf('a', 0));
    System.out.println("lastIndexOf('b', 0) " + s.lastIndexOf('b', 0));
    System.out.println("lastIndexOf('a', -1) " + s.lastIndexOf('a', -1));
    System.out.println("lastIndexOf(abra) " + s.lastIndexOf("abra"));
    System.out.println("lastIndexOf(abra, 6) " + s.lastIndexOf("abra", 6));
    System.out.println("lastIndexOf(empty) " + s.lastIndexOf(""));

    System.out.println("startsWith(cad, 4) " + s.startsWith("cad", 4));
    System.out.println("startsWith(cad, 3) " + s.startsWith("cad", 3));
    System.out.println("startsWith(a, -1) " + s.startsWith("a", -1));
    System.out.println("startsWith(empty, 11) " + s.startsWith("", 11));
    System.out.println("startsWith(empty, 12) " + s.startsWith("", 12));
    System.out.println("regionMatches " + s.regionMatches(0, "xabra", 1, 4) + " " + s.regionMatches(7, s, 0, 4)
        + " " + s.regionMatches(8, s, 0, 4) + " " + s.regionMatches(true, 0, "ABRA", 0, 4));

    System.out.println("count(a) " + count(s, "a") + ", count(abra) " + count(s, "abra"));
    System.out.println("aaaa: overlapping " + count("aaaa", "aa") + ", apart " + countApart("aaaa", "aa"));
    System.out.println(between("<b>bold</b>", "<b>", "</b>") + " " + between("[x", "[", "]") + " "
        + between("()", "(", ")") + "|");
    System.out.println(fileName("/usr/lib/archive.tar.gz") + " " + fileName("readme") + " " + fileName("a.b/c") + " "
        + fileName("x.y"));

    String text = "to be or not to be";
    String longest = "";
    int start = 0;
    while (start <= text.length()) {
        int end = text.indexOf(' ', start);
        if (end == -1) end = text.length();
        String word = text.substring(start, end);
        if (word.length() > longest.length()) longest = word;
        System.out.print(word + "@" + start + " ");
        start = end + 1;
    }
    System.out.println("longest " + longest);

    int firstOnce = -1;
    String letters = "swiss";
    for (int i = 0; i < letters.length(); i++) {
        if (letters.indexOf(letters.charAt(i)) == letters.lastIndexOf(letters.charAt(i))) {
            firstOnce = i;
            break;
        }
    }
    System.out.println("first letter that appears once: " + letters.charAt(firstOnce));

    String vowels = "aeiou";
    String kept = "";
    for (char c : "programming language".toCharArray()) if (vowels.indexOf(c) < 0) kept += c;
    System.out.println("without vowels: " + kept);
    String unique = "";
    for (char c : "mississippi".toCharArray()) if (!unique.contains(String.valueOf(c))) unique += c;
    System.out.println("unique letters: " + unique);
    System.out.println("rotation: " + ("erbottlewat" + "erbottlewat").contains("waterbottle"));
    String haystack = "x".repeat(1000) + "needle" + "x".repeat(1000);
    System.out.println("needle at " + haystack.indexOf("needle") + ", from the end " + haystack.lastIndexOf("needle"));
}
