// style: class
public class Main {
    static abstract class Shape<T extends Shape<T>> { abstract T me(); }
    static class Sq extends Shape<Sq> { Sq me() { return this; } }
    static class Q { void f(Object o) { } }
    public static void main(String[] args) { System.out.println(new Sq().me() != null); }
}
