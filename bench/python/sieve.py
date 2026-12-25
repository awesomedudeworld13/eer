# The sieve of Eratosthenes: strided writes to a list of booleans.

import sys
from math import isqrt

ROUNDS = 20


def count_primes(limit):
    """How many primes there are up to the limit."""
    composite = [False] * (limit + 1)
    for i in range(2, isqrt(limit) + 1):
        if not composite[i]:
            for j in range(i * i, limit + 1, i):
                composite[j] = True

    count = 0
    for i in range(2, limit + 1):
        if not composite[i]:
            count += 1
    return count


def main():
    limit = int(sys.argv[1]) if len(sys.argv) > 1 else 10_000_000
    total = 0
    for i in range(ROUNDS):
        total += count_primes(limit - i)
    print(f"primes: {total}")


if __name__ == "__main__":
    main()
