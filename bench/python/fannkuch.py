# Flips the front of every permutation of n cards until card 0 is on top: small lists and
# unpredictable loops.

import sys


def permutations(n):
    """Goes through all permutations of the numbers 0 to n - 1. Yields the same list every time."""
    current = list(range(n))
    turns_left = list(range(1, n + 1))
    while True:
        yield current
        # Rotate the first two numbers. When that brings them back to where they started, rotate
        # the first three, and so on.
        for last in range(1, n):
            current.insert(last, current.pop(0))
            turns_left[last] -= 1
            if turns_left[last] > 0:
                break
            turns_left[last] = last + 1
        else:
            return


def count_flips(deck):
    """How many flips it takes to bring card 0 to the top. The top card says how many to flip."""
    flips = 0
    top = deck[0]
    while top != 0:
        deck[:top + 1] = deck[top::-1]
        flips += 1
        top = deck[0]
    return flips


def main():
    n = int(sys.argv[1]) if len(sys.argv) > 1 else 11
    most = 0
    checksum = 0
    sign = 1
    for permutation in permutations(n):
        flips = count_flips(permutation.copy())
        most = max(most, flips)
        checksum += sign * flips
        sign = -sign
    print(f"checksum: {checksum}")
    print(f"most flips: {most}")


if __name__ == "__main__":
    main()
