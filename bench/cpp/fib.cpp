// Naive recursion: the cost of a function call.

#include <cstdlib>
#include <iostream>

int fib(int n) {
    if (n < 2) {
        return n;
    }
    return fib(n - 1) + fib(n - 2);
}

int main(int argc, char** argv) {
    int n = argc > 1 ? std::atoi(argv[1]) : 42;
    std::cout << "fib(" << n << ") = " << fib(n) << '\n';
}
