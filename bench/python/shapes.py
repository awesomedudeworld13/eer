# Calls abstract methods on a mixed list of shapes: dynamic dispatch.

import sys
from abc import ABC, abstractmethod
from math import pi, sqrt


class Lcg:
    """Random numbers that are the same in every language."""

    def __init__(self, seed):
        self.state = seed

    def next(self, bound):
        """A number from 0 to bound - 1."""
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) & 0xFFFFFFFFFFFFFFFF
        return (self.state >> 33) % bound


class Shape(ABC):
    @abstractmethod
    def area(self): ...

    @abstractmethod
    def perimeter(self): ...

    @abstractmethod
    def scale(self, factor): ...


class Circle(Shape):
    def __init__(self, radius):
        self.radius = radius

    def area(self):
        return pi * self.radius * self.radius

    def perimeter(self):
        return 2 * pi * self.radius

    def scale(self, factor):
        self.radius *= factor


class Square(Shape):
    def __init__(self, side):
        self.side = side

    def area(self):
        return self.side * self.side

    def perimeter(self):
        return 4 * self.side

    def scale(self, factor):
        self.side *= factor


class Rectangle(Shape):
    def __init__(self, width, height):
        self.width = width
        self.height = height

    def area(self):
        return self.width * self.height

    def perimeter(self):
        return 2 * (self.width + self.height)

    def scale(self, factor):
        self.width *= factor
        self.height *= factor


class Triangle(Shape):
    """A triangle with a right angle between its two legs."""

    def __init__(self, a, b):
        self.a = a
        self.b = b

    def area(self):
        return self.a * self.b / 2

    def perimeter(self):
        return self.a + self.b + sqrt(self.a * self.a + self.b * self.b)

    def scale(self, factor):
        self.a *= factor
        self.b *= factor


class Stadium(Shape):
    """A square with a half circle on two opposite sides."""

    def __init__(self, side):
        self.side = side

    def area(self):
        return self.side * self.side + pi * self.side * self.side / 4

    def perimeter(self):
        return 2 * self.side + pi * self.side

    def scale(self, factor):
        self.side *= factor


def random_shape(random):
    a = 1 + random.next(1000) / 100.0
    b = 1 + random.next(1000) / 100.0
    match random.next(5):
        case 0:
            return Circle(a)
        case 1:
            return Square(a)
        case 2:
            return Rectangle(a, b)
        case 3:
            return Triangle(a, b)
        case _:
            return Stadium(a)


def total_area(shapes):
    total = 0.0
    for shape in shapes:
        total += shape.area()
    return total


def total_perimeter(shapes):
    total = 0.0
    for shape in shapes:
        total += shape.perimeter()
    return total


def scale_all(shapes, factor):
    for shape in shapes:
        shape.scale(factor)


def main():
    rounds = int(sys.argv[1]) if len(sys.argv) > 1 else 15_000
    random = Lcg(1)
    shapes = [random_shape(random) for _ in range(2000)]

    area = 0.0
    perimeter = 0.0
    for i in range(rounds):
        area += total_area(shapes)
        perimeter += total_perimeter(shapes)
        scale_all(shapes, 1.25 if i % 2 == 0 else 0.8)
    print(f"area: {int(area * 1000)}")
    print(f"perimeter: {int(perimeter * 1000)}")


if __name__ == "__main__":
    main()
