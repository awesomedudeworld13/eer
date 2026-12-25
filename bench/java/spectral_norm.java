// Largest singular value of an endless matrix, by repeated multiplication: division and addition of doubles.

class Main {
    /** The matrix entry at row i, column j. */
    static double entry(int i, int j) {
        return 1.0 / ((i + j) * (i + j + 1) / 2 + i + 1);
    }

    /** out = A * v */
    static void multiply(double[] v, double[] out) {
        for (int i = 0; i < out.length; i++) {
            double sum = 0;
            for (int j = 0; j < v.length; j++) {
                sum += entry(i, j) * v[j];
            }
            out[i] = sum;
        }
    }

    /** out = transpose(A) * v */
    static void multiplyTransposed(double[] v, double[] out) {
        for (int i = 0; i < out.length; i++) {
            double sum = 0;
            for (int j = 0; j < v.length; j++) {
                sum += entry(j, i) * v[j];
            }
            out[i] = sum;
        }
    }

    public static void main(String[] args) {
        int n = args.length > 0 ? Integer.parseInt(args[0]) : 3000;
        double[] u = new double[n];
        double[] v = new double[n];
        double[] temp = new double[n];
        for (int i = 0; i < n; i++) {
            u[i] = 1.0;
        }

        for (int round = 0; round < 10; round++) {
            multiply(u, temp);
            multiplyTransposed(temp, v);
            multiply(v, temp);
            multiplyTransposed(temp, u);
        }

        double uv = 0;
        double vv = 0;
        for (int i = 0; i < n; i++) {
            uv += u[i] * v[i];
            vv += v[i] * v[i];
        }
        System.out.println("norm: " + (long) (Math.sqrt(uv / vv) * 1e9));
    }
}
