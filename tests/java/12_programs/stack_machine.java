// style: top-level
import java.util.*;

enum Op {
    PUSH(1), LOAD(1), STORE(1), JUMP(1), JUMPZ(1), CALL(1), ADD(0), SUB(0), MUL(0), DIV(0), MOD(0), LESS(0), EQUAL(0),
    DUP(0), SWAP(0), DROP(0), PRINT(0), EMIT(0), RETURN(0), HALT(0);

    final int operands;

    Op(int operands) { this.operands = operands; }
}

class MachineError extends RuntimeException {
    MachineError(String message, int at) { super(message + " at " + at); }
}

// Turns text into numbers. A label is a word that ends with a colon and stands for the place of the next instruction.
class Assembler {
    private final Map<String, Integer> labels = new HashMap<>();
    private final Map<String, Integer> variables = new LinkedHashMap<>();
    private final List<Integer> code = new ArrayList<>();
    private final Map<Integer, String> open = new TreeMap<>();

    int[] assemble(String source) {
        for (String line : source.split("\n")) {
            int comment = line.indexOf('#');
            if (comment >= 0) line = line.substring(0, comment);
            for (String word : line.trim().split("\\s+")) if (!word.isEmpty()) add(word);
        }
        for (Map.Entry<Integer, String> e : open.entrySet()) {
            Integer target = labels.get(e.getValue());
            if (target == null) throw new MachineError("unknown label " + e.getValue(), e.getKey());
            code.set(e.getKey(), target);
        }
        int[] result = new int[code.size()];
        for (int i = 0; i < result.length; i++) result[i] = code.get(i);
        return result;
    }

    private Op waiting = null;

    private void add(String word) {
        if (waiting != null) {
            switch (waiting) {
                case PUSH -> code.add(Integer.decode(word));
                case LOAD, STORE -> {
                    variables.putIfAbsent(word, variables.size());
                    code.add(variables.get(word));
                }
                default -> {
                    open.put(code.size(), word);
                    code.add(-1);
                }
            }
            waiting = null;
        } else if (word.endsWith(":")) {
            labels.put(word.substring(0, word.length() - 1), code.size());
        } else {
            Op op;
            try {
                op = Op.valueOf(word.toUpperCase());
            } catch (IllegalArgumentException e) {
                throw new MachineError("unknown instruction " + word, code.size());
            }
            code.add(op.ordinal());
            if (op.operands > 0) waiting = op;
        }
    }
}

class Machine {
    private static final Op[] OPS = Op.values();
    private final int[] code;
    private final int[] stack = new int[64];
    private final int[] memory = new int[16];
    private final int[] calls = new int[32];
    private final StringBuilder output = new StringBuilder();
    private final int[] used = new int[OPS.length];
    private int top = 0;
    private int depth = 0;
    private int steps = 0;

    Machine(int[] code) { this.code = code; }

    private int pop(int at) {
        if (top == 0) throw new MachineError("empty stack", at);
        return stack[--top];
    }

    private void push(int value, int at) {
        if (top == stack.length) throw new MachineError("full stack", at);
        stack[top++] = value;
    }

