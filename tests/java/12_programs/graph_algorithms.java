// style: class
import java.util.*;

public class GraphAlgorithms {
    static class CycleException extends Exception {
        CycleException(Collection<String> left) { super("cycle among " + left); }
    }

    // The order in which things can be done; among several possible ones the first in the alphabet
    static List<String> order(Map<String, List<String>> needs) throws CycleException {
        Map<String, Integer> open = new TreeMap<>();
        Map<String, List<String>> neededBy = new HashMap<>();
        for (Map.Entry<String, List<String>> e : needs.entrySet()) {
            open.merge(e.getKey(), e.getValue().size(), Integer::sum);
            for (String need : e.getValue()) {
                open.putIfAbsent(need, 0);
                neededBy.computeIfAbsent(need, k -> new ArrayList<>()).add(e.getKey());
            }
        }
        PriorityQueue<String> ready = new PriorityQueue<>();
        open.forEach((name, count) -> {
            if (count == 0) ready.add(name);
        });
        List<String> done = new ArrayList<>();
        while (!ready.isEmpty()) {
            String next = ready.poll();
            open.remove(next);
            done.add(next);
            for (String other : neededBy.getOrDefault(next, List.of())) {
                if (open.merge(other, -1, Integer::sum) == 0) ready.add(other);
            }
        }
        if (!open.isEmpty()) throw new CycleException(open.keySet());
        return done;
    }

    static class Directed {
        final int size;
        final List<List<Integer>> next = new ArrayList<>();
        private int counter;
        private int[] index;
        private int[] low;
        private boolean[] onStack;
        private Deque<Integer> stack;
        private List<List<Integer>> components;

        Directed(int size, int[]... edges) {
            this.size = size;
            for (int i = 0; i < size; i++) next.add(new ArrayList<>());
            for (int[] e : edges) next.get(e[0]).add(e[1]);
        }

        // Tarjan: groups in which every node can reach every other one
        List<List<Integer>> components() {
            counter = 0;
            index = new int[size];
            low = new int[size];
            onStack = new boolean[size];
            stack = new ArrayDeque<>();
            components = new ArrayList<>();
            for (int i = 0; i < size; i++) if (index[i] == 0) visit(i);
            components.sort(Comparator.comparing((List<Integer> c) -> c.get(0)));
            return components;
        }

        private void visit(int v) {
            index[v] = low[v] = ++counter;
            stack.push(v);
            onStack[v] = true;
            for (int w : next.get(v)) {
                if (index[w] == 0) {
                    visit(w);
                    low[v] = Math.min(low[v], low[w]);
                } else if (onStack[w]) {
                    low[v] = Math.min(low[v], index[w]);
                }
            }
            if (low[v] != index[v]) return;
            List<Integer> component = new ArrayList<>();
            int w;
            do {
                w = stack.pop();
                onStack[w] = false;
                component.add(w);
            } while (w != v);
            Collections.sort(component);
            components.add(component);
        }

        // One way over all edges (Hierholzer), or null
        List<Integer> eulerPath() {
            int[] in = new int[size];
            int edges = 0;
            for (List<Integer> targets : next) for (int t : targets) in[t]++;
            int start = -1;
            for (int i = size - 1; i >= 0; i--) {
                int out = next.get(i).size();
                edges += out;
                if (out > 0 && (start < 0 || next.get(start).size() == in[start]) || out == in[i] + 1) start = i;
            }
            int[] used = new int[size];
            Deque<Integer> way = new ArrayDeque<>();
            LinkedList<Integer> path = new LinkedList<>();
            way.push(start);
            while (!way.isEmpty()) {
                int v = way.peek();
                if (used[v] < next.get(v).size()) way.push(next.get(v).get(used[v]++));
                else path.addFirst(way.pop());
            }
            for (int i = 1; i < path.size(); i++) if (!next.get(path.get(i - 1)).contains(path.get(i))) return null;
            return path.size() == edges + 1 ? path : null;
        }
    }

