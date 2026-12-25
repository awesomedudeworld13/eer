// Lambdas called in hot loops. Each of the functions that take a lambda receives several different ones.
//
// As usual in C++, functions that take a lambda are templates, so the compiler makes a copy of the
// function for each lambda. The lambdas that go into an array are stored as std::function.

#include <algorithm>
#include <array>
#include <cmath>
#include <cstdint>
#include <cstdlib>
#include <functional>
#include <iostream>
#include <string>
#include <vector>

/** Lambdas on doubles, some of which capture numbers or other lambdas. */
namespace curves {

/** The area under f from 0 to 1. */
double integrate(auto f, int steps) {
    double width = 1.0 / steps;
    double sum = 0;
    for (int i = 0; i < steps; i++) {
        sum += f((i + 0.5) * width);
    }
    return sum * width;
}

auto parabola(double a, double b, double c) {
    return [=](double x) { return (a * x + b) * x + c; };
}

auto derivative(auto f) {
    double h = 1e-6;
    return [=](double x) { return (f(x + h) - f(x - h)) / (2 * h); };
}

auto chain(auto first, auto second) {
    return [=](double x) { return second(first(x)); };
}

double circle(double x) {
    return std::sqrt(1 - x * x);
}

void show(const std::string& name, double area) {
    std::cout << name << ": " << static_cast<std::int64_t>(area * 1e9) << '\n';
}

void run(int steps) {
    show("cube", integrate([](double x) { return x * x * x; }, steps));
    show("bell", integrate([](double x) { return 1 / (1 + x * x); }, steps));
    show("circle", integrate(circle, steps));
    show("parabola", integrate(parabola(3, -2, 5), steps));
    show("derivative", integrate(derivative(parabola(3, -2, 5)), steps));
    show("chain", integrate(chain(parabola(1, 1, 1), [](double x) { return 1 / x; }), steps));
}

}  // namespace curves

/** Lambdas on vectors of ints, some of which come out of an array of lambdas. */
namespace numbers {

void update(std::vector<int>& numbers, const auto& change) {
    for (int& number : numbers) {
        number = change(number);
    }
}

int count(const std::vector<int>& numbers, auto test) {
    int count = 0;
    for (int number : numbers) {
        if (test(number)) {
            count++;
        }
    }
    return count;
}

int combine(const std::vector<int>& numbers, auto op) {
    int result = 0;
    for (int number : numbers) {
        result = op(result, number);
    }
    return result;
}

void run(int rounds) {
    std::vector<int> numbers(1000);
    for (int i = 0; i < 1000; i++) {
        numbers[i] = i;
    }
    int limit = 5000;
    std::array<std::function<int(int)>, 4> changes = {
        [](int x) { return x + 7; },
        [](int x) { return x * 3 % 10007; },
        [](int x) { return x ^ 21; },
        [=](int x) { return x < limit ? x + limit : x - limit; },
    };

    std::int64_t even = 0;
    std::int64_t small = 0;
    std::int64_t sum = 0;
    std::int64_t largest = 0;
    std::int64_t mixed = 0;
    for (int round = 0; round < rounds; round++) {
        update(numbers, changes[round % changes.size()]);
        even += count(numbers, [](int x) { return x % 2 == 0; });
        small += count(numbers, [=](int x) { return x < limit; });
        sum += combine(numbers, [](int a, int b) { return a + b; });
        largest += combine(numbers, [](int a, int b) { return std::max(a, b); });
        mixed += combine(numbers, [](int a, int b) { return (a * 31 + b) % 1'000'003; });
    }
    std::cout << "even: " << even << ", small: " << small << '\n';
    std::cout << "sum: " << sum << ", largest: " << largest << ", mixed: " << mixed << '\n';
}

}  // namespace numbers

/** Lambdas that decide what a model learns. */
namespace training {

/** Fits a line through the points by gradient descent and prints it. */
void fit(const std::string& name, const std::vector<double>& x, const std::vector<double>& y,
         int rounds, auto slope) {
    double weight = 0;
    double bias = 0;
    std::size_t size = x.size();
    for (int round = 0; round < rounds; round++) {
        double weightSlope = 0;
        double biasSlope = 0;
        for (std::size_t i = 0; i < size; i++) {
            double push = slope(y[i], weight * x[i] + bias);
            weightSlope += push * x[i];
            biasSlope += push;
        }
        weight -= 0.1 * weightSlope / static_cast<double>(size);
        bias -= 0.1 * biasSlope / static_cast<double>(size);
    }
    std::cout << name << ": weight " << static_cast<std::int64_t>(weight * 1e6)
              << ", bias " << static_cast<std::int64_t>(bias * 1e6) << '\n';
}

void run(int rounds) {
    std::vector<double> x(1000);
    std::vector<double> y(1000);
    for (int i = 0; i < 1000; i++) {
        x[i] = i / 1000.0;
        y[i] = 3 * x[i] + 1 + (i % 10 == 0 ? 5 : i % 7 / 10.0);
    }
    double limit = 0.5;
    double quantile = 0.25;
    fit("squared", x, y, rounds, [](double actual, double predicted) { return predicted - actual; });
    fit("absolute", x, y, rounds, [](double actual, double predicted) { return predicted > actual ? 1 : -1; });
    fit("huber", x, y, rounds, [=](double actual, double predicted) {
        return std::max(-limit, std::min(limit, predicted - actual));
    });
    fit("quantile", x, y, rounds, [=](double actual, double predicted) {
        return predicted > actual ? 1 - quantile : -quantile;
    });
}

}  // namespace training

int main(int argc, char** argv) {
    int size = argc > 1 ? std::atoi(argv[1]) : 20'000;
    curves::run(size * 500);
    numbers::run(size);
    training::run(size * 2);
}
