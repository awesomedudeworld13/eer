# A dict from int to int: inserts, lookups, updates and removals with random keys.

import sys


class Lcg:
    """Random numbers that are the same in every language."""

    def __init__(self, seed):
        self.state = seed

    def next(self, bound):
        """A number from 0 to bound - 1."""
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) & 0xFFFFFFFFFFFFFFFF
        return (self.state >> 33) % bound


def main():
    n = int(sys.argv[1]) if len(sys.argv) > 1 else 1_000_000
    key_range = 2 * n
    random = Lcg(1)
    numbers = {}

    for i in range(n):
        numbers[random.next(key_range)] = i
    print(f"inserted: {len(numbers)}")

    found = 0
    total = 0
    for _ in range(2 * n):
        value = numbers.get(random.next(key_range))
        if value is not None:
            found += 1
            total += value
    print(f"found: {found}, sum: {total}")

    for _ in range(n):
        key = random.next(key_range)
        numbers[key] = numbers.get(key, 0) + 1
    print(f"after updates: {len(numbers)}")

    removed = 0
    for _ in range(n):
        if numbers.pop(random.next(key_range), None) is not None:
            removed += 1
    print(f"removed: {removed}")

    keys = 0
    values = 0
    for key, value in numbers.items():
        keys += key
        values += value
    print(f"left: {len(numbers)}, keys: {keys}, values: {values}")


if __name__ == "__main__":
    main()
