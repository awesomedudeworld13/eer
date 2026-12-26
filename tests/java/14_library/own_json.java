// style: class
import java.util.*;

class Main {
    static class Json { final Object value; Json(Object value) { this.value = value; } public String toString() { return "Json(" + value + ")"; } }
    static class JsonOutput { final StringBuilder out = new StringBuilder(); void field(String s, Object o) { out.append(s).append('=').append(o).append(';'); } }
    record Point(int x, int y) { String toJson() { return "{" + x + "," + y + "}"; } }
    static class Line { Point a = new Point(1, 2); transient int cache = 3; String toJson() { return "[" + a.toJson() + cache + "]"; } }

    static String toJson(Object o) { return "own " + o; }
    static Json fromJson(String text) { return new Json(text.length()); }

    public static void main(String[] args) {
        System.out.println(toJson(5) + " " + fromJson("abc") + " " + new Point(3, 4).toJson() + " " + new Line().toJson());
        JsonOutput out = new JsonOutput();
        out.field("a", List.of(1));
        System.out.println(out.out);
    }
}
