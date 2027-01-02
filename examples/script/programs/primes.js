// Work for the interpreter: prime numbers, sorting, and the longest way down to 1.
const n = 200000, isPrime = new Array(n + 1).fill(true);
let count = 0;
for (let i = 2; i <= n; i++) {
    if (!isPrime[i]) continue;
    count++;
    for (let j = i * i; j <= n; j += i) isPrime[j] = false;
}
print(count, "primes up to", n);

let seed = 7;
const next = () => seed = (seed * 1103515245 + 12345) % 2147483648;
const numbers = Array.from({ length: 20000 }, next);
function quick(a, from = 0, to = a.length - 1) {
    if (from >= to) return a;
    const middle = a[(from + to) >> 1];
    let i = from, j = to;
    while (i <= j) {
        while (a[i] < middle) i++;
        while (a[j] > middle) j--;
        if (i <= j) {
            [a[i], a[j]] = [a[j], a[i]];
            i++;
            j--;
        }
    }
    quick(a, from, j);
    return quick(a, i, to);
}
const copy = [...numbers].sort((a, b) => a - b);
print(quick(numbers).every((x, i) => x === copy[i]), numbers[0], numbers.at(-1));

let best = [0, 0];
for (let start = 1; start < 30000; start++) {
    let steps = 0, x = start;
    while (x !== 1) {
        x = x % 2 === 0 ? x / 2 : 3 * x + 1;
        steps++;
    }
    if (steps > best[1]) best = [start, steps];
}
print("from", best[0], "it takes", best[1], "steps");
