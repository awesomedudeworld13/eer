// style: top-level
import java.util.*;

boolean balanced(String s) {
    Stack<Character> stack = new Stack<>();
    String open = "([{";
    String close = ")]}";
    for (char c : s.toCharArray()) {
        if (open.indexOf(c) >= 0) {
            stack.push(c);
        } else if (close.indexOf(c) >= 0) {
            if (stack.isEmpty() || open.indexOf(stack.pop()) != close.indexOf(c)) return false;
        }
    }
    return stack.empty();
}

String toBinary(int n) {
    Stack<Integer> digits = new Stack<>();
    do {
        digits.push(n % 2);
        n /= 2;
    } while (n > 0);
    StringBuilder sb = new StringBuilder();
    while (!digits.isEmpty()) sb.append(digits.pop());
    return sb.toString();
}

int[] nextGreater(int[] a) {
    int[] result = new int[a.length];
    Stack<Integer> waiting = new Stack<>();
    for (int i = 0; i < a.length; i++) {
        result[i] = -1;
        while (!waiting.isEmpty() && a[waiting.peek()] < a[i]) result[waiting.pop()] = a[i];
        waiting.push(i);
    }
    return result;
}

String toPostfix(String infix) {
    StringBuilder out = new StringBuilder();
    Stack<Character> operators = new Stack<>();
    for (char c : infix.toCharArray()) {
        if (Character.isLetterOrDigit(c)) {
            out.append(c);
        } else if (c == '(') {
            operators.push(c);
        } else if (c == ')') {
            while (operators.peek() != '(') out.append(operators.pop());
            operators.pop();
        } else {
            while (!operators.isEmpty() && rank(operators.peek()) >= rank(c)) out.append(operators.pop());
            operators.push(c);
        }
    }
    while (!operators.isEmpty()) out.append(operators.pop());
    return out.toString();
}

int rank(char c) {
    return c == '+' || c == '-' ? 1 : c == '*' || c == '/' ? 2 : 0;
}

void main() {
    Stack<String> stack = new Stack<>();
    System.out.println(stack + " " + stack.empty() + " " + stack.isEmpty() + " " + stack.size());
    System.out.println(stack.push("a") + stack.push("b") + stack.push("c") + " " + stack);
    // The top is at the end. search counts from the top and starts with 1.
    System.out.println(stack.peek() + " " + stack.search("c") + " " + stack.search("a") + " " + stack.search("x") + " "
        + stack.get(0));
    System.out.println(stack.pop() + " " + stack + " " + stack.peek() + " " + stack.size());
    for (String s : stack) System.out.print(s + " ");
    stack.add("d");
    stack.add(0, "z");
    System.out.println(stack + " " + stack.contains("b") + " " + stack.indexOf("b") + " " + stack.firstElement()
        + stack.lastElement());
    stack.clear();
    try {
        stack.pop();
    } catch (EmptyStackException e) {
        System.out.println("empty " + e.getMessage());
    }
    try {
        stack.peek();
    } catch (RuntimeException e) {
        System.out.println(e instanceof EmptyStackException);
    }

    System.out.println(balanced("{[()]}()") + " " + balanced("{[(])}") + " " + balanced("(") + " " + balanced(")"));
    System.out.println(toBinary(10) + " " + toBinary(0) + " " + toBinary(255) + " " + toBinary(1 << 20).length());
    System.out.println(Arrays.toString(nextGreater(new int[] {2, 1, 2, 4, 3, 9, 1})));
    System.out.println(toPostfix("a+b*c") + " " + toPostfix("(a+b)*c") + " " + toPostfix("a-b-c") + " "
        + toPostfix("a*(b+c)/(d-e)"));

    // Going through a tree without recursion
    int[][] children = {{1, 2}, {3, 4}, {5}, {}, {6}, {}, {}};
    Stack<Integer> todo = new Stack<>();
    todo.push(0);
    StringBuilder order = new StringBuilder();
    while (!todo.isEmpty()) {
        int node = todo.pop();
        order.append(node).append(' ');
        for (int i = children[node].length - 1; i >= 0; i--) todo.push(children[node][i]);
    }
    System.out.println(order.toString().trim());

    // Towers of Hanoi with three stacks
    List<Stack<Integer>> towers = new ArrayList<>();
    for (int i = 0; i < 3; i++) towers.add(new Stack<>());
    for (int disk = 4; disk > 0; disk--) towers.get(0).push(disk);
    int moves = 0;
    while (towers.get(1).size() < 4) {
        int a = moves % 3 == 2 ? 1 : 0;
        int b = moves % 3 == 1 ? 1 : 2;
        Stack<Integer> x = towers.get(a);
        Stack<Integer> y = towers.get(b);
        boolean forward = y.isEmpty() || !x.isEmpty() && x.peek() < y.peek();
        if (forward) y.push(x.pop());
        else x.push(y.pop());
        moves++;
    }
    System.out.println(towers + " after " + moves);
}
