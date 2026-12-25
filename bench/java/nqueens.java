// Counts the ways to place n queens on a board: recursion and backtracking with boolean arrays.

class Board {
    private final int size;
    private final boolean[] columns;
    private final boolean[] risingDiagonals;
    private final boolean[] fallingDiagonals;

    Board(int size) {
        this.size = size;
        columns = new boolean[size];
        risingDiagonals = new boolean[2 * size - 1];
        fallingDiagonals = new boolean[2 * size - 1];
    }

    /** Places queens from this row down and returns how many ways work. */
    int countSolutions(int row) {
        if (row == size) {
            return 1;
        }
        int solutions = 0;
        for (int column = 0; column < size; column++) {
            int rising = row + column;
            int falling = row - column + size - 1;
            if (columns[column] || risingDiagonals[rising] || fallingDiagonals[falling]) {
                continue;
            }
            columns[column] = true;
            risingDiagonals[rising] = true;
            fallingDiagonals[falling] = true;
            solutions += countSolutions(row + 1);
            columns[column] = false;
            risingDiagonals[rising] = false;
            fallingDiagonals[falling] = false;
        }
        return solutions;
    }
}

class Main {
    public static void main(String[] args) {
        int n = args.length > 0 ? Integer.parseInt(args[0]) : 14;
        System.out.println(n + " queens: " + new Board(n).countSolutions(0) + " solutions");
    }
}
