// Flips the front of every permutation of n cards until card 0 is on top: small int arrays and
// unpredictable loops.

#include <algorithm>
#include <cstddef>
#include <cstdlib>
#include <iostream>
#include <numeric>
#include <utility>
#include <vector>

/** Goes through all permutations of the numbers 0 to n - 1. */
class Permutations {
public:
    explicit Permutations(int n) : current_(n), turnsLeft_(n) {
        std::iota(current_.begin(), current_.end(), 0);
        std::iota(turnsLeft_.begin(), turnsLeft_.end(), 1);
    }

    const std::vector<int>& current() const { return current_; }

    /** Moves to the next permutation. Returns false when all have been seen. */
    bool next() {
        // Rotate the first two numbers. When that brings them back to where they started, rotate
        // the first three, and so on.
        for (std::size_t last = 1; last < current_.size(); last++) {
            int first = current_[0];
            for (std::size_t i = 0; i < last; i++) {
                current_[i] = current_[i + 1];
            }
            current_[last] = first;
            turnsLeft_[last]--;
            if (turnsLeft_[last] > 0) {
                return true;
            }
            turnsLeft_[last] = static_cast<int>(last) + 1;
        }
        return false;
    }

private:
    std::vector<int> current_;
    std::vector<int> turnsLeft_;
};

/** How many flips it takes to bring card 0 to the top. The top card says how many to flip. */
int countFlips(std::vector<int>& deck) {
    int flips = 0;
    int top = deck[0];
    while (top != 0) {
        for (int low = 0, high = top; low < high; low++, high--) {
            std::swap(deck[low], deck[high]);
        }
        flips++;
        top = deck[0];
    }
    return flips;
}

int main(int argc, char** argv) {
    int n = argc > 1 ? std::atoi(argv[1]) : 11;
    Permutations permutations(n);
    std::vector<int> deck(n);
    int most = 0;
    int checksum = 0;
    int sign = 1;
    do {
        for (int i = 0; i < n; i++) {
            deck[i] = permutations.current()[i];
        }
        int flips = countFlips(deck);
        most = std::max(most, flips);
        checksum += sign * flips;
        sign = -sign;
    } while (permutations.next());
    std::cout << "checksum: " << checksum << '\n';
    std::cout << "most flips: " << most << '\n';
}
