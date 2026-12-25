// Counts the iterations needed for each point of the Mandelbrot set: a tight loop on doubles.

#include <cstdint>
#include <cstdlib>
#include <iostream>

constexpr int LIMIT = 500;

/** How many steps the point takes to escape, or LIMIT if it never does. */
int iterations(double cr, double ci) {
    double zr = 0;
    double zi = 0;
    int count = 0;
    while (count < LIMIT && zr * zr + zi * zi <= 4.0) {
        double next = zr * zr - zi * zi + cr;
        zi = 2 * zr * zi + ci;
        zr = next;
        count++;
    }
    return count;
}

int main(int argc, char** argv) {
    int size = argc > 1 ? std::atoi(argv[1]) : 1600;
    std::int64_t total = 0;
    int inside = 0;
    for (int y = 0; y < size; y++) {
        double ci = 2.0 * y / size - 1.0;
        for (int x = 0; x < size; x++) {
            double cr = 3.0 * x / size - 2.0;
            int count = iterations(cr, ci);
            total += count;
            if (count == LIMIT) {
                inside++;
            }
        }
    }
    std::cout << "iterations: " << total << '\n';
    std::cout << "points inside: " << inside << '\n';
}
