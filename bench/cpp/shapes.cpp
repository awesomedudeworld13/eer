// Calls virtual functions on a mixed vector of shapes: virtual dispatch.

#include <cmath>
#include <cstdint>
#include <cstdlib>
#include <iostream>
#include <memory>
#include <numbers>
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

class Shape {
public:
    virtual ~Shape() = default;
    virtual double area() const = 0;
    virtual double perimeter() const = 0;
    virtual void scale(double factor) = 0;
};

class Circle : public Shape {
public:
    explicit Circle(double radius) : radius_(radius) {}

    double area() const override { return std::numbers::pi * radius_ * radius_; }

    double perimeter() const override { return 2 * std::numbers::pi * radius_; }

    void scale(double factor) override { radius_ *= factor; }

private:
    double radius_;
};

class Square : public Shape {
public:
    explicit Square(double side) : side_(side) {}

    double area() const override { return side_ * side_; }

    double perimeter() const override { return 4 * side_; }

    void scale(double factor) override { side_ *= factor; }

private:
    double side_;
};

class Rectangle : public Shape {
public:
    Rectangle(double width, double height) : width_(width), height_(height) {}

    double area() const override { return width_ * height_; }

    double perimeter() const override { return 2 * (width_ + height_); }

    void scale(double factor) override {
        width_ *= factor;
        height_ *= factor;
    }

private:
    double width_;
    double height_;
};

/** A triangle with a right angle between its two legs. */
class Triangle : public Shape {
public:
    Triangle(double a, double b) : a_(a), b_(b) {}

    double area() const override { return a_ * b_ / 2; }

    double perimeter() const override { return a_ + b_ + std::sqrt(a_ * a_ + b_ * b_); }

    void scale(double factor) override {
        a_ *= factor;
        b_ *= factor;
    }

private:
    double a_;
    double b_;
};

/** A square with a half circle on two opposite sides. */
class Stadium : public Shape {
public:
    explicit Stadium(double side) : side_(side) {}

    double area() const override { return side_ * side_ + std::numbers::pi * side_ * side_ / 4; }

    double perimeter() const override { return 2 * side_ + std::numbers::pi * side_; }

    void scale(double factor) override { side_ *= factor; }

private:
    double side_;
};

std::unique_ptr<Shape> randomShape(Lcg& random) {
    double a = 1 + random.next(1000) / 100.0;
    double b = 1 + random.next(1000) / 100.0;
    switch (random.next(5)) {
        case 0:
            return std::make_unique<Circle>(a);
        case 1:
            return std::make_unique<Square>(a);
        case 2:
            return std::make_unique<Rectangle>(a, b);
        case 3:
            return std::make_unique<Triangle>(a, b);
        default:
            return std::make_unique<Stadium>(a);
    }
}

using Shapes = std::vector<std::unique_ptr<Shape>>;

double totalArea(const Shapes& shapes) {
    double total = 0;
    for (const auto& shape : shapes) {
        total += shape->area();
    }
    return total;
}

double totalPerimeter(const Shapes& shapes) {
    double total = 0;
    for (const auto& shape : shapes) {
        total += shape->perimeter();
    }
    return total;
}

void scaleAll(const Shapes& shapes, double factor) {
    for (const auto& shape : shapes) {
        shape->scale(factor);
    }
}

int main(int argc, char** argv) {
    int rounds = argc > 1 ? std::atoi(argv[1]) : 15'000;
    Lcg random(1);
    Shapes shapes(2000);
    for (auto& shape : shapes) {
        shape = randomShape(random);
    }

    double area = 0;
    double perimeter = 0;
    for (int round = 0; round < rounds; round++) {
        area += totalArea(shapes);
        perimeter += totalPerimeter(shapes);
        scaleAll(shapes, round % 2 == 0 ? 1.25 : 0.8);
    }
    std::cout << "area: " << static_cast<std::int64_t>(area * 1000) << '\n';
    std::cout << "perimeter: " << static_cast<std::int64_t>(perimeter * 1000) << '\n';
}
