// style: top-level
// `continue` in a do loop goes to the condition, not to the top of the body.

int countDigits(int n) {
    int digits = 0;
    do {
        digits++;
        n /= 10;
    } while (n != 0);
    return digits;
}

String binary(int n) {
    String result = "";
    do {
        result = n % 2 + result;
        n /= 2;
    } while (n > 0);
    return result;
}

int collatz(long n) {
    int steps = 0;
    do {
        if (n == 1) return steps;
        n = n % 2 == 0 ? n / 2 : 3 * n + 1;
    } while (++steps < 1000);
    return -1;
}

void main() {
    int i = 10;
    do {
        System.out.println("runs once, i = " + i);
    } while (i < 5);

    i = 0;
    do {
        i++;
        if (i == 2 || i == 4) continue;
        System.out.print(i + " ");
    } while (i < 5);
    System.out.println("end " + i);

    // The condition is false, so this continue ends the loop.
    i = 0;
    do {
        i++;
        if (i == 1) continue;
        System.out.println("never");
    } while (i > 1);
    System.out.println("left with " + i);

    // The condition has a side effect that every continue triggers.
    i = 0;
    int skipped = 0;
    do {
        if (i % 3 != 0) {
            skipped++;
            continue;
        }
        System.out.print(i + " ");
    } while (i++ < 10);
    System.out.println("skipped " + skipped + ", i = " + i);

    do i -= 4; while (i > 0);
    System.out.println("no braces, i = " + i);

    // Used as a block that can be left early.
    for (int n = -1; n <= 1; n++) {
        do {
            if (n < 0) break;
            System.out.print("not negative ");
            if (n == 0) break;
            System.out.print("positive ");
        } while (false);
        System.out.println(n);
    }

    int a = 0;
    int total = 0;
    do {
        int b = 0;
        do {
            if (b == 1) continue;
            total += a * 10 + b;
        } while (++b < 3);
        a++;
    } while (a < 3);
    System.out.println("nested total " + total);

    // A variable of the body is new in every round.
    int rounds = 0;
    do {
        int fresh = 1;
        fresh += rounds;
        System.out.print(fresh + " ");
    } while (++rounds < 4);
    System.out.println();

    // do, while and for inside each other.
    int x = 0;
    do {
        while (x % 5 != 0) {
            System.out.print("w" + x + " ");
            x++;
        }
        for (int k = 0; k < 2; k++) {
            if (k == 1) continue;
            System.out.print("f" + x + " ");
        }
        x += 3;
    } while (x < 15);
    System.out.println("x = " + x);

    System.out.println("digits " + countDigits(0) + " " + countDigits(7) + " " + countDigits(-12345)
        + " " + countDigits(2147483647));
    System.out.println("binary " + binary(0) + " " + binary(1) + " " + binary(10) + " " + binary(255));
    System.out.println("collatz " + collatz(1) + " " + collatz(6) + " " + collatz(27) + " " + collatz(97));

    int seed = 7;
    int throwsNeeded = 0;
    int dice;
    do {
        seed = (seed * 25173 + 13849) % 65536;
        dice = seed % 6 + 1;
        throwsNeeded++;
        System.out.print(dice + " ");
    } while (dice != 6);
    System.out.println("six after " + throwsNeeded);
}
