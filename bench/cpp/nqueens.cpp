// Counts the ways to place n queens on a board: recursion and backtracking with boolean arrays.

#include <cstdlib>
#include <iostream>
#include <vector>

class Board {
public:
    explicit Board(int size)
        : size_(size), columns_(size), risingDiagonals_(2 * size - 1), fallingDiagonals_(2 * size - 1) {}

    /** Places queens from this row down and returns how many ways work. */
    int countSolutions(int row) {
        if (row == size_) {
            return 1;
        }
        int solutions = 0;
        for (int column = 0; column < size_; column++) {
            int rising = row + column;
            int falling = row - column + size_ - 1;
            if (columns_[column] || risingDiagonals_[rising] || fallingDiagonals_[falling]) {
                continue;
            }
            columns_[column] = true;
            risingDiagonals_[rising] = true;
            fallingDiagonals_[falling] = true;
            solutions += countSolutions(row + 1);
            columns_[column] = false;
            risingDiagonals_[rising] = false;
            fallingDiagonals_[falling] = false;
        }
        return solutions;
    }

private:
    int size_;
    // One byte for each flag, like Java's boolean[]. std::vector<bool> would pack them into bits.
    std::vector<char> columns_;
    std::vector<char> risingDiagonals_;
    std::vector<char> fallingDiagonals_;
};

int main(int argc, char** argv) {
    int n = argc > 1 ? std::atoi(argv[1]) : 14;
    std::cout << n << " queens: " << Board(n).countSolutions(0) << " solutions\n";
}
