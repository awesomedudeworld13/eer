// Conway's Game of Life: counting neighbours on a 2-D int grid.

#include <algorithm>
#include <cstdint>
#include <cstdlib>
#include <iostream>
#include <vector>

/** Random numbers that are the same in every language. */
class Lcg {
public:
    explicit Lcg(std::uint64_t seed) : state_(seed) {}

    /** A number from 0 to bound - 1. */
    int next(int bound) {
        state_ = state_ * 6364136223846793005u + 1442695040888963407u;
        return static_cast<int>(state_ >> 33) % bound;
    }

private:
    std::uint64_t state_;
};

using Grid = std::vector<std::vector<int>>;

/** How many of the eight cells around this one are alive. */
int countNeighbours(const Grid& grid, int row, int column) {
    int rows = static_cast<int>(grid.size());
    int columns = static_cast<int>(grid[row].size());
    int count = -grid[row][column];
    for (int r = std::max(row - 1, 0); r <= std::min(row + 1, rows - 1); r++) {
        for (int c = std::max(column - 1, 0); c <= std::min(column + 1, columns - 1); c++) {
            count += grid[r][c];
        }
    }
    return count;
}

Grid nextGeneration(const Grid& grid) {
    int rows = static_cast<int>(grid.size());
    int columns = static_cast<int>(grid[0].size());
    Grid next(rows, std::vector<int>(columns));
    for (int row = 0; row < rows; row++) {
        for (int column = 0; column < columns; column++) {
            int neighbours = countNeighbours(grid, row, column);
            if (neighbours == 3 || (neighbours == 2 && grid[row][column] == 1)) {
                next[row][column] = 1;
            }
        }
    }
    return next;
}

int main(int argc, char** argv) {
    int generations = argc > 1 ? std::atoi(argv[1]) : 200;
    Lcg random(1);
    Grid grid(500, std::vector<int>(500));
    for (std::vector<int>& row : grid) {
        for (int& cell : row) {
            cell = random.next(4) == 0 ? 1 : 0;
        }
    }

    for (int i = 0; i < generations; i++) {
        grid = nextGeneration(grid);
    }

    int alive = 0;
    std::int64_t checksum = 0;
    for (const std::vector<int>& row : grid) {
        for (int cell : row) {
            alive += cell;
            checksum = (checksum * 2 + cell) % 1'000'000'007;
        }
    }
    std::cout << "alive: " << alive << '\n';
    std::cout << "checksum: " << checksum << '\n';
}
