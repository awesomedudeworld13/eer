// Longest common subsequence of string pairs: reading characters and a 2-D int table.

#include <algorithm>
#include <cstdint>
#include <cstdlib>
#include <iostream>
#include <string>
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

std::string randomText(Lcg& random, int length) {
    std::string text;
    for (int i = 0; i < length; i++) {
        text += static_cast<char>('a' + random.next(4));
    }
    return text;
}

std::string longestCommon(const std::string& a, const std::string& b) {
    std::vector<std::vector<int>> best(a.size() + 1, std::vector<int>(b.size() + 1));
    for (std::size_t i = 1; i <= a.size(); i++) {
        for (std::size_t j = 1; j <= b.size(); j++) {
            if (a[i - 1] == b[j - 1]) {
                best[i][j] = best[i - 1][j - 1] + 1;
            } else {
                best[i][j] = std::max(best[i - 1][j], best[i][j - 1]);
            }
        }
    }

    // Walk back through the table to collect the letters.
    std::string common;
    std::size_t i = a.size();
    std::size_t j = b.size();
    while (i > 0 && j > 0) {
        if (a[i - 1] == b[j - 1]) {
            common += a[i - 1];
            i--;
            j--;
        } else if (best[i - 1][j] >= best[i][j - 1]) {
            i--;
        } else {
            j--;
        }
    }
    std::reverse(common.begin(), common.end());
    return common;
}

int main(int argc, char** argv) {
    int length = argc > 1 ? std::atoi(argv[1]) : 2000;
    Lcg random(1);
    std::string text = randomText(random, length);
    int total = 0;
    std::int64_t checksum = 0;
    for (int round = 0; round < 100; round++) {
        std::string common = longestCommon(text, randomText(random, length));
        total += static_cast<int>(common.size());
        for (char letter : common) {
            checksum = (checksum * 31 + letter) % 1'000'000'007;
        }
    }
    std::cout << "letters in common: " << total << '\n';
    std::cout << "checksum: " << checksum << '\n';
}
