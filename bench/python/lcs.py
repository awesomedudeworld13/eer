# Longest common subsequence of string pairs: reading characters and a 2-D table.

import sys


class Lcg:
    """Random numbers that are the same in every language."""

    def __init__(self, seed):
        self.state = seed

    def next(self, bound):
        """A number from 0 to bound - 1."""
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) & 0xFFFFFFFFFFFFFFFF
        return (self.state >> 33) % bound


def random_text(random, length):
    return "".join("abcd"[random.next(4)] for _ in range(length))


def longest_common(a, b):
    best = [[0] * (len(b) + 1) for _ in range(len(a) + 1)]
    for i, x in enumerate(a, 1):
        for j, y in enumerate(b, 1):
            if x == y:
                best[i][j] = best[i - 1][j - 1] + 1
            else:
                best[i][j] = max(best[i - 1][j], best[i][j - 1])

    # Walk back through the table to collect the letters.
    common = []
    i = len(a)
    j = len(b)
    while i > 0 and j > 0:
        if a[i - 1] == b[j - 1]:
            common.append(a[i - 1])
            i -= 1
            j -= 1
        elif best[i - 1][j] >= best[i][j - 1]:
            i -= 1
        else:
            j -= 1
    return "".join(reversed(common))


def main():
    length = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
    random = Lcg(1)
    text = random_text(random, length)
    total = 0
    checksum = 0
    for _ in range(100):
        common = longest_common(text, random_text(random, length))
        total += len(common)
        for letter in common:
            checksum = (checksum * 31 + ord(letter)) % 1_000_000_007
    print(f"letters in common: {total}")
    print(f"checksum: {checksum}")


if __name__ == "__main__":
    main()
