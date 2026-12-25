// style: class
import java.util.Arrays;
import java.util.function.DoubleUnaryOperator;
import java.util.function.IntToDoubleFunction;

public class MatrixOperations {
    static class Matrix {
        private final int rows;
        private final int columns;
        private final double[][] cells;

        Matrix(int rows, int columns) {
            this.rows = rows;
            this.columns = columns;
            cells = new double[rows][columns];
        }

        Matrix(double[][] values) {
            this(values.length, values[0].length);
            for (int r = 0; r < rows; r++) cells[r] = values[r].clone();
        }

        static Matrix identity(int size) {
            Matrix m = new Matrix(size, size);
            for (int i = 0; i < size; i++) m.cells[i][i] = 1;
            return m;
        }

        double get(int r, int c) { return cells[r][c]; }

        Matrix plus(Matrix o) {
            requireSame(rows == o.rows && columns == o.columns, "add", o);
            Matrix sum = new Matrix(rows, columns);
            for (int r = 0; r < rows; r++) for (int c = 0; c < columns; c++) sum.cells[r][c] = cells[r][c] + o.cells[r][c];
            return sum;
        }

        Matrix times(Matrix o) {
            requireSame(columns == o.rows, "multiply", o);
            Matrix product = new Matrix(rows, o.columns);
            for (int r = 0; r < rows; r++) {
                for (int k = 0; k < columns; k++) {
                    double x = cells[r][k];
                    for (int c = 0; c < o.columns; c++) product.cells[r][c] += x * o.cells[k][c];
                }
            }
            return product;
        }

        Matrix times(double factor) { return map(x -> x * factor); }

        Matrix map(DoubleUnaryOperator f) {
            Matrix m = new Matrix(rows, columns);
            for (int r = 0; r < rows; r++) for (int c = 0; c < columns; c++) m.cells[r][c] = f.applyAsDouble(cells[r][c]);
            return m;
        }

        Matrix transposed() {
            Matrix t = new Matrix(columns, rows);
            for (int r = 0; r < rows; r++) for (int c = 0; c < columns; c++) t.cells[c][r] = cells[r][c];
            return t;
        }

        Matrix power(int n) {
            Matrix result = identity(rows);
            Matrix base = this;
            for (; n > 0; n /= 2) {
                if (n % 2 == 1) result = result.times(base);
                base = base.times(base);
            }
            return result;
        }

        // Elimination with the largest pivot. The determinant is worked out on the way.
        private double eliminate(double[][] left, double[][] right) {
            double determinant = 1;
            for (int c = 0; c < rows; c++) {
                int pivot = c;
                for (int r = c + 1; r < rows; r++) if (Math.abs(left[r][c]) > Math.abs(left[pivot][c])) pivot = r;
                if (Math.abs(left[pivot][c]) < 1e-12) return 0;
                if (pivot != c) {
                    double[] t = left[c];
                    left[c] = left[pivot];
                    left[pivot] = t;
                    t = right[c];
                    right[c] = right[pivot];
                    right[pivot] = t;
                    determinant = -determinant;
                }
                double p = left[c][c];
                determinant *= p;
                for (int i = 0; i < rows; i++) {
                    left[c][i] /= p;
                    right[c][i] /= p;
                }
                for (int r = 0; r < rows; r++) {
                    if (r == c) continue;
                    double factor = left[r][c];
                    for (int i = 0; i < rows; i++) {
                        left[r][i] -= factor * left[c][i];
                        right[r][i] -= factor * right[c][i];
                    }
                }
            }
            return determinant;
        }

        double determinant() { return eliminate(new Matrix(cells).cells, identity(rows).cells); }

        Matrix inverse() {
            Matrix right = identity(rows);
            if (eliminate(new Matrix(cells).cells, right.cells) == 0) throw new ArithmeticException("the matrix is singular");
            return right;
        }

