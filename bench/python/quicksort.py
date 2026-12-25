# A hand-written quicksort on random numbers: list access and unpredictable branches.

import sys


class Lcg:
    """Random numbers that are the same in every language."""

    def __init__(self, seed):
        self.state = seed

    def next(self, bound):
        """A number from 0 to bound - 1."""
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) & 0xFFFFFFFFFFFFFFFF
        return (self.state >> 33) % bound


def quicksort(a, low, high):
    pivot = a[(low + high) // 2]
    i = low
    j = high
    while i <= j:
        while a[i] < pivot:
            i += 1
        while a[j] > pivot:
            j -= 1
        if i <= j:
            a[i], a[j] = a[j], a[i]
            i += 1
            j -= 1
    if low < j:
        quicksort(a, low, j)
    if i < high:
        quicksort(a, i, high)


def main():
    n = int(sys.argv[1]) if len(sys.argv) > 1 else 10_000_000
    random = Lcg(1)
    a = [random.next(1_000_000_000) for _ in range(n)]

    quicksort(a, 0, n - 1)

    misplaced = 0
    for i in range(1, n):
        if a[i - 1] > a[i]:
            misplaced += 1
    checksum = 0
    for i in range(0, n, 100):
        checksum = (checksum * 31 + a[i]) % 1_000_000_007
    print(f"misplaced: {misplaced}")
    print(f"smallest: {a[0]}, middle: {a[n // 2]}, largest: {a[n - 1]}")
    print(f"checksum: {checksum}")


if __name__ == "__main__":
    main()
