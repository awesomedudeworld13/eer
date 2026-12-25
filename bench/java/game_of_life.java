// Conway's Game of Life: counting neighbours on a 2-D int grid.

/** Random numbers that are the same in every language. */
class Lcg {
    private long state;

    Lcg(long seed) {
        state = seed;
    }

    /** A number from 0 to bound - 1. */
    int next(int bound) {
        state = state * 6364136223846793005L + 1442695040888963407L;
        return (int) (state >>> 33) % bound;
    }
}

class Main {
    /** How many of the eight cells around this one are alive. */
    static int countNeighbours(int[][] grid, int row, int column) {
        int count = -grid[row][column];
        for (int r = Math.max(row - 1, 0); r <= Math.min(row + 1, grid.length - 1); r++) {
            for (int c = Math.max(column - 1, 0); c <= Math.min(column + 1, grid[r].length - 1); c++) {
                count += grid[r][c];
            }
        }
        return count;
    }

    static int[][] nextGeneration(int[][] grid) {
        int[][] next = new int[grid.length][grid[0].length];
        for (int row = 0; row < grid.length; row++) {
            for (int column = 0; column < grid[row].length; column++) {
                int neighbours = countNeighbours(grid, row, column);
                if (neighbours == 3 || (neighbours == 2 && grid[row][column] == 1)) {
                    next[row][column] = 1;
                }
            }
        }
        return next;
    }

    public static void main(String[] args) {
        int generations = args.length > 0 ? Integer.parseInt(args[0]) : 200;
        Lcg random = new Lcg(1);
        int[][] grid = new int[500][500];
        for (int[] row : grid) {
            for (int column = 0; column < row.length; column++) {
                row[column] = random.next(4) == 0 ? 1 : 0;
            }
        }

        for (int i = 0; i < generations; i++) {
            grid = nextGeneration(grid);
        }

        int alive = 0;
        long checksum = 0;
        for (int[] row : grid) {
            for (int cell : row) {
                alive += cell;
                checksum = (checksum * 2 + cell) % 1_000_000_007;
            }
        }
        System.out.println("alive: " + alive);
        System.out.println("checksum: " + checksum);
    }
}
