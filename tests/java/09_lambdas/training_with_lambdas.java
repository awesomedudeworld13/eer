// style: top-level
import java.util.*;
import java.util.function.*;

// Fitting a straight line. Every decision of the training is a lambda: model, loss, learning rate, when to stop.

record Sample(double x, double y) { }

record Step(int number, double loss, double[] weights) { }

interface Model {
    double predict(double[] weights, double x);
}

interface Loss {
    double of(double predicted, double wanted);
}

interface Gradient {
    double of(double predicted, double wanted);
}

class Trainer {
    private Loss loss = (p, y) -> (p - y) * (p - y);
    private Gradient gradient = (p, y) -> 2 * (p - y);
    private IntToDoubleFunction rate = step -> 0.01;
    private Predicate<Step> stop = s -> false;
    private Consumer<Step> onStep = s -> { };
    private DoubleUnaryOperator clip = g -> g;
    private Predicate<Sample> keep = s -> true;

    Trainer loss(Loss loss, Gradient gradient) {
        this.loss = loss;
        this.gradient = gradient;
        return this;
    }

    Trainer rate(IntToDoubleFunction rate) {
        this.rate = rate;
        return this;
    }

    Trainer stopWhen(Predicate<Step> stop) {
        this.stop = this.stop.or(stop);
        return this;
    }

    Trainer onStep(Consumer<Step> action) {
        onStep = onStep.andThen(action);
        return this;
    }

    Trainer clip(DoubleUnaryOperator clip) {
        this.clip = clip;
        return this;
    }

    Trainer keep(Predicate<Sample> keep) {
        this.keep = keep;
        return this;
    }

    // y = w0 + w1 * x
    double[] fit(List<Sample> data, int steps) {
        double[] w = {0, 0};
        for (int n = 1; n <= steps; n++) {
            double total = 0;
            double g0 = 0;
            double g1 = 0;
            int used = 0;
            for (Sample s : data) {
                if (!keep.test(s)) continue;
                double p = w[0] + w[1] * s.x();
                total += loss.of(p, s.y());
                double g = gradient.of(p, s.y());
                g0 += g;
                g1 += g * s.x();
                used++;
            }
            Step step = new Step(n, total / used, w.clone());
            onStep.accept(step);
            if (stop.test(step)) break;
            w[0] -= rate.applyAsDouble(n) * clip.applyAsDouble(g0 / used);
            w[1] -= rate.applyAsDouble(n) * clip.applyAsDouble(g1 / used);
        }
        return w;
    }
}

List<Sample> samples(int n, DoubleUnaryOperator truth, IntToDoubleFunction noise) {
    List<Sample> list = new ArrayList<>();
    for (int i = 0; i < n; i++) {
        double x = i / 4.0;
        list.add(new Sample(x, truth.applyAsDouble(x) + noise.applyAsDouble(i)));
    }
    return list;
}

String show(double[] w) {
    return String.format("y = %.4f + %.4f x", w[0], w[1]);
}

double average(List<Sample> data, ToDoubleFunction<Sample> f) {
    double sum = 0;
    for (Sample s : data) sum += f.applyAsDouble(s);
    return sum / data.size();
}

// The slope of any function of the weights, measured instead of derived
double[] numericGradient(ToDoubleFunction<double[]> f, double[] w) {
    double[] g = new double[w.length];
    double h = 1.0 / 4096;
    for (int i = 0; i < w.length; i++) {
        double[] up = w.clone();
        double[] down = w.clone();
        up[i] += h;
        down[i] -= h;
        g[i] = (f.applyAsDouble(up) - f.applyAsDouble(down)) / (2 * h);
    }
    return g;
}

void main() {
    List<Sample> exact = samples(16, x -> 3 * x - 2, i -> 0);
    List<Sample> noisy = samples(16, x -> 3 * x - 2, i -> i % 4 == 0 ? 0.5 : i % 4 == 2 ? -0.5 : 0);

    System.out.println(show(new Trainer().rate(n -> 0.1).fit(exact, 1000)));
    System.out.println(show(new Trainer().rate(n -> 0.1).fit(noisy, 1000)));

    // Nothing but + - * /, so every digit is the same everywhere.
    double[] w = new Trainer().rate(n -> 0.05).fit(noisy, 25);
    System.out.println(w[0] + " " + w[1]);

    List<String> log = new ArrayList<>();
    int[] last = {0};
    new Trainer().rate(n -> 0.1 / (1 + n / 100)).stopWhen(s -> s.loss() < 1e-3).stopWhen(s -> s.number() == 500)
        .onStep(s -> { if (s.number() % 50 == 0) log.add(String.format("%d:%.5f", s.number(), s.loss())); })
        .onStep(s -> last[0] = s.number())
        .fit(exact, 10000);
    System.out.println(log + " stopped at " + last[0]);

    // One wild value: the absolute error cares less about it than the squared error, and it can be left out.
    List<Sample> wild = new ArrayList<>(exact);
    wild.set(9, new Sample(wild.get(9).x(), 90));
    Loss absolute = (p, y) -> Math.abs(p - y);
    Gradient sign = (p, y) -> Math.signum(p - y);
    System.out.println("squared  " + show(new Trainer().rate(n -> 0.1).fit(wild, 2000)));
    double[] robust = new Trainer().loss(absolute, sign).rate(n -> 1.0 / (n + 10)).fit(wild, 5000);
    System.out.printf("absolute %.2f %.2f%n", robust[0], robust[1]);
    System.out.println("without  " + show(new Trainer().rate(n -> 0.1).keep(s -> s.y() < 50).fit(wild, 2000)));
    System.out.println("clipped  " + show(new Trainer().rate(n -> 0.1).clip(g -> Math.max(-1, Math.min(1, g))).fit(exact, 3000)));

    // Any model, any loss
    Model parabola = (v, x) -> v[0] + v[1] * x + v[2] * x * x;
    List<Sample> curved = samples(9, x -> 1 - x + 0.5 * x * x, i -> 0);
    double[] v = {0, 0, 0};
    ToDoubleFunction<double[]> error = t -> average(curved, s -> {
        double d = parabola.predict(t, s.x()) - s.y();
        return d * d;
    });
    for (int i = 0; i < 4000; i++) {
        double[] g = numericGradient(error, v);
        for (int k = 0; k < 3; k++) v[k] -= 0.1 * g[k];
    }
    System.out.printf("%.3f %.3f %.3f, error below 1e-6: %b%n", v[0], v[1], v[2], error.applyAsDouble(v) < 1e-6);
}
