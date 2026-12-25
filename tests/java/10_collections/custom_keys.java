// style: top-level
import java.util.*;

// Own classes as keys

record Cell(int row, int column) {
    List<Cell> around() {
        List<Cell> cells = new ArrayList<>();
        for (int r = row - 1; r <= row + 1; r++) {
            for (int c = column - 1; c <= column + 1; c++) if (r != row || c != column) cells.add(new Cell(r, c));
        }
        return cells;
    }
}

class Fraction implements Comparable<Fraction> {
    final int top;
    final int bottom;

    Fraction(int top, int bottom) {
        this.top = top;
        this.bottom = bottom;
    }

    @Override
    public boolean equals(Object o) {
        if (!(o instanceof Fraction)) return false;
        Fraction f = (Fraction) o;
        return top * f.bottom == f.top * bottom;
    }

    // Equal fractions need equal hash codes, so this one is worked out from the value.
    @Override
    public int hashCode() { return Double.hashCode((double) top / bottom); }

    @Override
    public int compareTo(Fraction f) { return Integer.compare(top * f.bottom, f.top * bottom); }

    @Override
    public String toString() { return top + "/" + bottom; }
}

// Every key lands in the same place.
class Clumsy {
    final int id;
    static int comparisons = 0;

    Clumsy(int id) { this.id = id; }

    @Override
    public boolean equals(Object o) {
        comparisons++;
        return o instanceof Clumsy c && c.id == id;
    }

    @Override
    public int hashCode() { return 42; }
}

enum Direction { UP, DOWN }

record Key(String name, Direction direction, List<Integer> numbers) { }

Set<Cell> live(Set<Cell> cells, int generations) {
    for (int g = 0; g < generations; g++) {
        Map<Cell, Integer> neighbours = new HashMap<>();
        for (Cell c : cells) for (Cell n : c.around()) neighbours.merge(n, 1, Integer::sum);
        Set<Cell> next = new HashSet<>();
        for (Map.Entry<Cell, Integer> e : neighbours.entrySet()) {
            if (e.getValue() == 3 || e.getValue() == 2 && cells.contains(e.getKey())) next.add(e.getKey());
        }
        cells = next;
    }
    return cells;
}

String draw(Set<Cell> cells, int size) {
    StringBuilder sb = new StringBuilder();
    for (int r = 0; r < size; r++) {
        for (int c = 0; c < size; c++) sb.append(cells.contains(new Cell(r, c)) ? '#' : '.');
        sb.append(r < size - 1 ? "|" : "");
    }
    return sb.toString();
}

void main() {
    Map<Cell, String> board = new HashMap<>();
    board.put(new Cell(1, 2), "queen");
    board.put(new Cell(1, 2), "king");
    board.put(new Cell(2, 1), "pawn");
    System.out.println(board.get(new Cell(1, 2)) + " " + board.get(new Cell(2, 1)) + " " + board.get(new Cell(0, 0)) + " "
        + board.size());

    Map<Fraction, String> fractions = new HashMap<>();
    fractions.put(new Fraction(1, 2), "half");
    fractions.put(new Fraction(2, 4), "still half");
    fractions.put(new Fraction(3, 4), "three quarters");
    System.out.println(fractions.size() + " " + fractions.get(new Fraction(50, 100)) + " "
        + fractions.containsKey(new Fraction(1, 3)));
    // The first key stays, the value is new.
    TreeMap<Fraction, String> sorted = new TreeMap<>(fractions);
    sorted.put(new Fraction(6, 8), "new value");
    System.out.println(sorted + " " + sorted.floorKey(new Fraction(2, 3)) + " " + sorted.higherKey(new Fraction(2, 3)));

    Map<Clumsy, Integer> clumsy = new HashMap<>();
    for (int i = 0; i < 8; i++) clumsy.put(new Clumsy(i % 5), i);
    System.out.println(clumsy.size() + " " + clumsy.get(new Clumsy(2)) + " " + clumsy.get(new Clumsy(3)) + " "
        + clumsy.get(new Clumsy(9)) + " " + (Clumsy.comparisons > 0));
    clumsy.remove(new Clumsy(0));
    System.out.println(clumsy.containsKey(new Clumsy(0)) + " " + clumsy.containsKey(new Clumsy(4)) + " " + clumsy.size());

    Set<Key> keys = new HashSet<>();
    keys.add(new Key("a", Direction.UP, List.of(1, 2)));
    System.out.println(keys.contains(new Key("a", Direction.UP, new ArrayList<>(List.of(1, 2)))) + " "
        + keys.contains(new Key("a", Direction.DOWN, List.of(1, 2))) + " "
        + keys.contains(new Key("a", Direction.UP, List.of(2, 1))));

    // A glider moves one cell down and one to the right in four generations.
    Set<Cell> glider = new HashSet<>(List.of(new Cell(0, 1), new Cell(1, 2), new Cell(2, 0), new Cell(2, 1), new Cell(2, 2)));
    System.out.println(draw(glider, 5));
    System.out.println(draw(live(glider, 4), 5) + " " + live(glider, 40).size());

    // The shortest way of a knight over an endless board
    Map<Cell, Integer> distance = new HashMap<>();
    Deque<Cell> queue = new ArrayDeque<>();
    Cell start = new Cell(0, 0);
    Cell goal = new Cell(5, 7);
    distance.put(start, 0);
    queue.add(start);
    int[][] jumps = {{1, 2}, {2, 1}, {-1, 2}, {-2, 1}, {1, -2}, {2, -1}, {-1, -2}, {-2, -1}};
    while (!distance.containsKey(goal)) {
        Cell c = queue.poll();
        for (int[] j : jumps) {
            Cell next = new Cell(c.row() + j[0], c.column() + j[1]);
            if (distance.putIfAbsent(next, distance.get(c) + 1) == null) queue.add(next);
        }
    }
    System.out.println("knight " + distance.get(goal));
}
