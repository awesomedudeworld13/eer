// A hand-written sorted linked list: following pointers and inserting nodes.

/** Random numbers that are the same in every language. */
class Lcg {
    private long state;

    Lcg(long seed) {
        state = seed;
    }

    /** A number from 0 to bound - 1. */
    int next(int bound) {
        state = state * 6364136223846793005L + 1442695040888963407L;
        return (int) (state >>> 33) % bound;
    }
}

class Node {
    final int value;
    Node next;

    Node(int value, Node next) {
        this.value = value;
        this.next = next;
    }
}

class SortedList {
    private Node head;

    void insert(int value) {
        if (head == null || value <= head.value) {
            head = new Node(value, head);
            return;
        }
        Node node = head;
        while (node.next != null && node.next.value < value) {
            node = node.next;
        }
        node.next = new Node(value, node.next);
    }

    /** Removes one node with this value, if there is one. */
    boolean remove(int value) {
        if (head == null) {
            return false;
        }
        if (head.value == value) {
            head = head.next;
            return true;
        }
        Node node = head;
        while (node.next != null && node.next.value < value) {
            node = node.next;
        }
        if (node.next == null || node.next.value != value) {
            return false;
        }
        node.next = node.next.next;
        return true;
    }

    void reverse() {
        Node reversed = null;
        while (head != null) {
            Node next = head.next;
            head.next = reversed;
            reversed = head;
            head = next;
        }
        head = reversed;
    }

    /** A number that depends on the order of the list. */
    long checksum() {
        long checksum = 0;
        for (Node node = head; node != null; node = node.next) {
            checksum = (checksum * 31 + node.value) % 1_000_000_007;
        }
        return checksum;
    }
}

class Main {
    public static void main(String[] args) {
        int n = args.length > 0 ? Integer.parseInt(args[0]) : 20_000;
        int range = 2 * n;
        Lcg random = new Lcg(1);
        SortedList list = new SortedList();
        for (int i = 0; i < n; i++) {
            list.insert(random.next(range));
        }
        System.out.println("sorted: " + list.checksum());

        int removed = 0;
        for (int i = 0; i < n; i++) {
            if (list.remove(random.next(range))) {
                removed++;
            }
        }
        list.reverse();
        System.out.println("removed: " + removed);
        System.out.println("reversed: " + list.checksum());
    }
}
