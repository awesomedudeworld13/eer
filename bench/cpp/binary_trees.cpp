// Builds and walks many short-lived binary trees: allocating and freeing small objects.

#include <cstdlib>
#include <iostream>
#include <memory>
#include <utility>

class Tree {
public:
    Tree(std::unique_ptr<Tree> left, std::unique_ptr<Tree> right)
        : left_(std::move(left)), right_(std::move(right)) {}

    static std::unique_ptr<Tree> create(int depth) {
        if (depth == 0) {
            return std::make_unique<Tree>(nullptr, nullptr);
        }
        return std::make_unique<Tree>(create(depth - 1), create(depth - 1));
    }

    int countNodes() const {
        if (left_ == nullptr) {
            return 1;
        }
        return 1 + left_->countNodes() + right_->countNodes();
    }

private:
    std::unique_ptr<Tree> left_;
    std::unique_ptr<Tree> right_;
};

constexpr int MIN_DEPTH = 4;

int main(int argc, char** argv) {
    int maxDepth = argc > 1 ? std::atoi(argv[1]) : 19;
    int stretchDepth = maxDepth + 1;
    std::cout << "stretch tree of depth " << stretchDepth
              << ", nodes: " << Tree::create(stretchDepth)->countNodes() << '\n';

    std::unique_ptr<Tree> longLived = Tree::create(maxDepth);
    for (int depth = MIN_DEPTH; depth <= maxDepth; depth += 2) {
        int trees = 1 << (maxDepth - depth + MIN_DEPTH);
        int nodes = 0;
        for (int i = 0; i < trees; i++) {
            nodes += Tree::create(depth)->countNodes();
        }
        std::cout << trees << " trees of depth " << depth << ", nodes: " << nodes << '\n';
    }
    std::cout << "long-lived tree of depth " << maxDepth
              << ", nodes: " << longLived->countNodes() << '\n';
}
