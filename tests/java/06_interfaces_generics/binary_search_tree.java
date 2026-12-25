// style: class
// uses: inner class
import java.util.ArrayList;
import java.util.List;
import java.util.function.Consumer;

public class BinarySearchTree {
    static class Tree<K extends Comparable<K>, V> {
        private class Node {
            K key;
            V value;
            Node left;
            Node right;

            Node(K key, V value) {
                this.key = key;
                this.value = value;
            }
        }

        private Node root;
        private int size;

        V put(K key, V value) {
            if (root == null) {
                root = new Node(key, value);
                size++;
                return null;
            }
            Node n = root;
            while (true) {
                int order = key.compareTo(n.key);
                if (order == 0) {
                    V old = n.value;
                    n.value = value;
                    return old;
                }
                Node next = order < 0 ? n.left : n.right;
                if (next == null) {
                    if (order < 0) n.left = new Node(key, value);
                    else n.right = new Node(key, value);
                    size++;
                    return null;
                }
                n = next;
            }
        }

        V get(K key) {
            Node n = root;
            while (n != null) {
                int order = key.compareTo(n.key);
                if (order == 0) return n.value;
                n = order < 0 ? n.left : n.right;
            }
            return null;
        }

        boolean contains(K key) { return get(key) != null; }

        void remove(K key) { root = remove(root, key); }

        private Node remove(Node n, K key) {
            if (n == null) return null;
            int order = key.compareTo(n.key);
            if (order < 0) {
                n.left = remove(n.left, key);
            } else if (order > 0) {
                n.right = remove(n.right, key);
            } else if (n.left == null || n.right == null) {
                size--;
                return n.left != null ? n.left : n.right;
            } else {
                Node smallest = n.right;
                while (smallest.left != null) smallest = smallest.left;
                n.key = smallest.key;
                n.value = smallest.value;
                n.right = remove(n.right, smallest.key);
            }
            return n;
        }

        int height() { return height(root); }

        private int height(Node n) { return n == null ? 0 : 1 + Math.max(height(n.left), height(n.right)); }

        void inOrder(Consumer<K> action) { inOrder(root, action); }

        private void inOrder(Node n, Consumer<K> action) {
            if (n == null) return;
            inOrder(n.left, action);
            action.accept(n.key);
            inOrder(n.right, action);
        }

        List<K> between(K low, K high) {
            List<K> result = new ArrayList<>();
            between(root, low, high, result);
            return result;
        }

        private void between(Node n, K low, K high, List<K> out) {
            if (n == null) return;
            if (low.compareTo(n.key) < 0) between(n.left, low, high, out);
            if (low.compareTo(n.key) <= 0 && high.compareTo(n.key) >= 0) out.add(n.key);
            if (high.compareTo(n.key) > 0) between(n.right, low, high, out);
        }

        K floor(K key) {
            K best = null;
            Node n = root;
            while (n != null) {
                if (n.key.compareTo(key) <= 0) {
                    best = n.key;
                    n = n.right;
                } else {
                    n = n.left;
                }
            }
            return best;
        }

        private String shape(Node n) {
            if (n == null) return ".";
            if (n.left == null && n.right == null) return "" + n.key;
            return "(" + shape(n.left) + " " + n.key + " " + shape(n.right) + ")";
        }

        @Override
        public String toString() { return shape(root); }
    }

    public static void main(String[] args) {
        Tree<Integer, String> tree = new Tree<>();
        System.out.println(tree + " " + tree.height() + " " + tree.get(1) + " " + tree.floor(1));
        int[] keys = {50, 30, 70, 20, 40, 60, 80, 35, 45, 65};
        for (int k : keys) tree.put(k, "v" + k);
        System.out.println(tree + " size " + tree.size + " height " + tree.height());
        System.out.println(tree.get(45) + " " + tree.get(46) + " " + tree.contains(20) + " " + tree.contains(21));
        System.out.println(tree.put(45, "new") + " " + tree.get(45) + " " + tree.put(99, "last") + " " + tree.size);
        System.out.println(tree.between(35, 65) + " " + tree.between(36, 39) + " " + tree.between(-5, 500));
        System.out.println(tree.floor(50) + " " + tree.floor(49) + " " + tree.floor(10) + " " + tree.floor(1000));

        tree.remove(20);
        System.out.println("leaf: " + tree);
        tree.remove(80);
        System.out.println("one child: " + tree);
        tree.remove(30);
        System.out.println("two children: " + tree);
        tree.remove(50);
        System.out.println("root: " + tree);
        tree.remove(1234);
        System.out.println("missing: size " + tree.size);
        StringBuilder sb = new StringBuilder();
        tree.inOrder(k -> sb.append(k).append(' '));
        System.out.println(sb.toString().trim());
        int[] sum = {0};
        tree.inOrder(k -> sum[0] += k);
        System.out.println("sum " + sum[0]);
        for (int k : keys) tree.remove(k);
        tree.remove(99);
        System.out.println(tree + " size " + tree.size);

        Tree<String, Integer> words = new Tree<>();
        for (String w : "it was the best of times it was the worst of times".split(" ")) {
            Integer count = words.get(w);
            words.put(w, count == null ? 1 : count + 1);
        }
        words.inOrder(w -> System.out.print(w + "=" + words.get(w) + " "));
        System.out.println();
        Tree<Integer, Integer> large = new Tree<>();
        long seed = 1;
        for (int i = 0; i < 2000; i++) {
            seed = seed * 48271 % 2147483647;
            large.put((int) (seed % 10000), i);
        }
        System.out.println("large " + large.size + " " + large.between(0, 100).size() + " " + (large.height() < 40));
    }
}
