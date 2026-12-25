// Builds words with std::string and counts them in a std::unordered_map<std::string, int>.

#include <algorithm>
#include <array>
#include <cstdint>
#include <cstdlib>
#include <iostream>
#include <string>
#include <unordered_map>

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

const std::array<std::string, 20> SYLLABLES = {
    "ba", "chi", "do", "fen", "ga", "hu", "jo", "ki", "lam", "mo",
    "ne", "or", "pi", "qua", "ru", "ste", "tu", "vi", "wo", "zan",
};

/** A word of one to four syllables. */
std::string randomWord(Lcg& random) {
    std::string word;
    int syllables = 1 + random.next(4);
    for (int i = 0; i < syllables; i++) {
        word += SYLLABLES[random.next(SYLLABLES.size())];
    }
    return word;
}

int main(int argc, char** argv) {
    int n = argc > 1 ? std::atoi(argv[1]) : 5'000'000;
    Lcg random(1);
    std::unordered_map<std::string, int> counts;
    for (int i = 0; i < n; i++) {
        counts[randomWord(random)]++;
    }

    int total = 0;
    int most = 0;
    int once = 0;
    std::int64_t letters = 0;
    for (const auto& [word, count] : counts) {
        total += count;
        most = std::max(most, count);
        if (count == 1) {
            once++;
        }
        letters += static_cast<std::int64_t>(word.size()) * count;
    }
    std::cout << "words: " << total << ", different: " << counts.size() << '\n';
    std::cout << "most frequent: " << most << ", seen once: " << once << '\n';
    std::cout << "letters: " << letters << '\n';
    auto entry = counts.find("moki");
    std::cout << "moki: " << (entry != counts.end() ? entry->second : 0) << '\n';
}
