// style: top-level
import java.util.*;

class Life {
    private boolean[][] cells;
    private int generation = 0;

    Life(int rows, int columns) { cells = new boolean[rows][columns]; }

    Life(String... picture) {
        this(picture.length, picture[0].length());
        for (int r = 0; r < picture.length; r++) {
            for (int c = 0; c < picture[r].length(); c++) cells[r][c] = picture[r].charAt(c) == '#';
        }
    }

    Life place(int row, int column, String... pattern) {
        for (int r = 0; r < pattern.length; r++) {
            for (int c = 0; c < pattern[r].length(); c++) {
                cells[(row + r) % cells.length][(column + c) % cells[0].length] = pattern[r].charAt(c) == '#';
            }
        }
        return this;
    }

    // The world is a ring in both directions.
    private int neighbours(int r, int c) {
        int count = 0;
        int rows = cells.length;
        int columns = cells[0].length;
        for (int dr = -1; dr <= 1; dr++) {
            for (int dc = -1; dc <= 1; dc++) {
                if ((dr != 0 || dc != 0) && cells[Math.floorMod(r + dr, rows)][Math.floorMod(c + dc, columns)]) count++;
            }
        }
        return count;
    }

    void step() {
        boolean[][] next = new boolean[cells.length][cells[0].length];
        for (int r = 0; r < cells.length; r++) {
            for (int c = 0; c < cells[r].length; c++) {
                int n = neighbours(r, c);
                next[r][c] = n == 3 || cells[r][c] && n == 2;
            }
        }
        cells = next;
        generation++;
    }

    int alive() {
        int n = 0;
        for (boolean[] row : cells) for (boolean cell : row) if (cell) n++;
        return n;
    }

    int generation() { return generation; }

    @Override
    public String toString() {
        StringBuilder sb = new StringBuilder();
        for (boolean[] row : cells) {
            for (boolean cell : row) sb.append(cell ? '#' : '.');
            sb.append('\n');
        }
        return sb.toString();
    }
}

void print(Life life) {
    System.out.println("generation " + life.generation() + ", alive " + life.alive());
    System.out.print(life);
}

// The step at which a picture comes back, and how long the circle is
String cycle(Life life, int limit) {
    Map<String, Integer> seen = new HashMap<>();
    while (life.generation() <= limit) {
        Integer before = seen.put(life.toString(), life.generation());
        if (before != null) return "repeats " + before + " after " + (life.generation() - before) + ", alive " + life.alive();
        life.step();
    }
    return "still new after " + limit;
}

void main() {
    Life blinker = new Life(".....", "..#..", "..#..", "..#..", ".....");
    print(blinker);
    blinker.step();
    print(blinker);
    System.out.println("blinker " + cycle(blinker, 10));

    String[] glider = {".#.", "..#", "###"};
    Life sky = new Life(8, 8).place(5, 5, glider);
    for (int i = 0; i < 12; i++) sky.step();
    print(sky);
    System.out.println("glider " + cycle(new Life(8, 8).place(0, 0, glider), 100));

    Life block = new Life("....", ".##.", ".##.", "....");
    System.out.println("block " + cycle(block, 5));
    System.out.println("alone " + cycle(new Life("...", ".#.", "..."), 5));

    Life pentomino = new Life(20, 30).place(8, 12, ".##", "##.", ".#.");
    StringBuilder history = new StringBuilder();
    for (int i = 0; i <= 200; i++) {
        if (i % 20 == 0) history.append(pentomino.alive()).append(' ');
        pentomino.step();
    }
    System.out.println("pentomino " + history.toString().trim());
    System.out.println("pentomino " + cycle(pentomino, 3000));
    Life pulsar = new Life(17, 17);
    String wide = "..###...###..";
    String tall = "#....#.#....#";
    String none = ".............";
    pulsar.place(2, 2, wide, none, tall, tall, tall, wide, none, wide, tall, tall, tall, none, wide);
    System.out.println("pulsar " + cycle(pulsar, 10));
    print(pulsar);
}
