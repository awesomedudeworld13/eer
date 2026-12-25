// The Sun and the four giant planets pulling on each other: double arithmetic on object fields.

#include <array>
#include <cmath>
#include <cstddef>
#include <cstdint>
#include <cstdlib>
#include <iostream>
#include <numbers>

struct Body {
    double x, y, z;
    double vx, vy, vz;
    double mass;
};

constexpr double SOLAR_MASS = 4 * std::numbers::pi * std::numbers::pi;
constexpr double DAYS_PER_YEAR = 365.24;

class SolarSystem {
public:
    SolarSystem() {
        // Give the Sun the opposite momentum of the planets, so that the system stays in place.
        double px = 0;
        double py = 0;
        double pz = 0;
        for (const Body& body : bodies_) {
            px += body.vx * body.mass;
            py += body.vy * body.mass;
            pz += body.vz * body.mass;
        }
        Body& sun = bodies_[0];
        sun.vx = -px / SOLAR_MASS;
        sun.vy = -py / SOLAR_MASS;
        sun.vz = -pz / SOLAR_MASS;
    }

    void advance(double dt) {
        for (std::size_t i = 0; i < bodies_.size(); i++) {
            Body& a = bodies_[i];
            for (std::size_t j = i + 1; j < bodies_.size(); j++) {
                Body& b = bodies_[j];
                double dx = a.x - b.x;
                double dy = a.y - b.y;
                double dz = a.z - b.z;
                double squared = dx * dx + dy * dy + dz * dz;
                double magnitude = dt / (squared * std::sqrt(squared));

                a.vx -= dx * b.mass * magnitude;
                a.vy -= dy * b.mass * magnitude;
                a.vz -= dz * b.mass * magnitude;
                b.vx += dx * a.mass * magnitude;
                b.vy += dy * a.mass * magnitude;
                b.vz += dz * a.mass * magnitude;
            }
        }
        for (Body& body : bodies_) {
            body.x += dt * body.vx;
            body.y += dt * body.vy;
            body.z += dt * body.vz;
        }
    }

    double energy() const {
        double energy = 0;
        for (std::size_t i = 0; i < bodies_.size(); i++) {
            const Body& a = bodies_[i];
            energy += 0.5 * a.mass * (a.vx * a.vx + a.vy * a.vy + a.vz * a.vz);
            for (std::size_t j = i + 1; j < bodies_.size(); j++) {
                const Body& b = bodies_[j];
                double dx = a.x - b.x;
                double dy = a.y - b.y;
                double dz = a.z - b.z;
                energy -= a.mass * b.mass / std::sqrt(dx * dx + dy * dy + dz * dz);
            }
        }
        return energy;
    }

private:
    std::array<Body, 5> bodies_ = {{
        // Sun
        {0, 0, 0, 0, 0, 0, SOLAR_MASS},
        // Jupiter
        {4.84143144246472090e+00,
         -1.16032004402742839e+00,
         -1.03622044471123109e-01,
         1.66007664274403694e-03 * DAYS_PER_YEAR,
         7.69901118419740425e-03 * DAYS_PER_YEAR,
         -6.90460016972063023e-05 * DAYS_PER_YEAR,
         9.54791938424326609e-04 * SOLAR_MASS},
        // Saturn
        {8.34336671824457987e+00,
         4.12479856412430479e+00,
         -4.03523417114321381e-01,
         -2.76742510726862411e-03 * DAYS_PER_YEAR,
         4.99852801234917238e-03 * DAYS_PER_YEAR,
         2.30417297573763929e-05 * DAYS_PER_YEAR,
         2.85885980666130812e-04 * SOLAR_MASS},
        // Uranus
        {1.28943695621391310e+01,
         -1.51111514016986312e+01,
         -2.23307578892655734e-01,
         2.96460137564761618e-03 * DAYS_PER_YEAR,
         2.37847173959480950e-03 * DAYS_PER_YEAR,
         -2.96589568540237556e-05 * DAYS_PER_YEAR,
         4.36624404335156298e-05 * SOLAR_MASS},
        // Neptune
        {1.53796971148509165e+01,
         -2.59193146099879641e+01,
         1.79258772950371181e-01,
         2.68067772490389322e-03 * DAYS_PER_YEAR,
         1.62824170038242295e-03 * DAYS_PER_YEAR,
         -9.51592254519715870e-05 * DAYS_PER_YEAR,
         5.15138902046611451e-05 * SOLAR_MASS},
    }};
};

int main(int argc, char** argv) {
    int steps = argc > 1 ? std::atoi(argv[1]) : 20'000'000;
    SolarSystem system;
    std::cout << "energy before: " << static_cast<std::int64_t>(system.energy() * 1e9) << '\n';
    for (int i = 0; i < steps; i++) {
        system.advance(0.01);
    }
    std::cout << "energy after: " << static_cast<std::int64_t>(system.energy() * 1e9) << '\n';
}
