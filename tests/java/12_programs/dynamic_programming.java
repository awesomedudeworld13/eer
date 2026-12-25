// style: top-level
import java.util.*;

int knapsack(int[] weights, int[] values, int capacity, List<Integer> chosen) {
    int n = weights.length;
    int[][] best = new int[n + 1][capacity + 1];
    for (int i = 1; i <= n; i++) {
        for (int c = 0; c <= capacity; c++) {
            best[i][c] = best[i - 1][c];
            if (weights[i - 1] <= c) best[i][c] = Math.max(best[i][c], best[i - 1][c - weights[i - 1]] + values[i - 1]);
        }
    }
    for (int i = n, c = capacity; i > 0; i--) {
        if (best[i][c] == best[i - 1][c]) continue;
        chosen.add(0, i - 1);
        c -= weights[i - 1];
    }
    return best[n][capacity];
}

int knapsackAnyNumber(int[] weights, int[] values, int capacity) {
    int[] best = new int[capacity + 1];
    for (int c = 1; c <= capacity; c++) {
        for (int i = 0; i < weights.length; i++) {
            if (weights[i] <= c) best[c] = Math.max(best[c], best[c - weights[i]] + values[i]);
        }
    }
    return best[capacity];
}

String longestCommon(String a, String b) {
    int[][] length = new int[a.length() + 1][b.length() + 1];
    for (int i = a.length() - 1; i >= 0; i--) {
        for (int j = b.length() - 1; j >= 0; j--) {
            length[i][j] = a.charAt(i) == b.charAt(j) ? 1 + length[i + 1][j + 1] : Math.max(length[i + 1][j], length[i][j + 1]);
        }
    }
    StringBuilder sb = new StringBuilder();
    int i = 0;
    int j = 0;
    while (i < a.length() && j < b.length()) {
        if (a.charAt(i) == b.charAt(j)) {
            sb.append(a.charAt(i++));
            j++;
        } else if (length[i + 1][j] >= length[i][j + 1]) {
            i++;
        } else {
            j++;
        }
    }
    return sb.toString();
}

int editDistance(String a, String b) {
    int[] previous = new int[b.length() + 1];
    for (int j = 0; j <= b.length(); j++) previous[j] = j;
    for (int i = 1; i <= a.length(); i++) {
        int[] current = new int[b.length() + 1];
        current[0] = i;
        for (int j = 1; j <= b.length(); j++) {
            int change = previous[j - 1] + (a.charAt(i - 1) == b.charAt(j - 1) ? 0 : 1);
            current[j] = Math.min(change, Math.min(previous[j], current[j - 1]) + 1);
        }
        previous = current;
    }
    return previous[b.length()];
}

List<Integer> longestIncreasing(int[] a) {
    int[] tails = new int[a.length];
    int[] before = new int[a.length];
    int size = 0;
    for (int i = 0; i < a.length; i++) {
        int low = 0;
        int high = size;
        while (low < high) {
            int middle = (low + high) / 2;
            if (a[tails[middle]] < a[i]) low = middle + 1;
            else high = middle;
        }
        before[i] = low > 0 ? tails[low - 1] : -1;
        tails[low] = i;
        if (low == size) size++;
    }
    LinkedList<Integer> result = new LinkedList<>();
    for (int i = size > 0 ? tails[size - 1] : -1; i >= 0; i = before[i]) result.addFirst(a[i]);
    return result;
}

long waysToChange(int amount, int... coins) {
    long[] ways = new long[amount + 1];
    ways[0] = 1;
    for (int coin : coins) for (int a = coin; a <= amount; a++) ways[a] += ways[a - coin];
    return ways[amount];
}

int fewestCoins(int amount, int... coins) {
    int[] fewest = new int[amount + 1];
    Arrays.fill(fewest, 1, amount + 1, Integer.MAX_VALUE);
    for (int a = 1; a <= amount; a++) {
        for (int coin : coins) {
            if (coin <= a && fewest[a - coin] != Integer.MAX_VALUE) fewest[a] = Math.min(fewest[a], fewest[a - coin] + 1);
        }
    }
    return fewest[amount] == Integer.MAX_VALUE ? -1 : fewest[amount];
}

