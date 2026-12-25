# Builds words from syllables and counts them in a dict.

import sys


class Lcg:
    """Random numbers that are the same in every language."""

    def __init__(self, seed):
        self.state = seed

    def next(self, bound):
        """A number from 0 to bound - 1."""
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) & 0xFFFFFFFFFFFFFFFF
        return (self.state >> 33) % bound


SYLLABLES = [
    "ba", "chi", "do", "fen", "ga", "hu", "jo", "ki", "lam", "mo",
    "ne", "or", "pi", "qua", "ru", "ste", "tu", "vi", "wo", "zan",
]


def random_word(random):
    """A word of one to four syllables."""
    syllables = 1 + random.next(4)
    return "".join([SYLLABLES[random.next(len(SYLLABLES))] for _ in range(syllables)])


def main():
    n = int(sys.argv[1]) if len(sys.argv) > 1 else 5_000_000
    random = Lcg(1)
    counts = {}
    for _ in range(n):
        word = random_word(random)
        counts[word] = counts.get(word, 0) + 1

    total = 0
    most = 0
    once = 0
    letters = 0
    for word, count in counts.items():
        total += count
        most = max(most, count)
        if count == 1:
            once += 1
        letters += len(word) * count
    print(f"words: {total}, different: {len(counts)}")
    print(f"most frequent: {most}, seen once: {once}")
    print(f"letters: {letters}")
    print(f"moki: {counts.get('moki', 0)}")


if __name__ == "__main__":
    main()
