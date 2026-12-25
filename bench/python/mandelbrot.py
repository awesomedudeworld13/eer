# Counts the iterations needed for each point of the Mandelbrot set: a tight loop on floats.

import sys

LIMIT = 500


def iterations(cr, ci):
    """How many steps the point takes to escape, or LIMIT if it never does."""
    zr = 0.0
    zi = 0.0
    count = 0
    while count < LIMIT and zr * zr + zi * zi <= 4.0:
        zr, zi = zr * zr - zi * zi + cr, 2 * zr * zi + ci
        count += 1
    return count


def main():
    size = int(sys.argv[1]) if len(sys.argv) > 1 else 1600
    total = 0
    inside = 0
    for y in range(size):
        ci = 2.0 * y / size - 1.0
        for x in range(size):
            cr = 3.0 * x / size - 2.0
            count = iterations(cr, ci)
            total += count
            if count == LIMIT:
                inside += 1
    print(f"iterations: {total}")
    print(f"points inside: {inside}")


if __name__ == "__main__":
    main()