// The best order for multiplying a chain of matrices
String matrixChain(int... sizes) {
    int n = sizes.length - 1;
    int[][] cost = new int[n][n];
    int[][] split = new int[n][n];
    for (int length = 2; length <= n; length++) {
        for (int i = 0, j = length - 1; j < n; i++, j++) {
            cost[i][j] = Integer.MAX_VALUE;
            for (int k = i; k < j; k++) {
                int c = cost[i][k] + cost[k + 1][j] + sizes[i] * sizes[k + 1] * sizes[j + 1];
                if (c < cost[i][j]) {
                    cost[i][j] = c;
                    split[i][j] = k;
                }
            }
        }
    }
    return brackets(split, 0, n - 1) + " " + cost[0][n - 1];
}

String brackets(int[][] split, int i, int j) {
    return i == j ? String.valueOf((char) ('A' + i)) : "(" + brackets(split, i, split[i][j])
        + brackets(split, split[i][j] + 1, j) + ")";
}

int largestSum(int[] a) {
    int best = a[0];
    int ending = a[0];
    for (int i = 1; i < a.length; i++) {
        ending = Math.max(a[i], ending + a[i]);
        best = Math.max(best, ending);
    }
    return best;
}

boolean canSplit(int[] a) {
    int sum = 0;
    for (int x : a) sum += x;
    if (sum % 2 != 0) return false;
    boolean[] reachable = new boolean[sum / 2 + 1];
    reachable[0] = true;
    for (int x : a) for (int s = sum / 2; s >= x; s--) reachable[s] |= reachable[s - x];
    return reachable[sum / 2];
}

long paths(int rows, int columns, Long[][] memory) {
    if (rows == 1 || columns == 1) return 1;
    if (memory[rows][columns] == null) {
        memory[rows][columns] = paths(rows - 1, columns, memory) + paths(rows, columns - 1, memory);
    }
    return memory[rows][columns];
}

void main() {
    List<Integer> chosen = new ArrayList<>();
    int value = knapsack(new int[] {12, 2, 1, 4, 1}, new int[] {4, 2, 1, 10, 2}, 15, chosen);
    System.out.println("knapsack " + value + " with " + chosen);
    System.out.println("any number " + knapsackAnyNumber(new int[] {3, 4, 5}, new int[] {30, 50, 60}, 14));
    System.out.println("common " + longestCommon("AGGTABQWERTY", "GXTXAYBQRXY") + " [" + longestCommon("abc", "xyz") + "]");
    System.out.println("edit " + editDistance("kitten", "sitting") + " " + editDistance("", "abc") + " "
        + editDistance("same", "same") + " " + editDistance("intention", "execution"));
    System.out.println("increasing " + longestIncreasing(new int[] {10, 9, 2, 5, 3, 7, 101, 18, 20, 1}) + " "
        + longestIncreasing(new int[0]) + " " + longestIncreasing(new int[] {4, 4, 4}));
    System.out.println("change " + waysToChange(100, 1, 5, 10, 25, 50) + " " + waysToChange(1000, 1, 2, 5, 10, 20, 50, 100, 200)
        + " " + fewestCoins(63, 1, 5, 10, 21, 25) + " " + fewestCoins(7, 5, 10) + " " + fewestCoins(0, 5));
    System.out.println("chain " + matrixChain(40, 20, 30, 10, 30) + " " + matrixChain(10, 20, 30));
    System.out.println("sum " + largestSum(new int[] {-2, 1, -3, 4, -1, 2, 1, -5, 4}) + " " + largestSum(new int[] {-3, -1, -2}));
    System.out.println("split " + canSplit(new int[] {1, 5, 11, 5}) + " " + canSplit(new int[] {1, 2, 3, 5}) + " "
        + canSplit(new int[] {2, 2, 2, 2, 2}));
    System.out.println("paths " + paths(3, 7, new Long[4][8]) + " " + paths(18, 18, new Long[19][19]));
}
