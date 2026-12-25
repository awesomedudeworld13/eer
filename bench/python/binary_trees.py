# Builds and walks many short-lived binary trees: allocating and freeing small objects.

import sys

MIN_DEPTH = 4


class Tree:
    __slots__ = ("left", "right")

    def __init__(self, left, right):
        self.left = left
        self.right = right

    @staticmethod
    def create(depth):
        if depth == 0:
            return Tree(None, None)
        return Tree(Tree.create(depth - 1), Tree.create(depth - 1))

    def count_nodes(self):
        if self.left is None:
            return 1
        return 1 + self.left.count_nodes() + self.right.count_nodes()


def main():
    max_depth = int(sys.argv[1]) if len(sys.argv) > 1 else 19
    stretch_depth = max_depth + 1
    print(f"stretch tree of depth {stretch_depth}, nodes: {Tree.create(stretch_depth).count_nodes()}")

    long_lived = Tree.create(max_depth)
    for depth in range(MIN_DEPTH, max_depth + 1, 2):
        trees = 1 << (max_depth - depth + MIN_DEPTH)
        nodes = 0
        for _ in range(trees):
            nodes += Tree.create(depth).count_nodes()
        print(f"{trees} trees of depth {depth}, nodes: {nodes}")
    print(f"long-lived tree of depth {max_depth}, nodes: {long_lived.count_nodes()}")


if __name__ == "__main__":
    main()
