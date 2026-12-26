// style: class
import java.util.*;
import java.util.regex.*;
import java.util.stream.*;
import java.nio.charset.StandardCharsets;

public class Main {
    static void p(Object... xs) { StringBuilder b = new StringBuilder(); for (Object x : xs) b.append(x).append(" | "); System.out.println(b); }
    static void t(Runnable r) { try { r.run(); System.out.println("fine"); } catch (RuntimeException e) { System.out.println(e.getClass().getSimpleName() + ": " + e.getMessage()); } }
    public static void main(String[] args) {
        p("a,b;c".split("[,;]").length, Arrays.toString("a1b22c".split("\\d+")), Arrays.toString(" x  y ".split(" ")), Arrays.toString("abc".split("")), Arrays.toString("a,b,c".split(",", 2)), Arrays.toString("".split(",")), Arrays.toString("a,,".split(",", -1)));
        p("hello".indexOf('l', 3), "hello".indexOf("lo"), "hello".lastIndexOf('l'), "hello".charAt(1), "hello".substring(1, 3), "hello".startsWith("ell", 1), "hello".endsWith(""), "a\tb".length(), "abc".compareToIgnoreCase("ABD"), "abc".compareTo("abcde"), "x".equals(null));
        p("  a b ".strip() + "|", "  a ".stripLeading() + "|", "  a ".stripTrailing() + "|", "a.b.c".replace(".", ""), "aaa".replaceFirst("a", "b"), "a.b".replaceAll(".", "x"), "John Smith".replaceAll("(\\w+) (\\w+)", "$2, $1"), "Ünï".toUpperCase(), "ß".toUpperCase(), "TITLE".toLowerCase());
        Matcher m = Pattern.compile("(?<key>[a-z]+)=(?<val>\\d+)").matcher("a=1, bb=22,c=x");
        while (m.find()) p(m.group(), m.group(1), m.group("val"), m.start(), m.end(2), m.groupCount());
        p("2024-01-15".matches("\\d{4}-\\d{2}-\\d{2}"), Pattern.matches("a*b", "aaab"), Pattern.compile("^b", Pattern.MULTILINE).matcher("a\nb").find(), Pattern.compile("AB", Pattern.CASE_INSENSITIVE).matcher("xab").find(), "aXbXc".split("(?=X)").length, "foobar".replaceAll("(?<=foo)bar", "!"), "aabbcc".replaceAll("(.)\\1", "$1"), Pattern.compile("\\b\\w").matcher("hello big world").replaceAll(r -> r.group().toUpperCase()), "a+b".split(Pattern.quote("+")).length, "x1y2".replaceAll("[^0-9]", ""), "aaa".replaceAll("a{2}?", "b"), "<a><b>".replaceAll("<.+?>", "#"));
        p(String.format("%08.3f|%+.2e|%-6s|%6s|%c|%05d|%,.2f|%(d|% d|%#x|%o|%s|%S|%h|%n", 3.14159, 12345.678, "ab", "cd", 'x', -42, 1234567.891, -5, 5, 255, 8, null, "up", "hi").trim(), String.format("%2$s %1$s %s", "a", "b"), String.format("%.3s|%10.2f|%b|%x", "abcdef", 2.345, null, -1L), String.format("%5c|%-5b|%5.1f%%", 'z', true, 99.95), String.format("%d %d %d", (byte) 1, 2L, new java.math.BigInteger("12345678901234567890")));
        p(1.0, 100.0, 1e7, 1.0E-3, 0.0001, 123456789.0, 1e21, 0.1f, 1.0f / 3, 1e10f, Double.MAX_VALUE, Float.MIN_VALUE, (double) 0.1f, 3.0e-10, 9007199254740993.0, 4.35, 2.0 / 3, 1.1 * 1.1, -0.0, 0.1 + 0.7);
        p(Double.parseDouble("1e3"), Double.parseDouble(" -.5 "), Double.parseDouble("0x1p4"), Double.valueOf("NaN"), Double.parseDouble("-Infinity"), Integer.parseInt("+7"), Integer.valueOf("12"), Long.parseLong("-9223372036854775808"), Integer.decode("0x1F"), Integer.parseUnsignedInt("4294967295"), Integer.toUnsignedString(-1), Byte.parseByte("-128"), Integer.toOctalString(8), Long.toBinaryString(5), Double.toString(5), Integer.reverse(1), Integer.rotateLeft(0x80000001, 1), Long.bitCount(-1L), Character.isDigit('5'), Character.isWhitespace('\t'), (char) ('a' + 1), 'a' + 1, (int) 'a', Character.toString('c'), Character.valueOf('d'), Character.isLetterOrDigit('_'));
        t(() -> Integer.parseInt(""));
        t(() -> Integer.parseInt("12a"));
        t(() -> Integer.parseInt(null));
        t(() -> Double.parseDouble("x"));
        t(() -> "abc".charAt(9));
        t(() -> new int[2][-1].hashCode());
        t(() -> List.of(1, 2).get(1));
        t(() -> new LinkedList<>().getFirst());
        t(() -> Map.of("a", 1, "a", 2));
        t(() -> new ArrayList<>(List.of(1)).listIterator().set(3));
        t(() -> { throw new IllegalStateException(); });
        t(() -> Objects.requireNonNull(null, "must"));
        t(() -> Optional.empty().get());
        t(() -> new Scanner("5").nextInt());
        t(() -> Collections.unmodifiableList(new ArrayList<>()).add(null));
        
        t(() -> String.format("%d", "s"));
        t(() -> "a".repeat(-1));
        t(() -> new ArrayList<Integer>(-1));
        t(() -> List.of(1, null));
        t(() -> Arrays.asList(1, 2).add(3));
        t(() -> new TreeMap<String, Integer>().firstKey());
        t(() -> new PriorityQueue<Integer>().remove());
        t(() -> Pattern.compile("("));
        t(() -> System.out.println(5 % 0));
        t(() -> System.out.println(5.0 % 0));
        t(() -> Math.toIntExact(1L << 40));
        t(() -> Math.addExact(Integer.MAX_VALUE, 1));
        t(() -> new int[3].clone()[3]++);
        t(() -> "abc".subSequence(2, 1));
        t(() -> new StringBuilder("ab").insert(5, "x"));
        t(() -> new StringBuilder("ab").deleteCharAt(2));
        t(() -> new ArrayDeque<Integer>().addFirst(null));
        t(() -> new ArrayList<>(List.of(1, 2)).subList(1, 5));
        t(() -> Stream.of(1, 1).collect(Collectors.toMap(x -> x, x -> x)));
        p(Math.round(2.5), Math.round(-2.5), Math.round(0.49999999999999994), Math.rint(2.5), Math.floor(-1.1), Math.ceil(-0.5), Math.pow(2, 0.5), Math.hypot(3, 4), Math.cbrt(27), Math.atan2(1, -1), Math.log10(1000), Math.exp(1), Math.toDegrees(Math.PI), Math.signum(-3.0), Math.abs(Integer.MIN_VALUE), Math.floorMod(-3, 5), Math.clamp(15, 0, 10), Math.sin(1), Math.tanh(0.5), Math.log1p(1e-10), Math.ulp(1.0), Math.nextUp(1.0), Math.fma(2.0, 3.0, 1.0));
        StringBuilder sb = new StringBuilder();
        sb.append(1).append('a').append(2.5).append(true).append((Object) null).append("xyz", 1, 2).insert(0, 9L);
        p(sb, sb.length(), sb.indexOf("true"), sb.lastIndexOf("l"), sb.substring(3), sb.replace(0, 2, "QQ"), sb.delete(2, 4), sb.reverse(), sb.compareTo(new StringBuilder("a")), sb.isEmpty(), sb.chars().filter(c -> c == 'l').count());
        Random r = new Random(42);
        p(r.nextInt(100), r.nextInt(), r.nextDouble(), r.nextBoolean(), r.nextLong(), r.nextGaussian(), r.nextInt(5, 10), r.nextFloat(), r.ints(3, 0, 10).boxed().toList());
        List<Integer> sh = new ArrayList<>(List.of(1, 2, 3, 4, 5, 6));
        Collections.shuffle(sh, new Random(7));
        p(sh, Collections.max(sh), Collections.frequency(sh, 3));
        Collections.rotate(sh, 2);
        Collections.swap(sh, 0, 5);
        p(sh, Collections.nCopies(2, "z"), Collections.emptyList(), Collections.disjoint(sh, List.of(9)));
        p("héllo€😀".getBytes(StandardCharsets.UTF_8).length, new String(new byte[] {72, 105}, StandardCharsets.UTF_8), Arrays.toString("é".getBytes(StandardCharsets.UTF_8)), String.valueOf(new char[] {'o', 'k'}), new String(new char[] {'a', 'b', 'c'}, 1, 2), "a-b".chars().map(Character::toUpperCase).mapToObj(c -> "" + (char) c).collect(Collectors.joining()), "Abc".codePointAt(0), "abc".hashCode(), "x\ny".lines().toList(), "%s".formatted("q"), "ab".concat("cd"), "abab".indexOf("ab", 1), "a".compareTo("b"), "tab\there", "q\"uote\\", 'x' + "" + '\'', "\u0041");
        Scanner sc = new Scanner("12 abc 3.5\nline two\n7");
        p(sc.nextInt(), sc.next(), sc.nextDouble(), sc.nextLine(), sc.nextLine(), sc.hasNextInt(), sc.nextInt(), sc.hasNext());
        StringTokenizer st = new StringTokenizer("a b,c", " ,");
        p(st.countTokens(), st.nextToken(), st.nextToken());
        StringJoiner sj = new StringJoiner(", ", "[", "]");
        sj.add("x").add("y");
        p(sj, sj.length(), Objects.hash(1, "a", null), Objects.equals(null, null), Arrays.asList(1, null), Objects.toString(null, "def"), List.of(1, 2).hashCode(), Map.of("a", 1).hashCode(), Set.of(5).hashCode(), Double.hashCode(1.5), Boolean.hashCode(true), Long.hashCode(1L << 33), "".hashCode(), Arrays.hashCode(new double[] {1, 2}), new int[0].length, Character.getNumericValue('z'), Optional.of(3));
    }
}
