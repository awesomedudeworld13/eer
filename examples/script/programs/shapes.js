// Classes, and errors of your own.
class Shape {
    sides = 0;
    constructor(name) { this.name = name; }
    area() { throw new NoArea(this); }
    toString() { return `${this.name} with ${this.sides} sides and area ${this.area().toFixed(2)}`; }
    static largest(...shapes) { return shapes.reduce((a, b) => a.area() > b.area() ? a : b); }
}
class Circle extends Shape {
    constructor(r) {
        super("circle");
        this.r = r;
    }
    area() { return Math.PI * this.r ** 2; }
}
class Rectangle extends Shape {
    sides = 4;
    constructor(a, b, name = "rectangle") {
        super(name);
        Object.assign(this, { a, b });
    }
    area() { return this.a * this.b; }
}
class Square extends Rectangle {
    constructor(a) { super(a, a, "square"); }
    toString() { return "a " + super.toString(); }
}
class NoArea extends Error {
    constructor(shape) {
        super(`${shape.name} has no area`);
        this.name = "NoArea";
        this.shape = shape;
    }
}
const shapes = [new Circle(1.5), new Rectangle(2, 3.25), new Square(2.5)];
for (const s of shapes) print(s);
print("largest:", Shape.largest(...shapes), shapes[2] instanceof Rectangle, shapes[0] instanceof Rectangle);
try {
    print(new Shape("blob"));
} catch (e) {
    print(e instanceof NoArea, e instanceof Error, String(e), e.shape.sides);
} finally {
    print("done");
}
