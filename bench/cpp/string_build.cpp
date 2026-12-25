// Builds a long text with std::string, then finds fields in it, cuts them out and hashes them.

#include <array>
#include <cstdint>
#include <cstdlib>
#include <iostream>
#include <string>
#include <string_view>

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

/** The hash that Java's String.hashCode gives. Unsigned, because it is meant to overflow. */
std::uint32_t hashCode(const std::string& text) {
    std::uint32_t hash = 0;
    for (char c : text) {
        hash = hash * 31 + static_cast<unsigned char>(c);
    }
    return hash;
}

/** Totals over all lines of some logs. */
struct Report {
    std::int64_t length = 0;
    int searches = 0;
    std::int64_t time = 0;
    std::uint32_t hash = 0;

    void read(const std::string& log) {
        length += static_cast<std::int64_t>(log.size());
        std::size_t start = 0;
        while (start < log.size()) {
            std::size_t user = log.find("user=", start) + 5;
            std::size_t action = log.find("action=", user) + 7;
            std::size_t end = log.find('\n', action);
            if (log.compare(action, 6, "search") == 0) {
                searches++;
            }
            std::size_t number = log.find('=', action) + 1;
            time += std::stoi(log.substr(number, end - number));
            hash = hash * 31 + hashCode(log.substr(user, 4));
            start = end + 1;
        }
    }
};

constexpr std::array<std::string_view, 5> ACTIONS = {"login", "logout", "search", "checkout", "view"};

/** A log with lines such as "id=17 user=kqzd action=search time=731". */
std::string buildLog(Lcg& random, int lines) {
    std::string log;
    for (int i = 0; i < lines; i++) {
        log += "id=";
        log += std::to_string(i);
        log += " user=";
        for (int j = 0; j < 4; j++) {
            log += static_cast<char>('a' + random.next(26));
        }
        log += " action=";
        log += ACTIONS[random.next(ACTIONS.size())];
        log += " time=";
        log += std::to_string(random.next(1000));
        log += '\n';
    }
    return log;
}

int main(int argc, char** argv) {
    int rounds = argc > 1 ? std::atoi(argv[1]) : 6000;
    Lcg random(1);
    Report report;
    for (int round = 0; round < rounds; round++) {
        report.read(buildLog(random, 1000));
    }
    std::cout << "length: " << report.length << '\n';
    std::cout << "searches: " << report.searches << ", time: " << report.time << '\n';
    std::cout << "hash: " << static_cast<std::int32_t>(report.hash) << '\n';
}
