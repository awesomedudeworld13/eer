// style: top-level
// Tables: arrays of arrays with rows of equal length.

void show(int[][] m) {
    for (int[] row : m) {
        for (int x : row) System.out.printf("%4d", x);
        System.out.println();
    }
}

int[][] multiply(int[][] a, int[][] b) {
    int[][] c = new int[a.length][b[0].length];
    for (int i = 0; i < a.length; i++)
        for (int j = 0; j < b[0].length; j++)
            for (int k = 0; k < b.length; k++)
                c[i][j] += a[i][k] * b[k][j];
    return c;
}

int[][] transposed(int[][] m) {
    int[][] t = new int[m[0].length][m.length];
    for (int r = 0; r < m.length; r++)
        for (int c = 0; c < m[r].length; c++) t[c][r] = m[r][c];
    return t;
}

int[][] spiral(int rows, int columns) {
    int[][] m = new int[rows][columns];
    int top = 0;
    int left = 0;
    int bottom = rows - 1;
    int right = columns - 1;
    int next = 1;
    while (top <= bottom && left <= right) {
        for (int c = left; c <= right; c++) m[top][c] = next++;
        top++;
        for (int r = top; r <= bottom; r++) m[r][right] = next++;
        right--;
        if (top <= bottom) for (int c = right; c >= left; c--) m[bottom][c] = next++;
        bottom--;
        if (left <= right) for (int r = bottom; r >= top; r--) m[r][left] = next++;
        left++;
    }
    return m;
}

void rotate(int[][] m) {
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

boolean isMagic(int[][] m) {
    int n = m.length;
    int target = 0;
    for (int x : m[0]) target += x;
    int diagonal = 0;
    int other = 0;
    for (int i = 0; i < n; i++) {
        int row = 0;
        int column = 0;
        for (int j = 0; j < n; j++) {
            row += m[i][j];
            column += m[j][i];
        }
        if (row != target || column != target) return false;
        diagonal += m[i][i];
        other += m[i][n - 1 - i];
    }
    return diagonal == target && other == target;
}

void main() {
    int[][] a = {{1, 2, 3}, {4, 5, 6}};
    int[][] b = new int[3][2];
    int next = 1;
    for (int r = 0; r < b.length; r++) for (int c = 0; c < b[r].length; c++) b[r][c] = next++;
    show(a);
    show(b);
    System.out.println("a * b");
    show(multiply(a, b));
    System.out.println("b * a");
    show(multiply(b, a));
    System.out.println("transposed");
    show(transposed(a));
    System.out.println("spiral");
    show(spiral(4, 5));
    show(spiral(3, 1));

    int[][] square = {{1, 2, 3, 4}, {5, 6, 7, 8}, {9, 10, 11, 12}, {13, 14, 15, 16}};
    rotate(square);
    System.out.println("rotated");
    show(square);
    int trace = 0;
    for (int i = 0; i < 4; i++) trace += square[i][i];
    System.out.println("trace " + trace);

    // A row is an array of its own and can be exchanged.
    int[] first = square[0];
    square[0] = square[3];
    square[3] = first;
    first[0] = 99;
    System.out.println(square[3][0] + " " + square[0][0] + " " + (square[3] == first));
    square[1] = square[2];
    square[1][1] = -1;
    System.out.println("shared row " + square[2][1]);

    System.out.println("magic " + isMagic(new int[][] {{2, 7, 6}, {9, 5, 1}, {4, 3, 8}}) + " "
        + isMagic(new int[][] {{1, 2}, {3, 4}}));
    int[][] table = new int[3][4];
    table[1][2] = 5;
    table[1][2] += 2;
    table[1][2]++;
    table[2][3] = table[1][2]-- * 2;
    System.out.println(table[1][2] + " " + table[2][3] + " " + table[0][0] + " " + table.length + "x" + table[0].length);

    String[][] names = {{"Mr. ", "Mrs. "}, {"Smith", "Jones"}};
    System.out.println(names[0][0] + names[1][0] + " " + names[0][1] + names[1][1]);
    boolean[][] board = new boolean[8][8];
    for (int r = 0; r < 8; r++) for (int c = 0; c < 8; c++) board[r][c] = (r + c) % 2 == 0;
    int white = 0;
    for (boolean[] row : board) for (boolean cell : row) if (cell) white++;
    System.out.println("white fields " + white);
    char[][] picture = new char[3][7];
    for (char[] row : picture) for (int c = 0; c < row.length; c++) row[c] = '.';
    for (int c = 0; c < 7; c++) picture[Math.abs(c % 4 - 2)][c] = '*';
    for (char[] row : picture) System.out.println(row);

    int[][] prices = {{3, 1, 4}, {1, 5, 9}, {2, 6, 5}};
    int[] rowSums = new int[3];
    int[] columnSums = new int[3];
    int largest = Integer.MIN_VALUE;
    String where = "";
    for (int r = 0; r < 3; r++) {
        for (int c = 0; c < 3; c++) {
            rowSums[r] += prices[r][c];
            columnSums[c] += prices[r][c];
            if (prices[r][c] > largest) {
                largest = prices[r][c];
                where = r + "," + c;
            }
        }
    }
    System.out.println("rows " + rowSums[0] + " " + rowSums[1] + " " + rowSums[2] + ", columns " + columnSums[0] + " "
        + columnSums[1] + " " + columnSums[2] + ", largest " + largest + " at " + where);
}
