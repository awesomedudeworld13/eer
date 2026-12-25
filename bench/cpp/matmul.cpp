// Multiplies matrices of doubles, stored as vectors of rows, again and again with loops in i-k-j order.

#include <cstddef>
#include <cstdint>
#include <cstdlib>
#include <iostream>
#include <vector>

using Matrix = std::vector<std::vector<double>>;

constexpr int ROUNDS = 500;

Matrix multiply(const Matrix& a, const Matrix& b) {
    std::size_t rows = a.size();
    std::size_t inner = b.size();
    std::size_t columns = b[0].size();
    Matrix result(rows, std::vector<double>(columns));
    for (std::size_t i = 0; i < rows; i++) {
        std::vector<double>& row = result[i];
        for (std::size_t k = 0; k < inner; k++) {
            double factor = a[i][k];
            const std::vector<double>& other = b[k];
            for (std::size_t j = 0; j < columns; j++) {
                row[j] += factor * other[j];
            }
        }
    }
    return result;
}

int main(int argc, char** argv) {
    int n = argc > 1 ? std::atoi(argv[1]) : 200;
    Matrix a(n, std::vector<double>(n));
    Matrix b(n, std::vector<double>(n));
    for (int i = 0; i < n; i++) {
        for (int j = 0; j < n; j++) {
            a[i][j] = (i * 7 + j * 3) % 10;
            // Each row adds up to about 1, so the products neither explode nor vanish.
            b[i][j] = (i * 5 + j * 11) % 10 / (4.5 * n);
        }
    }

    double sum = 0;
    for (int round = 0; round < ROUNDS; round++) {
        a = multiply(a, b);
        for (int i = 0; i < n; i++) {
            sum += a[i][i];
        }
    }
    std::cout << "sum of the diagonals: " << static_cast<std::int64_t>(sum * 1e6) << '\n';
}
