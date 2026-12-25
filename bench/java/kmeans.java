// k-means clustering on flat double arrays: nested numeric loops like those inside machine learning.

/** Random numbers that are the same in every language. */
class Lcg {
    private long state;

    Lcg(long seed) {
        state = seed;
    }

    /** A number from 0 up to, but not including, 1. */
    double nextDouble() {
        state = state * 6364136223846793005L + 1442695040888963407L;
        return (state >>> 33) / 2147483648.0;
    }
}

class KMeans {
    private final int clusters;
    private final int features;
    private final double[] centers;

    KMeans(int clusters, int features) {
        this.clusters = clusters;
        this.features = features;
        centers = new double[clusters * features];
    }

    /** Learns the centers and returns the total squared distance to them, before the last update. */
    double fit(double[] points, int[] labels, int rounds) {
        // Start from the first points.
        for (int i = 0; i < centers.length; i++) {
            centers[i] = points[i];
        }
        double error = 0;
        for (int round = 0; round < rounds; round++) {
            error = assign(points, labels);
            update(points, labels);
        }
        return error;
    }

    /** Gives each point the label of its nearest center. */
    private double assign(double[] points, int[] labels) {
        double error = 0;
        for (int i = 0; i < labels.length; i++) {
            double nearest = Double.MAX_VALUE;
            for (int c = 0; c < clusters; c++) {
                double distance = 0;
                for (int f = 0; f < features; f++) {
                    double difference = points[i * features + f] - centers[c * features + f];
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
    private void update(double[] points, int[] labels) {
        double[] sums = new double[clusters * features];
        int[] sizes = new int[clusters];
        for (int i = 0; i < labels.length; i++) {
            int label = labels[i];
            sizes[label]++;
            for (int f = 0; f < features; f++) {
                sums[label * features + f] += points[i * features + f];
            }
        }
        for (int c = 0; c < clusters; c++) {
            if (sizes[c] > 0) {
                for (int f = 0; f < features; f++) {
                    centers[c * features + f] = sums[c * features + f] / sizes[c];
                }
            }
        }
    }
}

class Main {
    public static void main(String[] args) {
        int n = args.length > 0 ? Integer.parseInt(args[0]) : 150_000;
        int clusters = 16;
        int features = 8;
        Lcg random = new Lcg(1);
        double[] points = new double[n * features];
        for (int i = 0; i < points.length; i++) {
            points[i] = random.nextDouble() * random.nextDouble() * 100;
        }

        int[] labels = new int[n];
        double error = new KMeans(clusters, features).fit(points, labels, 30);

        long checksum = 0;
        for (int label : labels) {
            checksum = (checksum * 31 + label) % 1_000_000_007;
        }
        System.out.println("error: " + (long) (error * 1000));
        System.out.println("labels: " + checksum);
    }
}
