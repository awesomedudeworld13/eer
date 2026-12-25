# Dynamic programming over one-dimensional tables: a knapsack, and counting with prefix sums.

import sys

MODULUS = 1_000_000_007


class Lcg:
    """Random numbers that are the same in every language."""

    def __init__(self, seed):
        self.state = seed

    def next(self, bound):
        """A number from 0 to bound - 1."""
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) & 0xFFFFFFFFFFFFFFFF
        return (self.state >> 33) % bound


def add_item(best, weight, value):
    """best[total] is the highest value that fits into that weight. Offers one more item to pack."""
    for total in range(len(best) - 1, weight - 1, -1):
        best[total] = max(best[total], best[total - weight] + value)


def add_kind(ways, prefix, limit):
    """ways[total] is how many ways there are to pick that many things. Adds a kind that has limit of them."""
    for total in range(len(ways)):
        prefix[total + 1] = (prefix[total] + ways[total]) % MODULUS
    for total in range(len(ways)):
        first = max(0, total - limit)
        ways[total] = (prefix[total + 1] - prefix[first] + MODULUS) % MODULUS


def main():
    size = int(sys.argv[1]) if len(sys.argv) > 1 else 150_000
    random = Lcg(1)
    best = [0] * (size + 1)
    ways = [0] * (size + 1)
    prefix = [0] * (size + 2)
    ways[0] = 1
    for _ in range(1000):
        weight = 1 + random.next(1000)
        value = 1 + random.next(1000)
        add_item(best, weight, value)
        add_kind(ways, prefix, 1 + random.next(1000))
    print(f"knapsack: {best[size]}")
    print(f"ways: {ways[size]}")


if __name__ == "__main__":
    main()
