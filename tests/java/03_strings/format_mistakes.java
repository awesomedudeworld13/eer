// style: class
import java.util.*;

// Formats that Java refuses, and what is printed before it notices.
public class FormatMistakes {
    static class Loud {
        public String toString() {
            System.out.print("<asked>");
            return "loud";
        }
    }

    static void show(String format, Object... args) {
        try {
            System.out.println(format + " -> [" + String.format(format, args) + "]");
        } catch (IllegalFormatException e) {
            System.out.println(format + " -> " + e);
        }
    }

    public static void main(String[] args) {
        String[] formats = {
            "%", "%5", "%q", "%5!", "%.f", "%-d", "%0d", "%--5d", "%+ d", "%-05d", "%0$d", "%<d", "%2$d", "%d %d",
            "%.2d", "%#d", "%,x", "%+x", "%(o", "%#s", "%+s", "%,e", "%(a", "%#g", "%05c", "%.1c", "%5n", "%.3%",
            "%-%", "%#%", "%F", "%D", "%99999999999d", "%99999999999$d", "%1$-d", "%+ E", "%d %q",
        };
        for (String format : formats) show(format, 1);

        Object[] values = {"text", 1.5, 2.5f, 'c', true, 7, 8L, (byte) -9, null, -5, 0x110000};
        for (String format : new String[] {"%d", "%x", "%f", "%c", "%b", "%s", "%h", "%.1a", "%5.1g|", "%-6S|"}) {
            for (Object value : values) show(format, value);
        }
        show("%s %s", (Object[]) null);
        show("%s", new Object[0]);

        // printf writes what comes before the mistake, unless the format itself is wrong.
        try {
            System.out.printf("one %d two %d three%n", 1, "x");
        } catch (IllegalFormatConversionException e) {
            System.out.println("<- " + e.getMessage() + " " + e.getConversion());
        }
        try {
            System.out.printf("one %s two %q%n", new Loud());
        } catch (UnknownFormatConversionException e) {
            System.out.println("<- " + e.getMessage() + " " + e.getConversion());
        }
        try {
            System.out.printf("one %d%n");
        } catch (MissingFormatArgumentException e) {
            System.out.println("<- " + e.getMessage() + " " + e.getFormatSpecifier());
        }
        System.out.printf("one %d two %s%n", 1, new Loud()).printf("%s", "again\n").println("and on");

        StringBuilder text = new StringBuilder("start:");
        Formatter f = new Formatter(text);
        f.format("%03d", 7).format(" %s", "x");
        System.out.println(f + "|" + text);
        try {
            f.format("%d %d", 8);
        } catch (MissingFormatArgumentException e) {
            System.out.println(text);
        }
        f.close();
        try {
            f.format("more");
        } catch (FormatterClosedException e) {
            System.out.println(e);
        }

        System.out.println(String.format(Locale.US, "%,.2f", 12345.678) + String.format(Locale.GERMANY, " %,.2f", 12345.678));
        Locale.setDefault(Locale.US);
        System.out.println(String.format(Locale.ROOT, "%,d", -1234567) + " " + Locale.US + " " + Locale.getDefault());
    }
}