    // Edmonds and Karp; capacity is changed to what is left.
    static int maximumFlow(int[][] capacity, int source, int sink) {
        int n = capacity.length;
        int flow = 0;
        while (true) {
            int[] from = new int[n];
            Arrays.fill(from, -1);
            from[source] = source;
            Queue<Integer> queue = new ArrayDeque<>(List.of(source));
            while (!queue.isEmpty() && from[sink] < 0) {
                int v = queue.remove();
                for (int w = 0; w < n; w++) {
                    if (from[w] < 0 && capacity[v][w] > 0) {
                        from[w] = v;
                        queue.add(w);
                    }
                }
            }
            if (from[sink] < 0) return flow;
            int amount = Integer.MAX_VALUE;
            for (int v = sink; v != source; v = from[v]) amount = Math.min(amount, capacity[from[v]][v]);
            for (int v = sink; v != source; v = from[v]) {
                capacity[from[v]][v] -= amount;
                capacity[v][from[v]] += amount;
            }
            flow += amount;
        }
    }

    // Two colors so that no edge has the same color on both ends, or null
    static int[] colors(int n, int[][] edges) {
        int[] color = new int[n];
        for (int start = 0; start < n; start++) {
            if (color[start] != 0) continue;
            color[start] = 1;
            for (boolean changed = true; changed; ) {
                changed = false;
                for (int[] e : edges) {
                    if (color[e[0]] != 0 && color[e[0]] == color[e[1]]) return null;
                    if (color[e[0]] == color[e[1]]) continue;
                    if (color[e[0]] == 0) color[e[0]] = 3 - color[e[1]];
                    else if (color[e[1]] == 0) color[e[1]] = 3 - color[e[0]];
                    else continue;
                    changed = true;
                }
            }
        }
        return color;
    }

    // Gives every worker a job by moving others to another one.
    static boolean assign(int worker, boolean[][] able, int[] workerOf, boolean[] tried) {
        for (int job = 0; job < workerOf.length; job++) {
            if (!able[worker][job] || tried[job]) continue;
            tried[job] = true;
            if (workerOf[job] < 0 || assign(workerOf[job], able, workerOf, tried)) {
                workerOf[job] = worker;
                return true;
            }
        }
        return false;
    }

    public static void main(String[] args) {
        Map<String, List<String>> tasks = new LinkedHashMap<>();
        tasks.put("shoes", List.of("socks", "trousers"));
        tasks.put("jacket", List.of("shirt", "belt"));
        tasks.put("belt", List.of("trousers"));
        tasks.put("tie", List.of("shirt"));
        tasks.put("watch", List.of());
        try {
            System.out.println(order(tasks));
            tasks.put("trousers", List.of("jacket"));
            System.out.println(order(tasks));
        } catch (CycleException e) {
            System.out.println(e.getMessage());
        }

        Directed web = new Directed(9, new int[][] {{0, 1}, {1, 2}, {2, 0}, {2, 3}, {3, 4}, {4, 5}, {5, 3}, {6, 5}, {6, 7},
            {7, 6}});
        System.out.println(web.components());
        System.out.println(new Directed(3).components() + " " + new Directed(1, new int[] {0, 0}).components());

        System.out.println(new Directed(5, new int[][] {{0, 1}, {1, 2}, {2, 0}, {0, 3}, {3, 4}, {4, 0}}).eulerPath());
        System.out.println(new Directed(4, new int[][] {{0, 1}, {1, 2}, {2, 1}, {1, 3}}).eulerPath());
        System.out.println(new Directed(4, new int[][] {{0, 1}, {2, 3}}).eulerPath());

        int[][] pipes = {{0, 16, 13, 0, 0, 0}, {0, 0, 10, 12, 0, 0}, {0, 4, 0, 0, 14, 0}, {0, 0, 9, 0, 0, 20}, {0, 0, 0, 7, 0, 4},
            {0, 0, 0, 0, 0, 0}};
        System.out.println(maximumFlow(pipes, 0, 5) + " " + Arrays.toString(pipes[5]) + " " + maximumFlow(new int[3][3], 0, 2));

        System.out.println(Arrays.toString(colors(7, new int[][] {{0, 1}, {1, 2}, {2, 3}, {3, 0}, {4, 5}})));
        System.out.println(Arrays.toString(colors(3, new int[][] {{0, 1}, {1, 2}, {2, 0}})));

        String[] able = {"110000", "001001", "100000", "001100", "001100", "000001"};
        boolean[][] matrix = new boolean[6][6];
        for (int i = 0; i < 6; i++) for (int j = 0; j < 6; j++) matrix[i][j] = able[i].charAt(j) == '1';
        int[] workerOf = new int[6];
        Arrays.fill(workerOf, -1);
        int assigned = 0;
        for (int worker = 0; worker < 6; worker++) if (assign(worker, matrix, workerOf, new boolean[6])) assigned++;
        System.out.println(assigned + " " + Arrays.toString(workerOf));
    }
}
