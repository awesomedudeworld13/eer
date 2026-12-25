// style: class
import java.util.*;

public class TicTacToe {
    enum Mark {
        NONE('.'), X('X'), O('O');

        final char sign;

        Mark(char sign) { this.sign = sign; }

        Mark other() {
            return switch (this) {
                case X -> O;
                case O -> X;
                case NONE -> NONE;
            };
        }
    }

    static final int[][] LINES = {{0, 1, 2}, {3, 4, 5}, {6, 7, 8}, {0, 3, 6}, {1, 4, 7}, {2, 5, 8}, {0, 4, 8}, {2, 4, 6}};

    static class Board {
        private final Mark[] cells = new Mark[9];
        private int filled = 0;

        Board() { Arrays.fill(cells, Mark.NONE); }

        Board(String picture) {
            this();
            for (int i = 0; i < 9; i++) {
                for (Mark m : Mark.values()) if (m != Mark.NONE && picture.charAt(i) == m.sign) play(i, m);
            }
        }

        void play(int cell, Mark m) {
            if (cells[cell] != Mark.NONE) throw new IllegalStateException("cell " + cell + " is taken by " + cells[cell]);
            cells[cell] = m;
            filled++;
        }

        void undo(int cell) {
            cells[cell] = Mark.NONE;
            filled--;
        }

        Mark winner() {
            for (int[] line : LINES) {
                Mark m = cells[line[0]];
                if (m != Mark.NONE && m == cells[line[1]] && m == cells[line[2]]) return m;
            }
            return Mark.NONE;
        }

        boolean isOver() { return filled == 9 || winner() != Mark.NONE; }

        @Override
        public String toString() {
            StringBuilder sb = new StringBuilder();
            for (int i = 0; i < 9; i++) {
                sb.append(cells[i].sign);
                if (i % 3 == 2 && i < 8) sb.append('/');
            }
            return sb.toString();
        }
    }

    interface Player {
        int choose(Board board, Mark mine);
    }

    static class Perfect implements Player {
        long visited = 0;
        private final boolean prune;

        Perfect(boolean prune) { this.prune = prune; }

        @Override
        public int choose(Board board, Mark mine) {
            int best = -1;
            int bestScore = Integer.MIN_VALUE;
            for (int cell = 0; cell < 9; cell++) {
                if (board.cells[cell] != Mark.NONE) continue;
                board.play(cell, mine);
                int score = -search(board, mine.other(), -100, prune ? -bestScore : 100);
                board.undo(cell);
                if (score > bestScore) {
                    bestScore = score;
                    best = cell;
                }
            }
            return best;
        }

        // The value of the position for the player whose turn it is; early wins count more.
        int search(Board board, Mark turn, int low, int high) {
            visited++;
            Mark winner = board.winner();
            if (winner != Mark.NONE) return winner == turn ? 10 - board.filled : board.filled - 10;
            if (board.filled == 9) return 0;
            int best = -100;
            for (int cell = 0; cell < 9; cell++) {
                if (board.cells[cell] != Mark.NONE) continue;
                board.play(cell, turn);
                int score = -search(board, turn.other(), -high, -Math.max(low, best));
                board.undo(cell);
                best = Math.max(best, score);
                if (prune && best >= high) break;
            }
            return best;
        }
    }

    static String play(Player first, Player second, boolean show) {
        Board board = new Board();
        Mark turn = Mark.X;
        StringBuilder moves = new StringBuilder();
        while (!board.isOver()) {
            int cell = (turn == Mark.X ? first : second).choose(board, turn);
            board.play(cell, turn);
            moves.append(cell);
            turn = turn.other();
        }
        Mark winner = board.winner();
        return (winner == Mark.NONE ? "draw" : winner + " wins") + (show ? " " + board + " by " + moves : "");
    }

    // Counts all games that can be played.
    static void count(Board board, Mark turn, Map<Mark, Integer> results, Set<String> positions) {
        positions.add(board.toString());
        if (board.isOver()) {
            results.merge(board.winner(), 1, Integer::sum);
            return;
        }
        for (int cell = 0; cell < 9; cell++) {
            if (board.cells[cell] != Mark.NONE) continue;
            board.play(cell, turn);
            count(board, turn.other(), results, positions);
            board.undo(cell);
        }
    }

    public static void main(String[] args) {
        Player firstFree = (board, mine) -> {
            int cell = 0;
            while (board.cells[cell] != Mark.NONE) cell++;
            return cell;
        };
        Player lastFree = (board, mine) -> {
            int cell = 8;
            while (board.cells[cell] != Mark.NONE) cell--;
            return cell;
        };
        Perfect full = new Perfect(false);
        Perfect quick = new Perfect(true);
        System.out.println(play(firstFree, lastFree, true));
        System.out.println(play(full, full, true) + ", visited " + full.visited);
        System.out.println(play(quick, quick, true) + ", visited " + quick.visited);
        System.out.println(play(firstFree, quick, true));
        System.out.println(play(quick, lastFree, true));

        for (String picture : new String[] {"XX..O.O..", "O.X.X....", "XOXOXOO..", "X...O...X"}) {
            Board board = new Board(picture);
            Mark turn = board.filled % 2 == 0 ? Mark.X : Mark.O;
            int cell = quick.choose(board, turn);
            System.out.println(board + " " + turn + " plays " + cell + ", worth " + full.search(board, turn, -100, 100));
        }
        Map<Mark, Integer> results = new EnumMap<>(Mark.class);
        Set<String> positions = new HashSet<>();
        count(new Board(), Mark.X, results, positions);
        System.out.println(results + " " + positions.size() + " positions");
        try {
            new Board("XO.......").play(1, Mark.X);
        } catch (IllegalStateException e) {
            System.out.println(e.getMessage());
        }
    }
}
