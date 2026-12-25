// style: top-level
// Variables hold references: copying one does not copy the object.

class Cell {
    int value;
    Cell next;

    Cell(int value) { this.value = value; }

    Cell add(int by) {
        value += by;
        return this;
    }
}

class Person {
    String name;
    Person friend;

    Person(String name) { this.name = name; }
}

void change(Cell c) {
    c.value = 100;
    c = new Cell(200);
    c.value = 300;
}

void swap(Cell a, Cell b) {
    Cell t = a;
    a = b;
    b = t;
}

void swapValues(Cell a, Cell b) {
    int t = a.value;
    a.value = b.value;
    b.value = t;
}

Cell larger(Cell a, Cell b) {
    return a.value >= b.value ? a : b;
}

int count(Cell first) {
    int n = 0;
    for (Cell c = first; c != null; c = c.next) n++;
    return n;
}

boolean isCircular(Cell first) {
    Cell slow = first;
    Cell fast = first;
    while (fast != null && fast.next != null) {
        slow = slow.next;
        fast = fast.next.next;
        if (slow == fast) return true;
    }
    return false;
}

void rename(String s, StringBuilder sb) {
    s = s + "!";
    sb.append("!");
}

void main() {
    Cell a = new Cell(1);
    Cell b = a;
    b.value = 2;
    System.out.println(a.value + " " + (a == b) + " " + (a != b));
    b = new Cell(2);
    System.out.println(a.value + " " + b.value + " " + (a == b));

    change(a);
    System.out.println("changed " + a.value);
    swap(a, b);
    System.out.println("not swapped " + a.value + " " + b.value);
    swapValues(a, b);
    System.out.println("swapped " + a.value + " " + b.value);
    larger(a, b).value++;
    System.out.println("larger grew " + a.value + " " + b.value);
    System.out.println("chained " + a.add(1).add(2).value + " " + (a.add(0) == a));

    Cell none = null;
    System.out.println("null " + (none == null) + " " + (a != null) + " " + count(none));
    try {
        none.value = 1;
    } catch (NullPointerException e) {
        System.out.println("no object to write to");
    }

    Cell first = null;
    for (int i = 3; i > 0; i--) {
        Cell c = new Cell(i * 10);
        c.next = first;
        first = c;
    }
    System.out.println("chain " + first.value + " " + first.next.value + " " + first.next.next.value + ", count " + count(first));
    System.out.println("circular " + isCircular(first));
    first.next.next.next = first;
    System.out.println("circular " + isCircular(first));
    int steps = 0;
    Cell at = first;
    while (steps < 7) {
        at = at.next;
        steps++;
    }
    System.out.println("after seven steps " + at.value);

    Person ann = new Person("Ann");
    Person bob = new Person("Bob");
    ann.friend = bob;
    bob.friend = ann;
    ann.friend.friend.name = "Anna";
    System.out.println(ann.name + " " + bob.friend.name + " " + (ann.friend.friend == ann));

    String s = "text";
    StringBuilder sb = new StringBuilder("text");
    rename(s, sb);
    System.out.println(s + " " + sb);

    Cell[] cells = {a, b, a};
    cells[0].value = -5;
    System.out.println(cells[2].value + " " + a.value + " " + (cells[0] == cells[2]));
    cells[0] = null;
    System.out.println("the object lives on " + a.value);

    // Many short-lived objects, a few of which stay reachable.
    Cell kept = null;
    long total = 0;
    for (int i = 0; i < 300000; i++) {
        Cell c = new Cell(i);
        total += c.value;
        if (i % 50000 == 0) {
            c.next = kept;
            kept = c;
        }
    }
    System.out.print("total " + total + ", kept");
    for (Cell c = kept; c != null; c = c.next) System.out.print(" " + c.value);
    System.out.println();
}
