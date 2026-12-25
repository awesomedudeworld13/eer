// style: class
import java.util.*;
import java.util.function.*;

// A small neural network whose activation functions are lambdas. Only + - * / and comparisons are used, so the
// digits must agree exactly.
public class TrainingNetwork {
    record Activation(String name, DoubleUnaryOperator value, DoubleUnaryOperator slope) { }

    static final Activation SOFT_SIGN = new Activation("softsign", x -> x / (1 + Math.abs(x)), x -> {
        double d = 1 + Math.abs(x);
        return 1 / (d * d);
    });
    static final Activation LEAKY = new Activation("leaky", x -> x > 0 ? x : 0.1 * x, x -> x > 0 ? 1 : 0.1);
    static final Activation LINEAR = new Activation("linear", x -> x, x -> 1);

    static class Layer {
        final double[][] weights;
        final double[] bias;
        final Activation activation;
        double[] input;
        double[] sums;

        Layer(int in, int out, Activation activation, DoubleSupplier start) {
            weights = new double[out][in];
            bias = new double[out];
            this.activation = activation;
            for (double[] row : weights) Arrays.setAll(row, i -> start.getAsDouble());
            Arrays.setAll(bias, i -> start.getAsDouble());
        }

        double[] forward(double[] x) {
            input = x;
            sums = new double[bias.length];
            double[] out = new double[bias.length];
            for (int o = 0; o < out.length; o++) {
                double sum = bias[o];
                for (int i = 0; i < x.length; i++) sum += weights[o][i] * x[i];
                sums[o] = sum;
                out[o] = activation.value().applyAsDouble(sum);
            }
            return out;
        }

        double[] backward(double[] error, double rate) {
            double[] before = new double[input.length];
            for (int o = 0; o < bias.length; o++) {
                double delta = error[o] * activation.slope().applyAsDouble(sums[o]);
                for (int i = 0; i < input.length; i++) {
                    before[i] += delta * weights[o][i];
                    weights[o][i] -= rate * delta * input[i];
                }
                bias[o] -= rate * delta;
            }
            return before;
        }
    }

    static class Network {
        final List<Layer> layers = new ArrayList<>();

        Network add(Layer l) {
            layers.add(l);
            return this;
        }

        double predict(double... x) {
            double[] v = x;
            for (Layer l : layers) v = l.forward(v);
            return v[0];
        }

        double train(double[][] inputs, double[] targets, int epochs, IntToDoubleFunction rate,
                BiPredicate<Integer, Double> stop) {
            double loss = 0;
            for (int epoch = 1; epoch <= epochs; epoch++) {
                loss = 0;
                for (int s = 0; s < inputs.length; s++) {
                    double difference = predict(inputs[s]) - targets[s];
                    loss += difference * difference;
                    double[] error = {2 * difference};
                    for (int l = layers.size() - 1; l >= 0; l--) error = layers.get(l).backward(error, rate.applyAsDouble(epoch));
                }
                if (stop.test(epoch, loss)) break;
            }
            return loss;
        }
    }

    // Numbers between -1 and 1 that are the same in every run
    static DoubleSupplier starts(long seed) {
        long[] state = {seed};
        return () -> {
            state[0] = state[0] * 48271 % 2147483647;
            return state[0] % 2001 / 1000.0 - 1;
        };
    }

    public static void main(String[] args) {
        double[][] inputs = {{0, 0}, {0, 1}, {1, 0}, {1, 1}};
        Map<String, DoubleBinaryOperator> problems = new LinkedHashMap<>();
        problems.put("and", (a, b) -> a * b);
        problems.put("or", (a, b) -> a + b - a * b);
        problems.put("xor", (a, b) -> a != b ? 1 : 0);
        problems.put("average", (a, b) -> (a + b) / 2);

        for (Activation activation : List.of(SOFT_SIGN, LEAKY)) {
            for (Map.Entry<String, DoubleBinaryOperator> problem : problems.entrySet()) {
                double[] targets = new double[4];
                for (int i = 0; i < 4; i++) targets[i] = problem.getValue().applyAsDouble(inputs[i][0], inputs[i][1]);
                DoubleSupplier start = starts(12345);
                Network net = new Network().add(new Layer(2, 6, activation, start)).add(new Layer(6, 1, LINEAR, start));
                int[] epochs = {0};
                double loss = net.train(inputs, targets, 5000, e -> e < 1000 ? 0.05 : 0.02, (epoch, l) -> {
                    epochs[0] = epoch;
                    return l < 1e-4;
                });
                StringBuilder row = new StringBuilder(activation.name() + " " + problem.getKey() + ":");
                for (double[] x : inputs) row.append(String.format(" %.2f", net.predict(x)));
                System.out.println(row + " loss < 1e-4: " + (loss < 1e-4) + " after " + epochs[0]);
            }
        }

        DoubleSupplier start = starts(7);
        Network net = new Network().add(new Layer(2, 3, SOFT_SIGN, start)).add(new Layer(3, 1, LINEAR, start));
        System.out.println(net.predict(0.5, -1.5));
        System.out.println(net.train(inputs, new double[] {0, 1, 1, 0}, 10, e -> 0.1, (e, l) -> false));
        System.out.println(net.predict(1, 0) + " " + net.layers.get(0).weights[2][1] + " " + net.layers.get(1).bias[0]);
    }
}
