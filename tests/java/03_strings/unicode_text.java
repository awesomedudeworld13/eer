// style: class
// uses: non-ASCII characters (all in the Basic Multilingual Plane)
public class UnicodeText {
    static String codes(String s) {
        StringBuilder sb = new StringBuilder();
        for (int i = 0; i < s.length(); i++) sb.append(i > 0 ? " " : "").append((int) s.charAt(i));
        return sb.toString();
    }

    public static void main(String[] args) {
        // Lengths and positions count characters, not bytes.
        for (String s : new String[] {"héllo", "naïve café", "€100", "Привет", "こんにちは", "Ωmega", "a\u0301"}) {
            System.out.println(s + ": length " + s.length() + ", first " + s.charAt(0) + ", last " + s.charAt(s.length() - 1)
                + ", reversed " + new StringBuilder(s).reverse());
        }
        System.out.println("codes " + codes("aé€あ"));
        System.out.println("escapes " + "caf\u00e9".equals("café") + " " + '\u20AC' + " " + (int) '€' + " " + (char) 233);

        String s = "crème brûlée";
        System.out.println(s.indexOf('b') + " " + s.indexOf("û") + " " + s.substring(6) + " " + s.replace('é', 'e'));
        System.out.println(s.split(" ")[1].length() + " " + s.contains("lée") + " " + s.startsWith("cr"));
        System.out.println(s.toUpperCase() + " " + "ÀÉÎÕÜ Ñ".toLowerCase());
        System.out.println("ПРИВЕТ".toLowerCase() + " " + "αβγ".toUpperCase());
        System.out.println("é".compareTo("e") + " " + "z".compareTo("é") + " " + "É".equalsIgnoreCase("é"));
        System.out.println("hash " + "é".hashCode() + " " + "日本".hashCode());

        System.out.println(Character.isLetter('é') + " " + Character.isLetter('あ') + " " + Character.isLetter('€')
            + " " + Character.isUpperCase('É') + " " + Character.isDigit('é') + " " + Character.toUpperCase('ü'));
        char c = 'à';
        c++;
        System.out.println(c + " " + (int) c + " " + (c > 'z'));

        StringBuilder sb = new StringBuilder("日本語");
        sb.insert(1, '-').append("→").setCharAt(0, '月');
        System.out.println(sb + " " + sb.length());
        System.out.println(String.format("[%5s] [%-5s] [%c]", "né", "né", 'ß'));
        System.out.println("─".repeat(3) + "│" + "░▒▓█");

        // strip knows more kinds of space than trim.
        String spaced = "\u2003wide\u2003";
        System.out.println(spaced.trim().length() + " " + spaced.strip().length() + " " + "\u2003".isBlank());
        switch ("naïve".charAt(2)) {
            case 'i': System.out.println("plain i"); break;
            case 'ï': System.out.println("i with two dots"); break;
        }
        int größe = 3;
        System.out.println("größe " + größe);
    }
}
