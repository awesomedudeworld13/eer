// Largest singular value of an endless matrix, by repeated multiplication: division and addition of doubles.

#include <cmath>
#include <cstdint>
#include <cstdlib>
#include <iostream>
#include <vector>

/** The matrix entry at row i, column j. */
double entry(int i, int j) {
    return 1.0 / ((i + j) * (i + j + 1) / 2 + i + 1);
}

/** out = A * v */
void multiply(const std::vector<double>& v, std::vector<double>& out) {
    int n = static_cast<int>(v.size());
    for (int i = 0; i < n; i++) {
        double sum = 0;
        for (int j = 0; j < n; j++) {
            sum += entry(i, j) * v[j];
        }
        out[i] = sum;
    }
}

/** out = transpose(A) * v */
void multiplyTransposed(const std::vector<double>& v, std::vector<double>& out) {
    int n = static_cast<int>(v.size());
    for (int i = 0; i < n; i++) {
        double sum = 0;
        for (int j = 0; j < n; j++) {
            sum += entry(j, i) * v[j];
        }
        out[i] = sum;
    }
}

int main(int argc, char** argv) {
    int n = argc > 1 ? std::atoi(argv[1]) : 3000;
    std::vector<double> u(n, 1.0);
    std::vector<double> v(n);
    std::vector<double> temp(n);

    for (int round = 0; round < 10; round++) {
        multiply(u, temp);
        multiplyTransposed(temp, v);
        multiply(v, temp);
        multiplyTransposed(temp, u);
    }

    double uv = 0;
    double vv = 0;
    for (int i = 0; i < n; i++) {
        uv += u[i] * v[i];
        vv += v[i] * v[i];
    }
    std::cout << "norm: " << static_cast<std::int64_t>(std::sqrt(uv / vv) * 1e9) << '\n';
}
