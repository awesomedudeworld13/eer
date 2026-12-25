# Lambdas called in hot loops. Each of the functions that take a lambda receives several different ones.

import sys
from math import sqrt


# Lambdas on floats, some of which capture numbers or other lambdas.


def integrate(f, steps):
    """The area under f from 0 to 1."""
    width = 1.0 / steps
    total = 0.0
    for i in range(steps):
        total += f((i + 0.5) * width)
    return total * width


def parabola(a, b, c):
    return lambda x: (a * x + b) * x + c


def derivative(f):
    h = 1e-6
    return lambda x: (f(x + h) - f(x - h)) / (2 * h)


def chain(first, second):
    return lambda x: second(first(x))


def circle(x):
    return sqrt(1 - x * x)


def run_curves(steps):
    show("cube", integrate(lambda x: x * x * x, steps))
    show("bell", integrate(lambda x: 1 / (1 + x * x), steps))
    show("circle", integrate(circle, steps))
    show("parabola", integrate(parabola(3, -2, 5), steps))
    show("derivative", integrate(derivative(parabola(3, -2, 5)), steps))
    show("chain", integrate(chain(parabola(1, 1, 1), lambda x: 1 / x), steps))


def show(name, area):
    print(f"{name}: {int(area * 1e9)}")


# Lambdas on lists of ints, some of which come out of a list of lambdas.


def update(numbers, change):
    for i, number in enumerate(numbers):
        numbers[i] = change(number)


def count(numbers, test):
    result = 0
    for number in numbers:
        if test(number):
            result += 1
    return result


def combine(numbers, operator):
    result = 0
    for number in numbers:
        result = operator(result, number)
    return result


def run_numbers(rounds):
    numbers = list(range(1000))
    limit = 5000
    changes = [
        lambda x: x + 7,
        lambda x: x * 3 % 10007,
        lambda x: x ^ 21,
        lambda x: x + limit if x < limit else x - limit,
    ]

    even = 0
    small = 0
    total = 0
    largest = 0
    mixed = 0
    for i in range(rounds):
        update(numbers, changes[i % len(changes)])
        even += count(numbers, lambda x: x % 2 == 0)
        small += count(numbers, lambda x: x < limit)
        total += combine(numbers, lambda a, b: a + b)
        largest += combine(numbers, max)
        mixed += combine(numbers, lambda a, b: (a * 31 + b) % 1_000_003)
    print(f"even: {even}, small: {small}")
    print(f"sum: {total}, largest: {largest}, mixed: {mixed}")


# Lambdas that decide what a model learns.


def fit(name, x, y, rounds, slope):
    """Fits a line through the points by gradient descent and prints it."""
    weight = 0.0
    bias = 0.0
    for _ in range(rounds):
        weight_slope = 0.0
        bias_slope = 0.0
        for xi, yi in zip(x, y):
            push = slope(yi, weight * xi + bias)
            weight_slope += push * xi
            bias_slope += push
        weight -= 0.1 * weight_slope / len(x)
        bias -= 0.1 * bias_slope / len(x)
    print(f"{name}: weight {int(weight * 1e6)}, bias {int(bias * 1e6)}")


def run_training(rounds):
    x = [i / 1000.0 for i in range(1000)]
    y = [3 * x[i] + 1 + (5 if i % 10 == 0 else i % 7 / 10.0) for i in range(1000)]
    limit = 0.5
    quantile = 0.25
    fit("squared", x, y, rounds, lambda actual, predicted: predicted - actual)
    fit("absolute", x, y, rounds, lambda actual, predicted: 1 if predicted > actual else -1)
    fit("huber", x, y, rounds, lambda actual, predicted: max(-limit, min(limit, predicted - actual)))
    fit("quantile", x, y, rounds, lambda actual, predicted: 1 - quantile if predicted > actual else -quantile)


def main():
    size = int(sys.argv[1]) if len(sys.argv) > 1 else 20_000
    run_curves(size * 500)
    run_numbers(size)
    run_training(size * 2)


if __name__ == "__main__":
    main()
