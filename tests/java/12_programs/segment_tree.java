// style: top-level
import java.util.*;
import java.util.function.IntBinaryOperator;

class SegmentTree {
    private final int size;
    private final int[] nodes;
    private final int neutral;
    private final IntBinaryOperator join;

    SegmentTree(int[] values, int neutral, IntBinaryOperator join) {
        this.neutral = neutral;
        this.join = join;
        int n = 1;
        while (n < values.length) n <<= 1;
        size = n;
        nodes = new int[2 * n];
        Arrays.fill(nodes, neutral);
        System.arraycopy(values, 0, nodes, n, values.length);
        for (int i = n - 1; i > 0; i--) nodes[i] = join.applyAsInt(nodes[2 * i], nodes[2 * i + 1]);
    }

    void set(int index, int value) {
        int i = index + size;
        nodes[i] = value;
        while ((i /= 2) > 0) nodes[i] = join.applyAsInt(nodes[2 * i], nodes[2 * i + 1]);
    }

    // The range includes from but not to.
    int query(int from, int to) {
        int left = neutral;
        int right = neutral;
        for (int l = from + size, r = to + size; l < r; l >>= 1, r >>= 1) {
            if ((l & 1) == 1) left = join.applyAsInt(left, nodes[l++]);
            if ((r & 1) == 1) right = join.applyAsInt(nodes[--r], right);
        }
        return join.applyAsInt(left, right);
    }
}

// Adds to whole ranges and remembers the additions that have not been passed on yet.
class RangeTree {
    private final int n;
    private final long[] sum;
    private final long[] largest;
    private final long[] waiting;

    RangeTree(int n) {
        this.n = n;
        sum = new long[4 * n];
        largest = new long[4 * n];
        waiting = new long[4 * n];
    }

    void add(int from, int to, long x) { add(1, 0, n - 1, from, to, x); }

    long sum(int from, int to) { return query(1, 0, n - 1, from, to, true); }

    long max(int from, int to) { return query(1, 0, n - 1, from, to, false); }

    private void apply(int node, int length, long x) {
        sum[node] += x * length;
        largest[node] += x;
        waiting[node] += x;
    }

    private void pass(int node, int low, int middle, int high) {
        if (waiting[node] == 0) return;
        apply(2 * node, middle - low + 1, waiting[node]);
        apply(2 * node + 1, high - middle, waiting[node]);
        waiting[node] = 0;
    }

    private void add(int node, int low, int high, int from, int to, long x) {
        if (to < low || high < from) return;
        if (from <= low && high <= to) {
            apply(node, high - low + 1, x);
            return;
        }
        int middle = (low + high) / 2;
        pass(node, low, middle, high);
        add(2 * node, low, middle, from, to, x);
        add(2 * node + 1, middle + 1, high, from, to, x);
        sum[node] = sum[2 * node] + sum[2 * node + 1];
        largest[node] = Math.max(largest[2 * node], largest[2 * node + 1]);
    }

    private long query(int node, int low, int high, int from, int to, boolean asSum) {
        if (to < low || high < from) return asSum ? 0 : Long.MIN_VALUE;
        if (from <= low && high <= to) return asSum ? sum[node] : largest[node];
        int middle = (low + high) / 2;
        pass(node, low, middle, high);
        long a = query(2 * node, low, middle, from, to, asSum);
        long b = query(2 * node + 1, middle + 1, high, from, to, asSum);
        return asSum ? a + b : Math.max(a, b);
    }
}

// Sums of the first values, in half the memory of a tree
class Fenwick {
    private final long[] tree;

    Fenwick(int n) { tree = new long[n + 1]; }

    void add(int index, long x) { for (int i = index + 1; i < tree.length; i += i & -i) tree[i] += x; }

    long sumBefore(int index) {
        long total = 0;
        for (int i = index; i > 0; i -= i & -i) total += tree[i];
        return total;
    }
}

