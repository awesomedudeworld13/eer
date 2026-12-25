// style: top-level
import java.util.*;

record Cell(int row, int column) { }

final int[] rowSteps = {-1, 0, 1, 0};
final int[] columnSteps = {0, 1, 0, -1};
final String letters = "URDL";

Cell find(char[][] grid, char wanted) {
    for (int r = 0; r < grid.length; r++) {
        for (int c = 0; c < grid[r].length; c++) if (grid[r][c] == wanted) return new Cell(r, c);
    }
    throw new IllegalArgumentException("no " + wanted);
}

boolean open(char[][] grid, int r, int c) {
    return r >= 0 && r < grid.length && c >= 0 && c < grid[r].length && grid[r][c] != '#';
}

// The shortest way as a text of moves, or null
String shortest(char[][] grid) {
    Cell start = find(grid, 'S');
    Cell goal = find(grid, 'G');
    int[][] from = new int[grid.length][grid[0].length];
    for (int[] row : from) Arrays.fill(row, -1);
    Queue<Cell> queue = new LinkedList<>();
    queue.add(start);
    from[start.row()][start.column()] = 9;
    while (!queue.isEmpty()) {
        Cell cell = queue.remove();
        if (cell.equals(goal)) break;
        for (int d = 0; d < 4; d++) {
            int r = cell.row() + rowSteps[d];
            int c = cell.column() + columnSteps[d];
            if (!open(grid, r, c) || from[r][c] >= 0) continue;
            from[r][c] = d;
            queue.add(new Cell(r, c));
        }
    }
    if (from[goal.row()][goal.column()] < 0) return null;
    StringBuilder path = new StringBuilder();
    int r = goal.row();
    int c = goal.column();
    while (from[r][c] != 9) {
        int d = from[r][c];
        path.append(letters.charAt(d));
        r -= rowSteps[d];
        c -= columnSteps[d];
    }
    return path.reverse().toString();
}

void draw(char[][] grid, String path) {
    char[][] copy = new char[grid.length][];
    for (int i = 0; i < grid.length; i++) copy[i] = grid[i].clone();
    Cell at = find(grid, 'S');
    for (char move : path.toCharArray()) {
        int d = letters.indexOf(move);
        at = new Cell(at.row() + rowSteps[d], at.column() + columnSteps[d]);
        if (copy[at.row()][at.column()] == '.') copy[at.row()][at.column()] = 'o';
    }
    for (char[] row : copy) System.out.println(new String(row));
}

// Walks through all open cells and returns the longest distance from the start without a queue.
int depthFirst(char[][] grid, int r, int c, boolean[][] seen, int depth) {
    if (!open(grid, r, c) || seen[r][c]) return depth - 1;
    seen[r][c] = true;
    int deepest = depth;
    for (int d = 0; d < 4; d++) {
        deepest = Math.max(deepest, depthFirst(grid, r + rowSteps[d], c + columnSteps[d], seen, depth + 1));
    }
    return deepest;
}

int fill(int[][] map, int r, int c, int color) {
    if (r < 0 || r >= map.length || c < 0 || c >= map[r].length || map[r][c] != 1) return 0;
    map[r][c] = color;
    int size = 1;
    for (int dr = -1; dr <= 1; dr++) for (int dc = -1; dc <= 1; dc++) size += fill(map, r + dr, c + dc, color);
    return size;
}

char[][] read(String text) {
    String[] lines = text.strip().split("\n");
    char[][] grid = new char[lines.length][];
    for (int i = 0; i < lines.length; i++) grid[i] = lines[i].toCharArray();
    return grid;
}

void main() {
    char[][] maze = read("""
        ###############
        #S..#.....#...#
        ###.#.###.#.#.#
        #...#.#.#...#.#
        #.###.#.#####.#
        #.....#.....#.#
        #####.###.#.#.#
        #.........#..G#
        ###############
        """);
    String path = shortest(maze);
    System.out.println(path + " " + path.length());
    draw(maze, path);
    System.out.println("deepest " + depthFirst(maze, 1, 1, new boolean[maze.length][maze[0].length], 0));
    maze[7][9] = '#';
    maze[5][9] = '#';
    System.out.println("closed: " + shortest(maze));
    maze[2][10] = '.';
    System.out.println("opened: " + shortest(maze).length());

    int[][] sea = new int[10][16];
    int x = 5;
    for (int[] row : sea) {
        for (int c = 0; c < row.length; c++) {
            x = (x * 77 + 31) % 1009;
            row[c] = x % 10 < 3 ? 1 : 0;
        }
    }
    List<Integer> sizes = new ArrayList<>();
    for (int r = 0; r < sea.length; r++) {
        for (int c = 0; c < sea[r].length; c++) {
            if (sea[r][c] == 1) sizes.add(fill(sea, r, c, sizes.size() + 2));
        }
    }
    for (int[] row : sea) {
        StringBuilder sb = new StringBuilder();
        for (int v : row) sb.append(v == 0 ? '.' : (char) ('A' + v - 2));
        System.out.println(sb);
    }
    System.out.println(sizes.size() + " islands " + sizes + " largest " + Collections.max(sizes));

    // Rotting oranges: all at once spread one step per minute.
    char[][] box = read("@OO\nOO.\n.OO\n");
    int minutes = 0;
    while (true) {
        List<Cell> next = new ArrayList<>();
        for (int r = 0; r < 3; r++) {
            for (int c = 0; c < 3; c++) {
                if (box[r][c] != '@') continue;
                for (int d = 0; d < 4; d++) {
                    int nr = r + rowSteps[d];
                    int nc = c + columnSteps[d];
                    if (nr >= 0 && nr < 3 && nc >= 0 && nc < 3 && box[nr][nc] == 'O') next.add(new Cell(nr, nc));
                }
            }
        }
        if (next.isEmpty()) break;
        for (Cell cell : next) box[cell.row()][cell.column()] = '@';
        minutes++;
        System.out.print(new String(box[0]) + "/" + new String(box[1]) + "/" + new String(box[2]) + " ");
    }
    System.out.println(minutes);
}
