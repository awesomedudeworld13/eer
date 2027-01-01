// style: class
// The methods of `Object`, called on arrays that nothing else uses as objects.
class Main {
    public static void main(String[] args) {
        System.out.println(new int[] {1}.equals(null));
        String[][] names = {{"a"}};
        System.out.println(names[0].equals(names));
        long[] numbers = new long[2];
        System.out.println(numbers.hashCode() == numbers.hashCode());
        System.out.println(new double[1].getClass() == new double[2].getClass());
    }
}
