// Builds a long text with StringBuilder, then finds fields in it, cuts them out and hashes them.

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

/** Totals over all lines of some logs. */
class Report {
    long length;
    int searches;
    long time;
    int hash;

    void read(String log) {
        length += log.length();
        int start = 0;
        while (start < log.length()) {
            int user = log.indexOf("user=", start) + 5;
            int action = log.indexOf("action=", user) + 7;
            int end = log.indexOf('\n', action);
            if (log.startsWith("search", action)) {
                searches++;
            }
            time += Integer.parseInt(log.substring(log.indexOf('=', action) + 1, end));
            hash = hash * 31 + log.substring(user, user + 4).hashCode();
            start = end + 1;
        }
    }
}

class Main {
    static final String[] ACTIONS = {"login", "logout", "search", "checkout", "view"};

    /** A log with lines such as "id=17 user=kqzd action=search time=731". */
    static String buildLog(Lcg random, int lines) {
        StringBuilder log = new StringBuilder();
        for (int i = 0; i < lines; i++) {
            log.append("id=").append(i).append(" user=");
            for (int j = 0; j < 4; j++) {
                log.append((char) ('a' + random.next(26)));
            }
            log.append(" action=").append(ACTIONS[random.next(ACTIONS.length)]);
            log.append(" time=").append(random.next(1000)).append('\n');
        }
        return log.toString();
    }

    public static void main(String[] args) {
        int rounds = args.length > 0 ? Integer.parseInt(args[0]) : 6000;
        Lcg random = new Lcg(1);
        Report report = new Report();
        for (int round = 0; round < rounds; round++) {
            report.read(buildLog(random, 1000));
        }
        System.out.println("length: " + report.length);
        System.out.println("searches: " + report.searches + ", time: " + report.time);
        System.out.println("hash: " + report.hash);
    }
}