    void run() {
        int at = 0;
        while (true) {
            if (++steps > 1_000_000) throw new MachineError("too many steps", at);
            int start = at;
            Op op = OPS[code[at++]];
            used[op.ordinal()]++;
            int operand = op.operands > 0 ? code[at++] : 0;
            switch (op) {
                case PUSH -> push(operand, start);
                case LOAD -> push(memory[operand], start);
                case STORE -> memory[operand] = pop(start);
                case JUMP -> at = operand;
                case JUMPZ -> { if (pop(start) == 0) at = operand; }
                case CALL -> {
                    if (depth == calls.length) throw new MachineError("too many calls", start);
                    calls[depth++] = at;
                    at = operand;
                }
                case RETURN -> {
                    if (depth == 0) return;
                    at = calls[--depth];
                }
                case ADD, SUB, MUL, DIV, MOD, LESS, EQUAL -> {
                    int b = pop(start);
                    int a = pop(start);
                    if (b == 0 && (op == Op.DIV || op == Op.MOD)) throw new MachineError("division by zero", start);
                    push(switch (op) {
                        case ADD -> a + b;
                        case SUB -> a - b;
                        case MUL -> a * b;
                        case DIV -> a / b;
                        case MOD -> a % b;
                        case LESS -> a < b ? 1 : 0;
                        case EQUAL -> a == b ? 1 : 0;
                        default -> throw new IllegalStateException();
                    }, start);
                }
                case DUP -> {
                    int a = pop(start);
                    push(a, start);
                    push(a, start);
                }
                case SWAP -> {
                    int b = pop(start);
                    int a = pop(start);
                    push(b, start);
                    push(a, start);
                }
                case DROP -> pop(start);
                case PRINT -> output.append(pop(start)).append(' ');
                case EMIT -> output.append((char) pop(start));
                case HALT -> { return; }
            }
        }
    }

    String output() { return output.toString(); }

    String report() {
        int most = 0;
        for (int i = 1; i < used.length; i++) if (used[i] > used[most]) most = i;
        return steps + " steps, mostly " + OPS[most] + ", " + top + " left";
    }
}

String listing(int[] code) {
    StringBuilder sb = new StringBuilder();
    for (int at = 0; at < code.length; at++) {
        Op op = Op.values()[code[at]];
        sb.append(at).append(':').append(op.name().toLowerCase());
        if (op.operands > 0) sb.append(' ').append(code[++at]);
        sb.append(at < code.length - 1 ? ", " : "");
    }
    return sb.toString();
}

void execute(String title, String source) {
    System.out.print(title + ": ");
    try {
        Machine machine = new Machine(new Assembler().assemble(source));
        try {
            machine.run();
        } catch (MachineError e) {
            System.out.print("[" + e.getMessage() + "] ");
        }
        System.out.println(machine.output().trim() + " (" + machine.report() + ")");
    } catch (MachineError e) {
        System.out.println(e.getMessage());
    }
}

void main() {
    String countdown = """
        push 5
        again: dup print        # shows the number
               push 1 sub dup jumpz end
               jump again
        end:   drop halt
        """;
    System.out.println(listing(new Assembler().assemble(countdown)));
    execute("countdown", countdown);
    execute("factorials", """
        push 1 store n
        next: load n call factorial print
              load n push 1 add store n
              load n push 14 less jumpz done jump next
        done: halt
        factorial: dup push 2 less jumpz more drop push 1 return
        more: dup push 1 sub call factorial mul return
        """);
    execute("primes", """
        push 2 store n
        outer: load n push 50 less jumpz finish
               push 2 store d
        inner: load n load d dup mul less jumpz test load n print jump advance
        test:  load n load d mod jumpz advance load d push 1 add store d jump inner
        advance: load n push 1 add store n jump outer
        finish: halt
        """);
    execute("letters", """
        push 0x41 store c
        go: load c emit load c push 3 add dup store c push 0x5B less jumpz stop jump go
        stop: halt
        """);
    execute("collatz", """
        push 27 store n push 0 store count
        loop: load n push 1 equal jumpz step load count print halt
        step: load count push 1 add store count
              load n push 2 mod jumpz even
              load n push 3 mul push 1 add store n jump loop
        even: load n push 2 div store n jump loop
        """);
    execute("overflow", "push 2147483647 push 1 add print push -7 push 2 div print push -7 push 2 mod print halt");
    execute("swap", "push 1 push 2 swap print print push 9 return");
    execute("empty", "push 1 add");
    execute("full", "again: push 1 jump again");
    execute("zero", "push 8 print push 1 push 0 div");
    execute("endless", "here: jump here");
    execute("recursive", "f: call f");
    execute("typo", "push 1 plus");
    execute("label", "jump nowhere");
}
