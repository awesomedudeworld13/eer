# Counts the ways to place n queens on a board: recursion and backtracking with lists of booleans.

import sys


class Board:
    def __init__(self, size):
        self.size = size
        self.columns = [False] * size
        self.rising_diagonals = [False] * (2 * size - 1)
        self.falling_diagonals = [False] * (2 * size - 1)

    def count_solutions(self, row):
        """Places queens from this row down and returns how many ways work."""
        if row == self.size:
            return 1
        solutions = 0
        for column in range(self.size):
            rising = row + column
            falling = row - column + self.size - 1
            if self.columns[column] or self.rising_diagonals[rising] or self.falling_diagonals[falling]:
                continue
            self.columns[column] = True
            self.rising_diagonals[rising] = True
            self.falling_diagonals[falling] = True
            solutions += self.count_solutions(row + 1)
            self.columns[column] = False
            self.rising_diagonals[rising] = False
            self.falling_diagonals[falling] = False
        return solutions


def main():
    n = int(sys.argv[1]) if len(sys.argv) > 1 else 14
    print(f"{n} queens: {Board(n).count_solutions(0)} solutions")


if __name__ == "__main__":
    main()
