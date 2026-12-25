# Largest singular value of an endless matrix, by repeated multiplication: division and addition of floats.

import sys
from math import sqrt


def entry(i, j):
    """The matrix entry at row i, column j."""
    return 1.0 / ((i + j) * (i + j + 1) // 2 + i + 1)


def multiply(v):
    """A * v"""
    result = []
    for i in range(len(v)):
        total = 0.0
        for j, value in enumerate(v):
            total += entry(i, j) * value
        result.append(total)
    return result


def multiply_transposed(v):
    """transpose(A) * v"""
    result = []
    for i in range(len(v)):
        total = 0.0
        for j, value in enumerate(v):
            total += entry(j, i) * value
        result.append(total)
    return result


def main():
    n = int(sys.argv[1]) if len(sys.argv) > 1 else 3000
    u = [1.0] * n
    for _ in range(10):
        v = multiply_transposed(multiply(u))
        u = multiply_transposed(multiply(v))

    uv = 0.0
    vv = 0.0
    for a, b in zip(u, v):
        uv += a * b
        vv += b * b
    print(f"norm: {int(sqrt(uv / vv) * 1e9)}")


if __name__ == "__main__":
    main()
