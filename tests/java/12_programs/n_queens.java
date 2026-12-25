// style: top-level
import java.util.*;

class Queens {
    private final int size;
    private final int[] columns;
    private final boolean[] usedColumn;
    private final boolean[] usedUp;
    private final boolean[] usedDown;
    private final List<int[]> solutions = new ArrayList<>();
    private long tried = 0;

    Queens(int size) {
        this.size = size;
        columns = new int[size];
        usedColumn = new boolean[size];
        usedUp = new boolean[2 * size];
        usedDown = new boolean[2 * size];
    }

    List<int[]> solve() {
        place(0);
        return solutions;
    }

    long tried() { return tried; }

    private void place(int row) {
        if (row == size) {
            solutions.add(columns.clone());
            return;
        }
        for (int c = 0; c < size; c++) {
            tried++;
            if (usedColumn[c] || usedUp[row + c] || usedDown[row - c + size]) continue;
            usedColumn[c] = usedUp[row + c] = usedDown[row - c + size] = true;
            columns[row] = c;
            place(row + 1);
            usedColumn[c] = usedUp[row + c] = usedDown[row - c + size] = false;
        }
    }
}

// The same count with bits instead of arrays
int count(int size, int columns, int left, int right) {
    int all = (1 << size) - 1;
    if (columns == all) return 1;
    int total = 0;
    for (int free = all & ~(columns | left | right); free != 0; free &= free - 1) {
        int bit = free & -free;
        total += count(size, columns | bit, (left | bit) << 1, (right | bit) >> 1);
    }
    return total;
}

int[] turned(int[] board) {
    int[] result = new int[board.length];
    for (int r = 0; r < board.length; r++) result[board[r]] = board.length - 1 - r;
    return result;
}

int[] mirrored(int[] board) {
    int[] result = new int[board.length];
    for (int r = 0; r < board.length; r++) result[r] = board.length - 1 - board[r];
    return result;
}

int different(List<int[]> solutions) {
    Set<String> seen = new HashSet<>();
    int count = 0;
    for (int[] s : solutions) {
        if (seen.contains(Arrays.toString(s))) continue;
        count++;
        int[] board = s;
        for (int i = 0; i < 4; i++) {
            seen.add(Arrays.toString(board));
            seen.add(Arrays.toString(mirrored(board)));
            board = turned(board);
        }
    }
    return count;
}

// The sudoku solver looks for the empty cell with the fewest possibilities.
boolean solveSudoku(int[][] grid) {
    int bestRow = -1;
    int bestColumn = -1;
    int bestMask = 0;
    int fewest = 10;
    for (int r = 0; r < 9; r++) {
        for (int c = 0; c < 9; c++) {
            if (grid[r][c] != 0) continue;
            int used = 0;
            for (int i = 0; i < 9; i++) {
                used |= 1 << grid[r][i] | 1 << grid[i][c] | 1 << grid[r / 3 * 3 + i / 3][c / 3 * 3 + i % 3];
            }
            int free = ~used & 0b1111111110;
            if (Integer.bitCount(free) < fewest) {
                fewest = Integer.bitCount(free);
                bestRow = r;
                bestColumn = c;
                bestMask = free;
            }
        }
    }
    if (bestRow < 0) return true;
    for (int digit = 1; digit <= 9; digit++) {
        if ((bestMask >> digit & 1) == 0) continue;
        grid[bestRow][bestColumn] = digit;
        if (solveSudoku(grid)) return true;
    }
    grid[bestRow][bestColumn] = 0;
    return false;
}

void main() {
    for (int size = 1; size <= 8; size++) {
        Queens q = new Queens(size);
        List<int[]> solutions = q.solve();
        System.out.println(size + ": " + solutions.size() + " solutions, " + different(solutions) + " different, tried "
            + q.tried() + ", by bits " + count(size, 0, 0, 0));
    }
    System.out.println("10: " + count(10, 0, 0, 0));

    int[] first = new Queens(8).solve().get(0);
    for (int column : first) System.out.println(". ".repeat(column) + "Q " + ". ".repeat(7 - column));

    String puzzle = "53..7....6..195....98....6.8...6...34..8.3..17...2...6.6....28....419..5....8..79";
    int[][] grid = new int[9][9];
    for (int i = 0; i < 81; i++) if (puzzle.charAt(i) != '.') grid[i / 9][i % 9] = puzzle.charAt(i) - '0';
    System.out.println("sudoku " + solveSudoku(grid));
    for (int[] row : grid) {
        StringBuilder sb = new StringBuilder();
        for (int c = 0; c < 9; c++) sb.append(c > 0 && c % 3 == 0 ? "|" : "").append(row[c]);
        System.out.println(sb);
    }
    int[][] impossible = new int[9][9];
    for (int i = 0; i < 8; i++) impossible[0][i] = i + 1;
    impossible[5][8] = 9;
    System.out.println("impossible " + solveSudoku(impossible) + " " + Arrays.toString(impossible[0]));
}
