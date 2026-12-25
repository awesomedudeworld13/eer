// style: class
import java.util.*;

public class Dijkstra {
    record Edge(int to, int weight) { }

    record Entry(int node, long distance) implements Comparable<Entry> {
        @Override
        public int compareTo(Entry o) {
            int byDistance = Long.compare(distance, o.distance);
            return byDistance != 0 ? byDistance : Integer.compare(node, o.node);
        }
    }

    static class Graph {
        static final long FAR = Long.MAX_VALUE;
        final List<List<Edge>> edges = new ArrayList<>();
        final List<String> names = new ArrayList<>();
        private final Map<String, Integer> numbers = new HashMap<>();

        int node(String name) {
            return numbers.computeIfAbsent(name, k -> {
                names.add(k);
                edges.add(new ArrayList<>());
                return names.size() - 1;
            });
        }

        void road(String a, String b, int weight) {
            edges.get(node(a)).add(new Edge(node(b), weight));
            edges.get(node(b)).add(new Edge(node(a), weight));
        }

        int size() { return edges.size(); }

        long[] distances(int start, int[] previous) {
            long[] distance = new long[size()];
            Arrays.fill(distance, FAR);
            Arrays.fill(previous, -1);
            distance[start] = 0;
            PriorityQueue<Entry> queue = new PriorityQueue<>();
            queue.add(new Entry(start, 0));
            while (!queue.isEmpty()) {
                Entry e = queue.poll();
                if (e.distance() > distance[e.node()]) continue;
                for (Edge edge : edges.get(e.node())) {
                    long next = e.distance() + edge.weight();
                    if (next < distance[edge.to()]) {
                        distance[edge.to()] = next;
                        previous[edge.to()] = e.node();
                        queue.add(new Entry(edge.to(), next));
                    }
                }
            }
            return distance;
        }

        String route(String from, String to) {
            int[] previous = new int[size()];
            long distance = distances(node(from), previous)[node(to)];
            if (distance == FAR) return "no way from " + from + " to " + to;
            Deque<String> path = new ArrayDeque<>();
            for (int n = node(to); n != -1; n = previous[n]) path.push(names.get(n));
            return String.join(" > ", path) + " (" + distance + ")";
        }

        // All distances at once, by trying every node as a stop on the way
        long[][] all() {
            int n = size();
            long[][] d = new long[n][n];
            for (int i = 0; i < n; i++) {
                Arrays.fill(d[i], FAR);
                d[i][i] = 0;
                for (Edge e : edges.get(i)) d[i][e.to()] = Math.min(d[i][e.to()], e.weight());
            }
            for (int k = 0; k < n; k++) {
                for (int i = 0; i < n; i++) {
                    if (d[i][k] == FAR) continue;
                    for (int j = 0; j < n; j++) if (d[k][j] != FAR) d[i][j] = Math.min(d[i][j], d[i][k] + d[k][j]);
                }
            }
            return d;
        }
    }

    // Also works with negative weights; returns null when there is a negative cycle.
    static int[] bellmanFord(int nodes, int[][] edges, int start) {
        int[] distance = new int[nodes];
        Arrays.fill(distance, Integer.MAX_VALUE);
        distance[start] = 0;
        for (int round = 0; round <= nodes; round++) {
            boolean changed = false;
            for (int[] e : edges) {
                if (distance[e[0]] == Integer.MAX_VALUE || distance[e[0]] + e[2] >= distance[e[1]]) continue;
                distance[e[1]] = distance[e[0]] + e[2];
                changed = true;
            }
            if (!changed) return distance;
        }
        return null;
    }

    public static void main(String[] args) {
        Graph map = new Graph();
        String[] roads = {"Arad-Sibiu 140", "Arad-Zerind 75", "Arad-Timis 118", "Zerind-Oradea 71", "Oradea-Sibiu 151",
            "Sibiu-Fagaras 99", "Sibiu-Rimnicu 80", "Rimnicu-Pitesti 97", "Rimnicu-Craiova 146", "Craiova-Pitesti 138",
            "Fagaras-Bucharest 211", "Pitesti-Bucharest 101", "Iasi-Neamt 87"};
        for (String r : roads) {
            String[] parts = r.split(" ");
            String[] ends = parts[0].split("-");
            map.road(ends[0], ends[1], Integer.parseInt(parts[1]));
        }
        System.out.println(map.size() + " towns");
        System.out.println(map.route("Arad", "Bucharest"));
        System.out.println(map.route("Bucharest", "Oradea"));
        System.out.println(map.route("Arad", "Arad"));
        System.out.println(map.route("Arad", "Iasi"));

        // A large graph from a formula: both methods must agree.
        Graph large = new Graph();
        int n = 60;
        for (int i = 0; i < n; i++) large.node("n" + i);
        for (int i = 0; i < n; i++) {
            for (int j = 1; j <= 3; j++) large.road("n" + i, "n" + (i * j + 7 * j + 1) % n, (i * 31 + j * 17) % 23 + 1);
        }
        long[][] all = large.all();
        long total = 0;
        int farthest = 0;
        boolean same = true;
        for (int i = 0; i < n; i++) {
            long[] d = large.distances(i, new int[n]);
            same &= Arrays.equals(d, all[i]);
            for (long x : d) {
                total += x;
                farthest = (int) Math.max(farthest, x);
            }
        }
        System.out.println("same " + same + ", total " + total + ", farthest " + farthest);
        System.out.println(large.route("n0", "n59"));

        int[][] negative = {{0, 1, 4}, {0, 2, 5}, {1, 3, -2}, {2, 1, -3}, {3, 4, 1}};
        System.out.println(Arrays.toString(bellmanFord(6, negative, 0)));
        System.out.println(bellmanFord(3, new int[][] {{0, 1, 1}, {1, 2, -2}, {2, 0, 0}}, 0) == null ? "negative cycle" : "fine");
    }
}
