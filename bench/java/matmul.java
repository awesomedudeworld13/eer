// Multiplies double[][] matrices again and again, with loops in i-k-j order.

class Main {
    static final int ROUNDS = 500;

    static double[][] multiply(double[][] a, double[][] b) {
        int rows = a.length;
        int inner = b.length;
        int columns = b[0].length;
        double[][] result = new double[rows][columns];
        for (int i = 0; i < rows; i++) {
            double[] row = result[i];
            for (int k = 0; k < inner; k++) {
                double factor = a[i][k];
                double[] other = b[k];
                for (int j = 0; j < columns; j++) {
                    row[j] += factor * other[j];
                }
            }
        }
        return result;
    }

    public static void main(String[] args) {
        int n = args.length > 0 ? Integer.parseInt(args[0]) : 200;
        double[][] a = new double[n][n];
        double[][] b = new double[n][n];
        for (int i = 0; i < n; i++) {
            for (int j = 0; j < n; j++) {
                a[i][j] = (i * 7 + j * 3) % 10;
                // Each row adds up to about 1, so the products neither explode nor vanish.
                b[i][j] = (i * 5 + j * 11) % 10 / (4.5 * n);
            }
        }

        double sum = 0;
        for (int round = 0; round < ROUNDS; round++) {
            a = multiply(a, b);
            for (int i = 0; i < n; i++) {
                sum += a[i][i];
            }
        }
        System.out.println("sum of the diagonals: " + (long) (sum * 1e6));
    }
}
