public class Counter {
    private static int count = (int) Settings.scale;
    public static int next() { return ++count; }
    public static void main(String[] args) { System.out.println("not this one"); }
}
