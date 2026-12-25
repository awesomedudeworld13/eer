// Counts the iterations needed for each point of the Mandelbrot set: a tight loop on doubles.

class Main {
    static final int LIMIT = 500;

    /** How many steps the point takes to escape, or LIMIT if it never does. */
    static int iterations(double cr, double ci) {
        double zr = 0;
        double zi = 0;
        int count = 0;
        while (count < LIMIT && zr * zr + zi * zi <= 4.0) {
            double next = zr * zr - zi * zi + cr;
            zi = 2 * zr * zi + ci;
            zr = next;
            count++;
        }
        return count;
    }

    public static void main(String[] args) {
        int size = args.length > 0 ? Integer.parseInt(args[0]) : 1600;
        long total = 0;
        int inside = 0;
        for (int y = 0; y < size; y++) {
            double ci = 2.0 * y / size - 1.0;
            for (int x = 0; x < size; x++) {
                double cr = 3.0 * x / size - 2.0;
                int count = iterations(cr, ci);
                total += count;
                if (count == LIMIT) {
                    inside++;
                }
            }
        }
        System.out.println("iterations: " + total);
        System.out.println("points inside: " + inside);
    }
}
