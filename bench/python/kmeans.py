# k-means clustering on flat lists of floats: nested numeric loops like those inside machine learning.

import sys


class Lcg:
    """Random numbers that are the same in every language."""

    def __init__(self, seed):
        self.state = seed

    def next_float(self):
        """A number from 0 up to, but not including, 1."""
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) & 0xFFFFFFFFFFFFFFFF
        return (self.state >> 33) / 2147483648.0


class KMeans:
    def __init__(self, clusters, features):
        self.clusters = clusters
        self.features = features
        self.centers = [0.0] * (clusters * features)

    def fit(self, points, labels, rounds):
        """Learns the centers and returns the total squared distance to them, before the last update."""
        # Start from the first points.
        self.centers = points[:len(self.centers)]
        error = 0.0
        for _ in range(rounds):
            error = self.assign(points, labels)
            self.update(points, labels)
        return error

    def assign(self, points, labels):
        """Gives each point the label of its nearest center."""
        features = self.features
        centers = self.centers
        error = 0.0
        for i in range(len(labels)):
            nearest = float("inf")
            for c in range(self.clusters):
                distance = 0.0
                for f in range(features):
                    difference = points[i * features + f] - centers[c * features + f]
                    distance += difference * difference
                if distance < nearest:
                    nearest = distance
                    labels[i] = c
            error += nearest
        return error

    def update(self, points, labels):
        """Moves each center to the middle of its points."""
        features = self.features
        sums = [0.0] * (self.clusters * features)
        sizes = [0] * self.clusters
        for i, label in enumerate(labels):
            sizes[label] += 1
            for f in range(features):
                sums[label * features + f] += points[i * features + f]
        for c in range(self.clusters):
            if sizes[c] > 0:
                for f in range(features):
                    self.centers[c * features + f] = sums[c * features + f] / sizes[c]


def main():
    n = int(sys.argv[1]) if len(sys.argv) > 1 else 150_000
    clusters = 16
    features = 8
    random = Lcg(1)
    points = [random.next_float() * random.next_float() * 100 for _ in range(n * features)]

    labels = [0] * n
    error = KMeans(clusters, features).fit(points, labels, 30)

    checksum = 0
    for label in labels:
        checksum = (checksum * 31 + label) % 1_000_000_007
    print(f"error: {int(error * 1000)}")
    print(f"labels: {checksum}")


if __name__ == "__main__":
    main()
