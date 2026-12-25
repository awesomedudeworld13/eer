// Sorts an ArrayList of objects with comparators, then scans it.

import java.util.ArrayList;
import java.util.List;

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

class Player {
    final int id;
    final int team;
    final int score;

    Player(int id, int team, int score) {
        this.id = id;
        this.team = team;
        this.score = score;
    }
}

class Main {
    /** A number that depends on the order of the list. */
    static long checksum(List<Player> players) {
        long checksum = 0;
        for (Player player : players) {
            checksum = (checksum * 31 + player.id) % 1_000_000_007;
        }
        return checksum;
    }

    public static void main(String[] args) {
        int n = args.length > 0 ? Integer.parseInt(args[0]) : 1_000_000;
        Lcg random = new Lcg(1);
        List<Player> players = new ArrayList<>();
        for (int i = 0; i < n; i++) {
            players.add(new Player(i, random.next(1000), random.next(100_000)));
        }

        // Best score first. Players with the same score are ordered by id.
        players.sort((a, b) -> a.score != b.score
            ? Integer.compare(b.score, a.score)
            : Integer.compare(a.id, b.id));
        System.out.println("by score: " + checksum(players));

        // The sort is stable, so each team stays ordered by score.
        players.sort((a, b) -> Integer.compare(a.team, b.team));
        System.out.println("by team: " + checksum(players));

        long best = 0;
        int team = -1;
        for (Player player : players) {
            if (player.team != team) {
                team = player.team;
                best += player.score;
            }
        }
        System.out.println("sum of the best scores: " + best);
    }
}
