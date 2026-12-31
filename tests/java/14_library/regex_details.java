import java.util.regex.*;
public class Main {
    static void t(int flags, String p, String t) {
        Matcher m = Pattern.compile(p, flags).matcher(t);
        StringBuilder o = new StringBuilder(flags + " " + p + " / " + t.replace("\n","~").replace("\r","R") + ":");
        while (m.find()) { o.append(" " + m.start() + "-" + m.end()); for (int g = 1; g <= m.groupCount(); g++) o.append("," + m.start(g) + ":" + m.end(g)); }
        System.out.println(o);
    }
    public static void main(String[] a) {
        for (String t : new String[]{"éa", "aé", "é", "a é b", "é1", "ß_", "", "1€", "日a"}) for (String p : new String[]{"\\b", "\\B", "\\w"}) for (int f : new int[]{0, 256}) t(f, p, t);
        for (int f : new int[]{0, 8, 9}) for (String p : new String[]{"^", "$", "^$", "\\s|^", "\\A", "\\Z", "\\z"}) for (String t : new String[]{"", "a", "a\n", "a\nb", "\n", "\n\n", "a\r\nb", "\r\n", "a\r"}) t(f, p, t);
        for (String p : new String[]{"(^)*", "(^)+", "(^){0,2}", "(^)?", "(^)*a", "(\\B)*\\w", "(\\b)?a", "(a?)*", "(a?)+", "(a?){2}", "(a?){0,3}", "(a*)*", "(a*)+b", "(a|b?)*", "((?=a))*a", "((?=a))+a", "((?=a)){2}a", "((?=a))?a", "((?=a))*?a", "(a??)*", "(|a)*", "(|a)+", "(a|)*b", "((?<=a))*+b", "()*a", "(())*a", "(\\b|a)*", "(?:(a)|b)*", "(?:(a)|b?)*", "((a)|b)*", "(a(b)?)*", "($){0,2}", "($)?","(a){0,2}","(ab){0,2}","(a|b){0,2}","(a)?","(a)??b"})
            for (String t : new String[]{"", "a", "ab", "aab", "ba", "aba"}) t(0, p, t);
    }
}