        private void requireSame(boolean fits, String action, Matrix o) {
            if (!fits) {
                throw new IllegalArgumentException("cannot " + action + " " + rows + "x" + columns + " and " + o.rows + "x"
                    + o.columns);
            }
        }

        void print() {
            for (double[] row : cells) {
                for (double x : row) System.out.printf("%8.3f", x + 0.0);
                System.out.println();
            }
        }

        @Override
        public boolean equals(Object o) { return o instanceof Matrix m && Arrays.deepEquals(cells, m.cells); }

        @Override
        public int hashCode() { return Arrays.deepHashCode(cells); }

        @Override
        public String toString() { return rows + "x" + columns + Arrays.deepToString(cells); }
    }

    static int[] spiral(int[][] m) {
        int[] out = new int[m.length * m[0].length];
        int top = 0, left = 0, bottom = m.length - 1, right = m[0].length - 1, n = 0;
        while (top <= bottom && left <= right) {
            for (int c = left; c <= right; c++) out[n++] = m[top][c];
            top++;
            for (int r = top; r <= bottom; r++) out[n++] = m[r][right];
            right--;
            if (top <= bottom) for (int c = right; c >= left; c--) out[n++] = m[bottom][c];
            bottom--;
            if (left <= right) for (int r = bottom; r >= top; r--) out[n++] = m[r][left];
            left++;
        }
        return out;
    }

    static void rotate(int[][] m) {
        int n = m.length;
        for (int r = 0; r < n / 2; r++) {
            for (int c = r; c < n - 1 - r; c++) {
                int t = m[r][c];
                m[r][c] = m[n - 1 - c][r];
                m[n - 1 - c][r] = m[n - 1 - r][n - 1 - c];
                m[n - 1 - r][n - 1 - c] = m[c][n - 1 - r];
                m[c][n - 1 - r] = t;
            }
        }
    }

    public static void main(String[] args) {
        Matrix a = new Matrix(new double[][] {{1, 2}, {3, 4}});
        Matrix b = new Matrix(new double[][] {{0, 1, 2}, {5, -1, 0.5}});
        System.out.println(a.times(b) + " " + a.plus(a).equals(a.times(2)) + " " + b.transposed());
        System.out.println(a.times(Matrix.identity(2)).equals(a) + " " + a.equals(b) + " " + a.determinant());
        try {
            b.times(a);
        } catch (IllegalArgumentException e) {
            System.out.println(e.getMessage());
        }

        Matrix c = new Matrix(new double[][] {{2, -1, 0}, {-1, 2, -1}, {0, -1, 2}});
        c.inverse().print();
        System.out.printf("%.6f%n", c.determinant());
        c.times(c.inverse()).map(x -> Math.rint(x * 1e9) / 1e9).print();
        try {
            new Matrix(new double[][] {{1, 2}, {2, 4}}).inverse();
        } catch (ArithmeticException e) {
            System.out.println(e.getMessage());
        }

        Matrix fibonacci = new Matrix(new double[][] {{1, 1}, {1, 0}}).power(70);
        System.out.println((long) fibonacci.get(0, 1) + " " + fibonacci.hashCode());
        IntToDoubleFunction power = n -> a.power(n).get(0, 0);
        System.out.println(power.applyAsDouble(0) + " " + power.applyAsDouble(1) + " " + power.applyAsDouble(10));

        int[][] numbers = new int[4][5];
        for (int i = 0; i < 20; i++) numbers[i / 5][i % 5] = i;
        System.out.println(Arrays.toString(spiral(numbers)));
        System.out.println(Arrays.toString(spiral(new int[][] {{1}, {2}, {3}})) + " "
            + Arrays.toString(spiral(new int[][] {{4, 5}})));
        int[][] square = {{1, 2, 3}, {4, 5, 6}, {7, 8, 9}};
        rotate(square);
        System.out.println(Arrays.deepToString(square));
        rotate(square);
        rotate(square);
        rotate(square);
        System.out.println(Arrays.deepToString(square));
    }
}