int gcd(int a, int b) {
    return b == 0 ? a : gcd(b, a % b);
}

long inversions(int[] a) {
    int[] sorted = a.clone();
    Arrays.sort(sorted);
    Fenwick seen = new Fenwick(a.length);
    long count = 0;
    for (int i = 0; i < a.length; i++) {
        int rank = Arrays.binarySearch(sorted, a[i]);
        count += i - seen.sumBefore(rank + 1);
        seen.add(rank, 1);
    }
    return count;
}

void main() {
    int[] values = {5, 3, 8, 6, 2, 7, 4, 1, 9};
    SegmentTree sums = new SegmentTree(values, 0, Integer::sum);
    SegmentTree smallest = new SegmentTree(values, Integer.MAX_VALUE, Math::min);
    SegmentTree largest = new SegmentTree(values, Integer.MIN_VALUE, (a, b) -> a > b ? a : b);
    SegmentTree divisors = new SegmentTree(new int[] {12, 18, 24, 60, 7}, 0, this::gcd);
    System.out.println(sums.query(0, 9) + " " + sums.query(2, 5) + " " + sums.query(4, 4) + " " + sums.query(8, 9));
    System.out.println(smallest.query(0, 4) + " " + smallest.query(3, 9) + " " + largest.query(3, 8) + " "
        + smallest.query(1, 1));
    System.out.println(divisors.query(0, 4) + " " + divisors.query(1, 3) + " " + divisors.query(0, 5));
    sums.set(4, 100);
    smallest.set(7, 50);
    largest.set(0, -5);
    System.out.println(sums.query(0, 9) + " " + sums.query(2, 5) + " " + smallest.query(3, 9) + " " + largest.query(0, 1));

    // Not the same from both sides: the order of the parts matters.
    SegmentTree digits = new SegmentTree(new int[] {1, 2, 3, 4, 5}, -1, (a, b) -> {
        if (a < 0) return b;
        if (b < 0) return a;
        int shift = 10;
        while (shift <= b) shift *= 10;
        return a * shift + b;
    });
    System.out.println(digits.query(0, 5) + " " + digits.query(1, 4) + " " + digits.query(3, 5));

    RangeTree tree = new RangeTree(10);
    tree.add(0, 9, 1);
    tree.add(2, 5, 10);
    tree.add(5, 7, -3);
    StringBuilder sb = new StringBuilder();
    for (int i = 0; i < 10; i++) sb.append(tree.sum(i, i)).append(' ');
    System.out.println(sb + "| " + tree.sum(0, 9) + " " + tree.sum(4, 6) + " " + tree.max(0, 9) + " " + tree.max(6, 7));

    // The tree against a plain array, with many changes from a formula
    int n = 200;
    RangeTree large = new RangeTree(n);
    long[] plain = new long[n];
    int wrong = 0;
    long total = 0;
    long state = 7;
    for (int step = 0; step < 2000; step++) {
        state = (state * 1103515245L + 12345) & 0x7fffffff;
        int a = (int) (state >> 8) % n;
        state = (state * 1103515245L + 12345) & 0x7fffffff;
        int b = (int) (state >> 8) % n;
        int from = Math.min(a, b);
        int to = Math.max(a, b);
        if (step % 3 != 0) {
            long x = state % 1000 - 500;
            large.add(from, to, x);
            for (int i = from; i <= to; i++) plain[i] += x;
        } else {
            long sum = 0;
            long max = Long.MIN_VALUE;
            for (int i = from; i <= to; i++) {
                sum += plain[i];
                max = Math.max(max, plain[i]);
            }
            if (large.sum(from, to) != sum || large.max(from, to) != max) wrong++;
            total = total * 31 + sum;
        }
    }
    System.out.println("wrong " + wrong + ", check " + total);
    System.out.println(inversions(new int[] {8, 4, 2, 1}) + " " + inversions(new int[] {1, 2, 3}) + " " + inversions(values));
}
