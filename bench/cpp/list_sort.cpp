// Sorts a vector of objects with comparators, then scans it.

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

struct Player {
    int id;
    int team;
    int score;
};

/** A number that depends on the order of the list. */
std::int64_t checksum(const std::vector<Player>& players) {
    std::int64_t checksum = 0;
    for (const Player& player : players) {
        checksum = (checksum * 31 + player.id) % 1'000'000'007;
    }
    return checksum;
}

int main(int argc, char** argv) {
    int n = argc > 1 ? std::atoi(argv[1]) : 1'000'000;
    Lcg random(1);
    std::vector<Player> players;
    for (int i = 0; i < n; i++) {
        int team = random.next(1000);
        int score = random.next(100'000);
        players.push_back({i, team, score});
    }

    // Best score first. Players with the same score are ordered by id.
    std::sort(players.begin(), players.end(), [](const Player& a, const Player& b) {
        return a.score != b.score ? a.score > b.score : a.id < b.id;
    });
    std::cout << "by score: " << checksum(players) << '\n';

    // The sort is stable, so each team stays ordered by score.
    std::stable_sort(players.begin(), players.end(), [](const Player& a, const Player& b) {
        return a.team < b.team;
    });
    std::cout << "by team: " << checksum(players) << '\n';

    std::int64_t best = 0;
    int team = -1;
    for (const Player& player : players) {
        if (player.team != team) {
            team = player.team;
            best += player.score;
        }
    }
    std::cout << "sum of the best scores: " << best << '\n';
}
