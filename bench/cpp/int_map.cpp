// std::unordered_map<int, int>: inserts, lookups, updates and removals with random keys.

#include <cstdint>
#include <cstdlib>
#include <iostream>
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

int main(int argc, char** argv) {
    int n = argc > 1 ? std::atoi(argv[1]) : 1'000'000;
    int range = 2 * n;
    Lcg random(1);
    std::unordered_map<int, int> map;

    for (int i = 0; i < n; i++) {
        map[random.next(range)] = i;
    }
    std::cout << "inserted: " << map.size() << '\n';

    int found = 0;
    std::int64_t sum = 0;
    for (int i = 0; i < 2 * n; i++) {
        auto entry = map.find(random.next(range));
        if (entry != map.end()) {
            found++;
            sum += entry->second;
        }
    }
    std::cout << "found: " << found << ", sum: " << sum << '\n';

    for (int i = 0; i < n; i++) {
        map[random.next(range)]++;
    }
    std::cout << "after updates: " << map.size() << '\n';

    int removed = 0;
    for (int i = 0; i < n; i++) {
        if (map.erase(random.next(range)) > 0) {
            removed++;
        }
    }
    std::cout << "removed: " << removed << '\n';

    std::int64_t keys = 0;
    std::int64_t values = 0;
    for (const auto& [key, value] : map) {
        keys += key;
        values += value;
    }
    std::cout << "left: " << map.size() << ", keys: " << keys << ", values: " << values << '\n';
}
