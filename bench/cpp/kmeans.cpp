// k-means clustering on flat vectors of doubles: nested numeric loops like those inside machine learning.

#include <cstddef>
#include <cstdint>
#include <cstdlib>
#include <iostream>
#include <limits>
#include <vector>

/** Random numbers that are the same in every language. */
class Lcg {
public:
    explicit Lcg(std::uint64_t seed) : state_(seed) {}

    /** A number from 0 up to, but not including, 1. */
    double nextDouble() {
        state_ = state_ * 6364136223846793005u + 1442695040888963407u;
        return static_cast<double>(state_ >> 33) / 2147483648.0;
    }

private:
    std::uint64_t state_;
};

class KMeans {
public:
    KMeans(int clusters, int features)
        : clusters_(clusters), features_(features), centers_(clusters * features) {}

    /** Learns the centers and returns the total squared distance to them, before the last update. */
    double fit(const std::vector<double>& points, std::vector<int>& labels, int rounds) {
        // Start from the first points.
        for (std::size_t i = 0; i < centers_.size(); i++) {
            centers_[i] = points[i];
        }
        double error = 0;
        for (int round = 0; round < rounds; round++) {
            error = assign(points, labels);
            update(points, labels);
        }
        return error;
    }

private:
    /** Gives each point the label of its nearest center. */
    double assign(const std::vector<double>& points, std::vector<int>& labels) const {
        double error = 0;
        int size = static_cast<int>(labels.size());
        for (int i = 0; i < size; i++) {
            double nearest = std::numeric_limits<double>::max();
            for (int c = 0; c < clusters_; c++) {
                double distance = 0;
                for (int f = 0; f < features_; f++) {
                    double difference = points[i * features_ + f] - centers_[c * features_ + f];
                    distance += difference * difference;
                }
                if (distance < nearest) {
                    nearest = distance;
                    labels[i] = c;
                }
            }
            error += nearest;
        }
        return error;
    }

    /** Moves each center to the middle of its points. */
    void update(const std::vector<double>& points, const std::vector<int>& labels) {
        std::vector<double> sums(clusters_ * features_);
        std::vector<int> sizes(clusters_);
        int size = static_cast<int>(labels.size());
        for (int i = 0; i < size; i++) {
            int label = labels[i];
            sizes[label]++;
            for (int f = 0; f < features_; f++) {
                sums[label * features_ + f] += points[i * features_ + f];
            }
        }
        for (int c = 0; c < clusters_; c++) {
            if (sizes[c] > 0) {
                for (int f = 0; f < features_; f++) {
                    centers_[c * features_ + f] = sums[c * features_ + f] / sizes[c];
                }
            }
        }
    }

    int clusters_;
    int features_;
    std::vector<double> centers_;
};

int main(int argc, char** argv) {
    int n = argc > 1 ? std::atoi(argv[1]) : 150'000;
    int clusters = 16;
    int features = 8;
    Lcg random(1);
    std::vector<double> points(n * features);
    for (double& value : points) {
        double first = random.nextDouble();
        value = first * random.nextDouble() * 100;
    }

    std::vector<int> labels(n);
    double error = KMeans(clusters, features).fit(points, labels, 30);

    std::int64_t checksum = 0;
    for (int label : labels) {
        checksum = (checksum * 31 + label) % 1'000'000'007;
    }
    std::cout << "error: " << static_cast<std::int64_t>(error * 1000) << '\n';
    std::cout << "labels: " << checksum << '\n';
}
