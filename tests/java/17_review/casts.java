// style: class
class Main {
    public static void main(String[] args) {
        char c = 'a'; int i = 3; long x = 5;
        System.out.println(((i)) & (((1L) * (x))));
        System.out.println((((c) * i)) & ((x)));
        System.out.println((((((char) c) * i)) & (((1L) * (Math.abs(-9L))))));
        x ^= (((((char) c) * i)) & (((1L) * (x))));
        System.out.println(x);
        c = (char) 70000; System.out.println((int) c + " " + (int) (char) -1 + " " + (int) (char) 1e300 + " " + (int) (char) (c * 100));
        c = 0; c--; System.out.println((int) c); c += 2; System.out.println((int) c); c -= 5; System.out.println((int) c++ + " " + (int) c); c = 1; c <<= 20; System.out.println((int) c);
        byte b = (byte) switch (i) { case 3 -> 300; default -> 1; }; System.out.println(b);
        System.out.println((char) switch (i) { case 3 -> 'a' + 1; default -> 'z'; });
        Class<?> k = (Class<?>) int.class; System.out.println(k + " " + int[].class.isArray() + " " + double.class.isPrimitive() + " " + String.class);
    }
}
