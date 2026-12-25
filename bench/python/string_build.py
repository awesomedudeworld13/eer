# Builds a long text from many pieces, then finds fields in it, cuts them out and hashes them.

import sys


class Lcg:
    """Random numbers that are the same in every language."""

    def __init__(self, seed):
        self.state = seed

    def next(self, bound):
        """A number from 0 to bound - 1."""
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) & 0xFFFFFFFFFFFFFFFF
        return (self.state >> 33) % bound


def to_int32(number):
    """Wraps a number the way Java's int does."""
    number &= 0xFFFFFFFF
    return number - 0x100000000 if number >= 0x80000000 else number


def hash_code(text):
    """The hash that Java's String.hashCode gives."""
    result = 0
    for letter in text:
        result = to_int32(result * 31 + ord(letter))
    return result


class Report:
    """Totals over all lines of some logs."""

    def __init__(self):
        self.length = 0
        self.searches = 0
        self.time = 0
        self.hash = 0

    def read(self, log):
        self.length += len(log)
        start = 0
        while start < len(log):
            user = log.find("user=", start) + 5
            action = log.find("action=", user) + 7
            end = log.find("\n", action)
            if log.startswith("search", action):
                self.searches += 1
            self.time += int(log[log.find("=", action) + 1:end])
            self.hash = to_int32(self.hash * 31 + hash_code(log[user:user + 4]))
            start = end + 1


ACTIONS = ["login", "logout", "search", "checkout", "view"]


def build_log(random, lines):
    """A log with lines such as "id=17 user=kqzd action=search time=731"."""
    log = []
    for i in range(lines):
        user = "".join([chr(ord("a") + random.next(26)) for _ in range(4)])
        action = ACTIONS[random.next(len(ACTIONS))]
        log.append(f"id={i} user={user} action={action} time={random.next(1000)}\n")
    return "".join(log)


def main():
    rounds = int(sys.argv[1]) if len(sys.argv) > 1 else 6000
    random = Lcg(1)
    report = Report()
    for _ in range(rounds):
        report.read(build_log(random, 1000))
    print(f"length: {report.length}")
    print(f"searches: {report.searches}, time: {report.time}")
    print(f"hash: {report.hash}")


if __name__ == "__main__":
    main()
