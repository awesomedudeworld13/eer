// A hand-written quicksort on random ints: array access and unpredictable branches.

#include <cstdint>
#include <cstdlib>
#include <iostream>
#include <utility>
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

void quicksort(std::vector<int>& a, int low, int high) {
    int pivot = a[low + (high - low) / 2];
    int i = low;
    int j = high;
    while (i <= j) {
        while (a[i] < pivot) {
            i++;
        }
        while (a[j] > pivot) {
            j--;
        }
        if (i <= j) {
            std::swap(a[i], a[j]);
            i++;
            j--;
        }
    }
    if (low < j) {
        quicksort(a, low, j);
    }
    if (i < high) {
        quicksort(a, i, high);
    }
}

int main(int argc, char** argv) {
    int n = argc > 1 ? std::atoi(argv[1]) : 10'000'000;
    std::vector<int> a(n);
    Lcg random(1);
    for (int& value : a) {
        value = random.next(1'000'000'000);
    }

    quicksort(a, 0, n - 1);

    int misplaced = 0;
    for (int i = 1; i < n; i++) {
        if (a[i - 1] > a[i]) {
            misplaced++;
        }
    }
    std::int64_t checksum = 0;
    for (int i = 0; i < n; i += 100) {
        checksum = (checksum * 31 + a[i]) % 1'000'000'007;
    }
    std::cout << "misplaced: " << misplaced << '\n';
    std::cout << "smallest: " << a[0] << ", middle: " << a[n / 2] << ", largest: " << a[n - 1] << '\n';
    std::cout << "checksum: " << checksum << '\n';
}
