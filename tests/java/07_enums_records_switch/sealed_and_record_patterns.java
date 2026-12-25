// style: top-level
// uses: wildcard
import java.util.*;

// A small algebra system: data as records, functions as pattern matches.

sealed interface Expr { }

record Num(int value) implements Expr { }

record Var(String name) implements Expr { }

record Add(Expr left, Expr right) implements Expr { }

record Mul(Expr left, Expr right) implements Expr { }

record Neg(Expr inner) implements Expr { }

int evaluate(Expr e, Map<String, Integer> variables) {
    return switch (e) {
        case Num n -> n.value();
        case Var(String name) -> variables.getOrDefault(name, 0);
        case Add(Expr l, Expr r) -> evaluate(l, variables) + evaluate(r, variables);
        case Mul(var l, var r) -> evaluate(l, variables) * evaluate(r, variables);
        case Neg(Expr inner) -> -evaluate(inner, variables);
    };
}

String show(Expr e) {
    return switch (e) {
        case Num(int v) when v < 0 -> "(" + v + ")";
        case Num(int v) -> "" + v;
        case Var(var name) -> name;
        case Add(var l, Neg(var r)) -> show(l) + " - " + show(r);
        case Add(var l, var r) -> show(l) + " + " + show(r);
        case Mul(Add a, var r) -> "(" + show(a) + ")*" + show(r);
        case Mul(var l, Add a) -> show(l) + "*(" + show(a) + ")";
        case Mul(var l, var r) -> show(l) + "*" + show(r);
        case Neg(var x) -> "-" + show(x);
    };
}

Expr simplify(Expr e) {
    return switch (e) {
        case Add(Num(int a), Num(int b)) -> new Num(a + b);
        case Add(Num(int zero), var x) when zero == 0 -> simplify(x);
        case Add(var x, Num(int zero)) when zero == 0 -> simplify(x);
        case Mul(Num(int a), Num(int b)) -> new Num(a * b);
        case Mul(Num(int a), var x) when a == 0 -> new Num(0);
        case Mul(var x, Num(int a)) when a == 0 -> new Num(0);
        case Mul(Num(int a), var x) when a == 1 -> simplify(x);
        case Mul(var x, Num(int a)) when a == 1 -> simplify(x);
        case Neg(Neg(var x)) -> simplify(x);
        case Neg(Num(int a)) -> new Num(-a);
        case Add(var l, var r) -> again(e, new Add(simplify(l), simplify(r)));
        case Mul(var l, var r) -> again(e, new Mul(simplify(l), simplify(r)));
        case Neg(var x) -> again(e, new Neg(simplify(x)));
        default -> e;
    };
}

Expr again(Expr old, Expr simpler) {
    return old.equals(simpler) ? old : simplify(simpler);
}

Expr derive(Expr e, String by) {
    return switch (e) {
        case Num n -> new Num(0);
        case Var v -> new Num(v.name().equals(by) ? 1 : 0);
        case Add(var l, var r) -> new Add(derive(l, by), derive(r, by));
        case Mul(var l, var r) -> new Add(new Mul(derive(l, by), r), new Mul(l, derive(r, by)));
        case Neg(var x) -> new Neg(derive(x, by));
    };
}

abstract sealed class Vehicle permits Car, Truck, Bike { }

final class Car extends Vehicle {
    final int seats = 5;
}

non-sealed class Truck extends Vehicle {
    int load() { return 1000; }
}

class HeavyTruck extends Truck {
    @Override
    int load() { return super.load() * 10; }
}

final class Bike extends Vehicle { }

int capacity(Vehicle v) {
    return switch (v) {
        case Car c -> c.seats * 80;
        case Truck t -> t.load();
        case Bike b -> 90;
    };
}

record Point(int x, int y) { }

record Line(Point from, Point to) { }

record Pair<A, B>(A first, B second) { }

String locate(Object o) {
    if (o instanceof Point(int x, int y) && x == y) return "diagonal " + x;
    if (o instanceof Line(Point(var x1, var y1), Point(var x2, var y2))) return "line " + (x2 - x1) + " " + (y2 - y1);
    if (!(o instanceof Point(int a, int b))) return "nowhere";
    return "point " + (a + b);
}

String pairs(Pair<Object, Object> p) {
    return switch (p) {
        case Pair<Object, Object>(String s, Integer i) -> s.repeat(i);
        case Pair<Object, Object>(Integer i, Integer j) when i > j -> "falling";
        case Pair<Object, Object>(Integer i, Integer j) -> "rising by " + (j - i);
        case Pair<Object, Object>(Pair<?, ?>(var a, var b), var c) -> a + "|" + b + "|" + c;
        case Pair<Object, Object>(var a, var b) -> "other " + a + " " + b;
    };
}

void main() {
    Expr x = new Var("x");
    Expr e = new Add(new Mul(new Num(3), new Mul(x, x)), new Add(new Mul(new Num(2), x), new Neg(new Num(5))));
    Map<String, Integer> variables = new HashMap<>();
    variables.put("x", 4);
    System.out.println(show(e) + " = " + evaluate(e, variables));
    System.out.println(show(simplify(e)));
    Expr d = derive(e, "x");
    System.out.println(show(d));
    System.out.println(show(simplify(d)) + " = " + evaluate(d, variables) + " = " + evaluate(simplify(d), variables));
    System.out.println(show(simplify(new Neg(new Neg(new Mul(new Add(x, new Num(0)), new Num(1)))))));
    System.out.println(simplify(new Mul(new Add(new Num(2), new Num(3)), new Neg(new Num(4)))));
    System.out.println(new Mul(new Num(1), new Var("y")) + " " + show(new Mul(x, new Add(x, new Num(-1)))));

    Vehicle[] vehicles = {new Car(), new Truck(), new HeavyTruck(), new Bike()};
    for (Vehicle v : vehicles) System.out.print(capacity(v) + " ");
    System.out.println();

    Object[] things = {new Point(3, 3), new Point(3, 4), new Line(new Point(1, 2), new Point(5, 0)), "text", null};
    for (Object o : things) System.out.print(locate(o) + ", ");
    System.out.println();

    System.out.println(pairs(new Pair<>("ab", 3)));
    System.out.println(pairs(new Pair<>(5, 3)) + ", " + pairs(new Pair<>(3, 5)));
    System.out.println(pairs(new Pair<>(new Pair<>(1, 'c'), null)));
    System.out.println(pairs(new Pair<>(null, 2.5)));
}
