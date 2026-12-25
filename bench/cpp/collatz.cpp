// Finds the longest Collatz chain: 64-bit arithmetic in an unpredictable loop.

#include <cstdint>
#include <cstdlib>
#include <iostream>

/** How many steps it takes to get from n to 1. */
int chainLength(std::int64_t n) {
    int steps = 0;
    while (n != 1) {
        if (n % 2 == 0) {
            n = n / 2;
        } else {
            n = 3 * n + 1;
        }
        steps++;
    }
    return steps;
}

int main(int argc, char** argv) {
    int limit = argc > 1 ? std::atoi(argv[1]) : 3'000'000;
    int longest = 0;
    int start = 0;
    std::int64_t total = 0;
    for (int i = 1; i <= limit; i++) {
        int steps = chainLength(i);
        total += steps;
        if (steps > longest) {
            longest = steps;
            start = i;
        }
    }
    std::cout << "longest chain: " << longest << " steps from " << start << '\n';
    std::cout << "total steps: " << total << '\n';
}
