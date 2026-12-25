# Conway's Game of Life: counting neighbours on a 2-D grid of ints.

import sys


class Lcg:
    """Random numbers that are the same in every language."""

    def __init__(self, seed):
        self.state = seed

    def next(self, bound):
        """A number from 0 to bound - 1."""
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) & 0xFFFFFFFFFFFFFFFF
        return (self.state >> 33) % bound


def count_neighbours(grid, row, column):
    """How many of the eight cells around this one are alive."""
    count = -grid[row][column]
    for r in range(max(row - 1, 0), min(row + 2, len(grid))):
        for c in range(max(column - 1, 0), min(column + 2, len(grid[r]))):
            count += grid[r][c]
    return count


def next_generation(grid):
    result = [[0] * len(row) for row in grid]
    for row in range(len(grid)):
        for column in range(len(grid[row])):
            neighbours = count_neighbours(grid, row, column)
            if neighbours == 3 or (neighbours == 2 and grid[row][column] == 1):
                result[row][column] = 1
    return result


def main():
    generations = int(sys.argv[1]) if len(sys.argv) > 1 else 200
    random = Lcg(1)
    grid = [[1 if random.next(4) == 0 else 0 for _ in range(500)] for _ in range(500)]

    for _ in range(generations):
        grid = next_generation(grid)

    alive = 0
    checksum = 0
    for row in grid:
        for cell in row:
            alive += cell
            checksum = (checksum * 2 + cell) % 1_000_000_007
    print(f"alive: {alive}")
    print(f"checksum: {checksum}")


if __name__ == "__main__":
    main()
