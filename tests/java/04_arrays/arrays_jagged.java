// style: class
// Rows of different lengths, missing rows and more than two dimensions.
public class ArraysJagged {
    static int total(int[][] rows) {
        int total = 0;
        for (int[] row : rows) {
            if (row == null) continue;
            for (int x : row) total += x;
        }
        return total;
    }

    static String shape(int[][] rows) {
        StringBuilder sb = new StringBuilder();
        for (int[] row : rows) sb.append(row == null ? "-" : "" + row.length).append(' ');
        return sb.toString().trim();
    }

    public static void main(String[] args) {
        int[][] rows = {{1}, {2, 3}, {}, {4, 5, 6}};
        System.out.println(shape(rows) + ", total " + total(rows));
        int[][] later = new int[4][];
        System.out.println(shape(later) + ", first is null: " + (later[0] == null));
        later[1] = new int[3];
        later[3] = new int[] {7, 8};
        later[1][2] = 5;
        System.out.println(shape(later) + ", total " + total(later));

        int[][] pascal = new int[8][];
        for (int n = 0; n < pascal.length; n++) {
            pascal[n] = new int[n + 1];
            pascal[n][0] = pascal[n][n] = 1;
            for (int k = 1; k < n; k++) pascal[n][k] = pascal[n - 1][k - 1] + pascal[n - 1][k];
        }
        for (int[] row : pascal) {
            for (int x : row) System.out.print(x + " ");
            System.out.println();
        }

        int[][][] cube = new int[2][3][4];
        int next = 0;
        for (int i = 0; i < 2; i++) for (int j = 0; j < 3; j++) for (int k = 0; k < 4; k++) cube[i][j][k] = next++;
        System.out.println(cube[1][2][3] + " " + cube[0][1][2] + " " + cube.length + cube[0].length + cube[0][0].length);
        int[][] layer = cube[1];
        layer[0][0] = -1;
        int[] line = cube[1][0];
        System.out.println(line[0] + " " + cube[1][0][0] + " " + total(layer) + " " + total(cube[0]));

        int[][][] open = new int[2][2][];
        open[1][0] = new int[] {1, 2, 3};
        System.out.println((open[0][0] == null) + " " + open[1][0].length + " " + shape(open[1]));
        int[][][][] four = new int[2][1][2][2];
        four[1][0][1][1] = 42;
        System.out.println(four[1][0][1][1] + four[0][0][0][0]);

        String[][] words = {{"a"}, null, {"b", null, "c"}};
        int letters = 0;
        for (String[] row : words) {
            if (row == null) {
                System.out.print("(none) ");
                continue;
            }
            for (String w : row) if (w != null) letters += w.length();
            System.out.print(row.length + " ");
        }
        System.out.println("letters " + letters);

        char[][] text = {"one".toCharArray(), "three".toCharArray(), "".toCharArray(), "to".toCharArray()};
        int longest = 0;
        for (char[] t : text) if (t.length > longest) longest = t.length;
        for (int c = 0; c < longest; c++) {
            StringBuilder column = new StringBuilder();
            for (char[] t : text) column.append(c < t.length ? t[c] : '.');
            System.out.print(column + " ");
        }
        System.out.println();

        // The groups of numbers with the same remainder.
        int[] sizes = new int[3];
        for (int i = 0; i < 10; i++) sizes[i * i % 3]++;
        int[][] groups = new int[3][];
        for (int g = 0; g < 3; g++) groups[g] = new int[sizes[g]];
        int[] used = new int[3];
        for (int i = 0; i < 10; i++) {
            int g = i * i % 3;
            groups[g][used[g]++] = i;
        }
        for (int g = 0; g < 3; g++) {
            System.out.print(g + ":");
            for (int x : groups[g]) System.out.print(" " + x);
            System.out.println();
        }

        int[][] shared = new int[3][];
        int[] one = {0, 0};
        for (int i = 0; i < 3; i++) shared[i] = one;
        shared[0][0] = 1;
        shared[2][1] = 2;
        System.out.println("every row is the same: " + shared[1][0] + shared[1][1] + " " + total(shared));

        long[][] triangle = new long[5][];
        for (int i = 0; i < 5; i++) triangle[i] = new long[5 - i];
        for (int i = 0; i < 5; i++) triangle[0][i] = i * i * i;
        for (int i = 1; i < 5; i++)
            for (int j = 0; j < triangle[i].length; j++) triangle[i][j] = triangle[i - 1][j + 1] - triangle[i - 1][j];
        for (long[] t : triangle) {
            for (long x : t) System.out.print(x + " ");
            System.out.print("/ ");
        }
        System.out.println();
    }
}
