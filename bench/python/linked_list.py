# A hand-written sorted linked list: following references and inserting nodes.

import sys


class Lcg:
    """Random numbers that are the same in every language."""

    def __init__(self, seed):
        self.state = seed

    def next(self, bound):
        """A number from 0 to bound - 1."""
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) & 0xFFFFFFFFFFFFFFFF
        return (self.state >> 33) % bound


class Node:
    __slots__ = ("value", "next")

    def __init__(self, value, next):
        self.value = value
        self.next = next


class SortedList:
    def __init__(self):
        self.head = None

    def insert(self, value):
        if self.head is None or value <= self.head.value:
            self.head = Node(value, self.head)
            return
        node = self.head
        while node.next is not None and node.next.value < value:
            node = node.next
        node.next = Node(value, node.next)

    def remove(self, value):
        """Removes one node with this value, if there is one."""
        if self.head is None:
            return False
        if self.head.value == value:
            self.head = self.head.next
            return True
        node = self.head
        while node.next is not None and node.next.value < value:
            node = node.next
        if node.next is None or node.next.value != value:
            return False
        node.next = node.next.next
        return True

    def reverse(self):
        result = None
        while self.head is not None:
            rest = self.head.next
            self.head.next = result
            result = self.head
            self.head = rest
        self.head = result

    def checksum(self):
        """A number that depends on the order of the list."""
        result = 0
        node = self.head
        while node is not None:
            result = (result * 31 + node.value) % 1_000_000_007
            node = node.next
        return result


def main():
    n = int(sys.argv[1]) if len(sys.argv) > 1 else 20_000
    value_range = 2 * n
    random = Lcg(1)
    numbers = SortedList()
    for _ in range(n):
        numbers.insert(random.next(value_range))
    print(f"sorted: {numbers.checksum()}")

    removed = 0
    for _ in range(n):
        if numbers.remove(random.next(value_range)):
            removed += 1
    numbers.reverse()
    print(f"removed: {removed}")
    print(f"reversed: {numbers.checksum()}")


if __name__ == "__main__":
    main()
