// style: class
// uses: System.exit
// System.exit ends the program at once: no finally block runs any more.
public class ExitInTry {
    static void leave(int depth) {
        try {
            System.out.println("depth " + depth);
            if (depth == 2) System.exit(0);
            leave(depth + 1);
        } finally {
            System.out.println("never: finally " + depth);
        }
    }

    public static void main(String[] args) {
        try {
            System.out.print("no newline yet, ");
            System.out.println("start");
            leave(0);
        } catch (RuntimeException e) {
            System.out.println("never: catch");
        } finally {
            System.out.println("never: finally in main");
        }
        System.out.println("never: end");
    }
}
