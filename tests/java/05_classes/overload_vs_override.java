// style: top-level
// The overload is chosen by the declared types, the override by the actual type of the receiver.

class A {
    String meet(A other) { return "A meets A"; }

    String scale(int x) { return "A int"; }

    A copy() { return new A(); }

    String name() { return "A"; }
}

class B extends A {
    @Override
    String meet(A other) { return "B meets A"; }

    String meet(B other) { return "B meets B"; }

    String scale(double x) { return "B double"; }

    @Override
    B copy() { return new B(); }

    @Override
    String name() { return "B"; }

    String onlyInB() { return "only in B"; }
}

class C extends B {
    @Override
    String meet(B other) { return "C meets B"; }

    @Override
    String name() { return "C"; }
}

class Point {
    final int x;

    Point(int x) { this.x = x; }

    // An overload, not an override: the parameter is not Object.
    boolean equals(Point other) { return other != null && x == other.x; }
}

class Text {
    String add(Object o) { return "object " + o; }

    String add(String s) { return "string " + s; }

    String add(Integer i) { return "integer " + i; }
}

interface Visitor {
    String visitLeaf(Leaf leaf);

    String visitFork(Fork fork);
}

abstract class Node {
    abstract String accept(Visitor v);
}

class Leaf extends Node {
    final int value;

    Leaf(int value) { this.value = value; }

    @Override
    String accept(Visitor v) { return v.visitLeaf(this); }
}

class Fork extends Node {
    final Node left;
    final Node right;

    Fork(Node left, Node right) {
        this.left = left;
        this.right = right;
    }

    @Override
    String accept(Visitor v) { return v.visitFork(this); }
}

class Printer implements Visitor {
    public String visitLeaf(Leaf leaf) { return "" + leaf.value; }

    public String visitFork(Fork fork) { return "(" + fork.left.accept(this) + " " + fork.right.accept(this) + ")"; }
}

class DoublingPrinter extends Printer {
    @Override
    public String visitLeaf(Leaf leaf) { return super.visitLeaf(leaf) + super.visitLeaf(leaf); }
}

void main() {
    A a = new A();
    B b = new B();
    C c = new C();
    A bAsA = b;
    A cAsA = c;
    B cAsB = c;

    System.out.println("a.meet(a): " + a.meet(a));
    System.out.println("a.meet(b): " + a.meet(b));
    System.out.println("b.meet(a): " + b.meet(a));
    System.out.println("b.meet(b): " + b.meet(b));
    System.out.println("b.meet(bAsA): " + b.meet(bAsA));
    System.out.println("bAsA.meet(a): " + bAsA.meet(a));
    System.out.println("bAsA.meet(b): " + bAsA.meet(b));
    System.out.println("c.meet(a): " + c.meet(a));
    System.out.println("c.meet(b): " + c.meet(b));
    System.out.println("c.meet(c): " + c.meet(c));
    System.out.println("cAsB.meet(c): " + cAsB.meet(c));
    System.out.println("cAsB.meet(cAsA): " + cAsB.meet(cAsA));
    System.out.println("cAsA.meet(c): " + cAsA.meet(c));
    System.out.println("((A) c).meet((B) c): " + ((A) c).meet((B) c));

    // The parent's overloads stay visible in the subclass.
    System.out.println("b.scale(1): " + b.scale(1) + ", b.scale(1.0): " + b.scale(1.0) + ", bAsA.scale(1): " + bAsA.scale(1));
    System.out.println("b.scale('c'): " + b.scale('c') + ", b.scale(1L): " + b.scale(1L));

    // An override may return a more specific type.
    System.out.println(b.copy().onlyInB() + ", " + bAsA.copy().name() + ", " + c.copy().name());

    Point p = new Point(1);
    Point q = new Point(1);
    Object pAsObject = p;
    Object qAsObject = q;
    System.out.println("equals: " + p.equals(q) + " " + p.equals(qAsObject) + " " + pAsObject.equals(q) + " "
        + pAsObject.equals(qAsObject) + " " + pAsObject.equals(p));

    Text t = new Text();
    Object[] values = {"s", 1, 2.0};
    for (Object o : values) System.out.print(t.add(o) + ", ");
    System.out.println(t.add("s") + ", " + t.add(1) + ", " + t.add(2.0) + ", " + t.add((Object) "s"));

    Node tree = new Fork(new Fork(new Leaf(1), new Leaf(2)), new Leaf(3));
    System.out.println(tree.accept(new Printer()) + " " + tree.accept(new DoublingPrinter()));
    A[] all = {a, b, c};
    for (A x : all) for (A y : all) System.out.print(x.meet(y) + (y == c ? "\n" : "; "));
}
