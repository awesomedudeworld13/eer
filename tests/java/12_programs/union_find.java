// style: class
import java.util.*;

public class UnionFind {
    private final int[] parent;
    private final int[] size;
    private int groups;
    private long steps = 0;

    UnionFind(int n) {
        parent = new int[n];
        size = new int[n];
        groups = n;
        for (int i = 0; i < n; i++) {
            parent[i] = i;
            size[i] = 1;
        }
    }

    int find(int x) {
        while (parent[x] != x) {
            parent[x] = parent[parent[x]];
            x = parent[x];
            steps++;
        }
        return x;
    }

    boolean join(int a, int b) {
        int x = find(a);
        int y = find(b);
        if (x == y) return false;
        if (size[x] < size[y]) {
            int t = x;
            x = y;
            y = t;
        }
        parent[y] = x;
        size[x] += size[y];
        groups--;
        return true;
    }

    boolean together(int a, int b) { return find(a) == find(b); }

    record Cable(int a, int b, int cost) implements Comparable<Cable> {
        public int compareTo(Cable o) { return Integer.compare(cost, o.cost); }
    }

    // The cheapest set of cables that connects everything (Kruskal)
    static List<Cable> cheapest(int n, List<Cable> cables) {
        List<Cable> sorted = new ArrayList<>(cables);
        Collections.sort(sorted);
        UnionFind sets = new UnionFind(n);
        List<Cable> chosen = new ArrayList<>();
        for (Cable c : sorted) if (sets.join(c.a(), c.b())) chosen.add(c);
        return chosen;
    }

    // Opens cells in a fixed mixed order until water runs from top to bottom.
    static int percolate(int n) {
        UnionFind sets = new UnionFind(n * n + 2);
        boolean[] open = new boolean[n * n];
        int top = n * n;
        int bottom = top + 1;
        int opened = 0;
        for (long k = 1; !sets.together(top, bottom); k++) {
            int cell = (int) (k * k * 31 % (n * n));
            if (open[cell]) continue;
            open[cell] = true;
            opened++;
            int r = cell / n;
            int c = cell % n;
            if (r == 0) sets.join(cell, top);
            if (r == n - 1) sets.join(cell, bottom);
            if (r > 0 && open[cell - n]) sets.join(cell, cell - n);
            if (r < n - 1 && open[cell + n]) sets.join(cell, cell + n);
            if (c > 0 && open[cell - 1]) sets.join(cell, cell - 1);
            if (c < n - 1 && open[cell + 1]) sets.join(cell, cell + 1);
        }
        return opened;
    }

    static List<List<String>> mergeAccounts(String[][] accounts) {
        UnionFind sets = new UnionFind(accounts.length);
        Map<String, Integer> owner = new HashMap<>();
        for (int i = 0; i < accounts.length; i++) {
            for (int j = 1; j < accounts[i].length; j++) {
                Integer other = owner.putIfAbsent(accounts[i][j], i);
                if (other != null) sets.join(i, other);
            }
        }
        Map<Integer, TreeSet<String>> mails = new TreeMap<>();
        for (int i = 0; i < accounts.length; i++) {
            TreeSet<String> all = mails.computeIfAbsent(sets.find(i), k -> new TreeSet<>());
            all.addAll(Arrays.asList(accounts[i]).subList(1, accounts[i].length));
        }
        List<List<String>> result = new ArrayList<>();
        for (Map.Entry<Integer, TreeSet<String>> e : mails.entrySet()) {
            List<String> line = new ArrayList<>(List.of(accounts[e.getKey()][0]));
            line.addAll(e.getValue());
            result.add(line);
        }
        return result;
    }

    public static void main(String[] args) {
        UnionFind sets = new UnionFind(10);
        int[][] pairs = {{0, 1}, {2, 3}, {1, 3}, {4, 5}, {0, 2}, {6, 7}, {5, 7}, {9, 9}};
        for (int[] p : pairs) System.out.print(sets.join(p[0], p[1]) + " ");
        System.out.println(sets.groups);
        System.out.println(sets.together(0, 3) + " " + sets.together(3, 4) + " " + sets.together(4, 6) + " " + sets.together(8, 9)
            + " " + sets.size[sets.find(2)]);

        List<Cable> cables = List.of(new Cable(0, 1, 7), new Cable(0, 3, 5), new Cable(1, 2, 8), new Cable(1, 3, 9),
            new Cable(1, 4, 7), new Cable(2, 4, 5), new Cable(3, 4, 15), new Cable(3, 5, 6), new Cable(4, 5, 8),
            new Cable(4, 6, 9), new Cable(5, 6, 11));
        int cost = 0;
        for (Cable c : cheapest(7, cables)) {
            cost += c.cost();
            System.out.print(c.a() + "-" + c.b() + ":" + c.cost() + " ");
        }
        System.out.println("cost " + cost);

        System.out.println("percolation " + percolate(7) + " of 49, " + percolate(23) + " of 529");

        System.out.println(mergeAccounts(new String[][] {{"John", "j1", "j2"}, {"Mary", "m1"}, {"John", "j3"},
            {"John", "j2", "j0"}, {"John", "j3", "j4"}}));

        UnionFind large = new UnionFind(100_000);
        for (int i = 0; i < 100_000; i++) large.join(i, (int) ((long) i * i % 99_991));
        int largest = 0;
        for (int s : large.size) largest = Math.max(largest, s);
        System.out.println(large.groups + " groups, largest " + largest + ", steps " + large.steps);
    }
}
