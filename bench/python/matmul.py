# Multiplies matrices, stored as lists of rows, again and again with loops in i-k-j order.

import sys

ROUNDS = 500


def multiply(a, b):
    columns = len(b[0])
    result = []
    for left in a:
        row = [0.0] * columns
        for factor, other in zip(left, b):
            for j, value in enumerate(other):
                row[j] += factor * value
        result.append(row)
    return result


def main():
    n = int(sys.argv[1]) if len(sys.argv) > 1 else 200
    a = [[float((i * 7 + j * 3) % 10) for j in range(n)] for i in range(n)]
    # Each row adds up to about 1, so the products neither explode nor vanish.
    b = [[(i * 5 + j * 11) % 10 / (4.5 * n) for j in range(n)] for i in range(n)]

    total = 0.0
    for _ in range(ROUNDS):
        a = multiply(a, b)
        for i in range(n):
            total += a[i][i]
    print(f"sum of the diagonals: {int(total * 1e6)}")


if __name__ == "__main__":
    main()
