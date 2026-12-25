// Dynamic programming over one-dimensional tables: a knapsack, and counting with prefix sums.

#include <algorithm>
#include <cstdint>
#include <cstdlib>
#include <iostream>
#include <vector>

/** Random numbers that are the same in every language. */
class Lcg {
public:
    explicit Lcg(std::uint64_t seed) : state_(seed) {}

    /** A number from 0 to bound - 1. */
    int next(int bound) {
        state_ = state_ * 6364136223846793005u + 1442695040888963407u;
        return static_cast<int>(state_ >> 33) % bound;
    }

private:
    std::uint64_t state_;
};

constexpr int MODULUS = 1'000'000'007;

/** best[total] is the highest value that fits into that weight. Offers one more item to pack. */
void addItem(std::vector<int>& best, int weight, int value) {
    for (int total = static_cast<int>(best.size()) - 1; total >= weight; total--) {
        best[total] = std::max(best[total], best[total - weight] + value);
    }
}

/** ways[total] is how many ways there are to pick that many things. Adds a kind that has limit of them. */
void addKind(std::vector<std::int64_t>& ways, std::vector<std::int64_t>& prefix, int limit) {
    int size = static_cast<int>(ways.size());
    for (int total = 0; total < size; total++) {
        prefix[total + 1] = (prefix[total] + ways[total]) % MODULUS;
    }
    for (int total = 0; total < size; total++) {
        int first = std::max(0, total - limit);
        ways[total] = (prefix[total + 1] - prefix[first] + MODULUS) % MODULUS;
    }
}

int main(int argc, char** argv) {
    int size = argc > 1 ? std::atoi(argv[1]) : 150'000;
    Lcg random(1);
    std::vector<int> best(size + 1);
    std::vector<std::int64_t> ways(size + 1);
    std::vector<std::int64_t> prefix(size + 2);
    ways[0] = 1;
    for (int i = 0; i < 1000; i++) {
        int weight = 1 + random.next(1000);
        int value = 1 + random.next(1000);
        addItem(best, weight, value);
        addKind(ways, prefix, 1 + random.next(1000));
    }
    std::cout << "knapsack: " << best[size] << '\n';
    std::cout << "ways: " << ways[size] << '\n';
}
