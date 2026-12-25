// style: class
// uses: argument positions, precision on text, upper case conversions and other rare format flags
public class FormatRareFlags {
    static void show(String format, Object... values) {
        System.out.println(format + " = [" + String.format(format, values) + "]");
    }

    public static void main(String[] args) {
        show("%2$s %1$s", "world", "hello");
        show("%1$s %1$s %2$d", "again", 5);
        show("%1$d %1$x %1$o", 255);
        show("%2$s %s %s", "a", "b");
        show("%s %<s", "same");
        show("%d %<05d %<,d", 1234);

        show("%.3s", "abcdef");
        show("%.10s", "abc");
        show("%8.3s", "abcdef");
        show("%-8.3s", "abcdef");
        show("%.0s", "abc");
        show("%.2b", true);

        show("%S", "Mixed case");
        show("%10S", "right");
        show("%B", true);
        show("%C", 'q');
        show("%E", 12345.678);
        show("%X", 48879);

        show("% d", 42);
        show("% d", -42);
        show("%(d", -42);
        show("%(d", 42);
        show("%(,.2f", -1234.5);
        show("%#x", 255);
        show("%#o", 8);
        show("%#010x", 255);
        show("%+d", 0);
        show("%(8d", -42);
        show("% 6d", 42);
        show("%h", "hello");
        show("%-6d|", 42);
        show("%+06d", 42);
        show("%+06d", -42);
        show("%5%");
        show("%-5%");
        show("%,.3f", 9999.9999);
        show("%0,12.2f", 12345.678);
        show("%-,12.2f", 12345.678);
    }
}
