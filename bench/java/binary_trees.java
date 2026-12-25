// Builds and walks many short-lived binary trees: allocation and garbage collection.

class Tree {
    private final Tree left;
    private final Tree right;

    Tree(Tree left, Tree right) {
        this.left = left;
        this.right = right;
    }

    static Tree create(int depth) {
        if (depth == 0) {
            return new Tree(null, null);
        }
        return new Tree(create(depth - 1), create(depth - 1));
    }

    int countNodes() {
        if (left == null) {
            return 1;
        }
        return 1 + left.countNodes() + right.countNodes();
    }
}

class Main {
    static final int MIN_DEPTH = 4;

    public static void main(String[] args) {
        int maxDepth = args.length > 0 ? Integer.parseInt(args[0]) : 19;
        int stretchDepth = maxDepth + 1;
        System.out.println("stretch tree of depth " + stretchDepth
            + ", nodes: " + Tree.create(stretchDepth).countNodes());

        Tree longLived = Tree.create(maxDepth);
        for (int depth = MIN_DEPTH; depth <= maxDepth; depth += 2) {
            int trees = 1 << (maxDepth - depth + MIN_DEPTH);
            int nodes = 0;
            for (int i = 0; i < trees; i++) {
                nodes += Tree.create(depth).countNodes();
            }
            System.out.println(trees + " trees of depth " + depth + ", nodes: " + nodes);
        }
        System.out.println("long-lived tree of depth " + maxDepth
            + ", nodes: " + longLived.countNodes());
    }
}
