// The sieve of Eratosthenes: strided writes to a boolean array.

#include <cstdint>
#include <cstdlib>
#include <iostream>
#include <vector>

constexpr int ROUNDS = 20;

/** How many primes there are up to the limit. */
int countPrimes(int limit) {
    // One byte for each flag, like Java's boolean[]. std::vector<bool> would pack them into bits.
    std::vector<char> composite(limit + 1);
    for (int i = 2; i * i <= limit; i++) {
        if (!composite[i]) {
            for (int j = i * i; j <= limit; j += i) {
                composite[j] = true;
            }
        }
    }

    int count = 0;
    for (int i = 2; i <= limit; i++) {
        if (!composite[i]) {
            count++;
        }
    }
    return count;
}

int main(int argc, char** argv) {
    int limit = argc > 1 ? std::atoi(argv[1]) : 10'000'000;
    std::int64_t total = 0;
    for (int round = 0; round < ROUNDS; round++) {
        total += countPrimes(limit - round);
    }
    std::cout << "primes: " << total << '\n';
}
