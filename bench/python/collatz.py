# Finds the longest Collatz chain: integer arithmetic in an unpredictable loop.

import sys


def chain_length(n):
    """How many steps it takes to get from n to 1."""
    steps = 0
    while n != 1:
        if n % 2 == 0:
            n = n // 2
        else:
            n = 3 * n + 1
        steps += 1
    return steps


def main():
    limit = int(sys.argv[1]) if len(sys.argv) > 1 else 3_000_000
    longest = 0
    start = 0
    total = 0
    for i in range(1, limit + 1):
        steps = chain_length(i)
        total += steps
        if steps > longest:
            longest = steps
            start = i
    print(f"longest chain: {longest} steps from {start}")
    print(f"total steps: {total}")


if __name__ == "__main__":
    main()
