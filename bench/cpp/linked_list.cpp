// A hand-written sorted linked list: following pointers and inserting nodes.

#include <cstdint>
#include <cstdlib>
#include <iostream>

/** Random numbers that are the same in every language. */
class Lcg {
public:
    explicit Lcg(std::uint64_t seed) : state_(seed) {}

    /** A number from 0 to bound - 1. */
    int next(int bound) {
        state_ = state_ * 6364136223846793005u + 1442695040888963407u;
        return static_cast<int>(state_ >> 33) % bound;
    }

private:
    std::uint64_t state_;
};

struct Node {
    int value;
    Node* next;
};

class SortedList {
public:
    SortedList() = default;
    SortedList(const SortedList&) = delete;
    SortedList& operator=(const SortedList&) = delete;

    ~SortedList() {
        while (head_ != nullptr) {
            Node* next = head_->next;
            delete head_;
            head_ = next;
        }
    }

    void insert(int value) {
        if (head_ == nullptr || value <= head_->value) {
            head_ = new Node{value, head_};
            return;
        }
        Node* node = head_;
        while (node->next != nullptr && node->next->value < value) {
            node = node->next;
        }
        node->next = new Node{value, node->next};
    }

    /** Removes one node with this value, if there is one. */
    bool remove(int value) {
        if (head_ == nullptr) {
            return false;
        }
        if (head_->value == value) {
            Node* removed = head_;
            head_ = head_->next;
            delete removed;
            return true;
        }
        Node* node = head_;
        while (node->next != nullptr && node->next->value < value) {
            node = node->next;
        }
        if (node->next == nullptr || node->next->value != value) {
            return false;
        }
        Node* removed = node->next;
        node->next = removed->next;
        delete removed;
        return true;
    }

    void reverse() {
        Node* reversed = nullptr;
        while (head_ != nullptr) {
            Node* next = head_->next;
            head_->next = reversed;
            reversed = head_;
            head_ = next;
        }
        head_ = reversed;
    }

    /** A number that depends on the order of the list. */
    std::int64_t checksum() const {
        std::int64_t checksum = 0;
        for (const Node* node = head_; node != nullptr; node = node->next) {
            checksum = (checksum * 31 + node->value) % 1'000'000'007;
        }
        return checksum;
    }

private:
    Node* head_ = nullptr;
};

int main(int argc, char** argv) {
    int n = argc > 1 ? std::atoi(argv[1]) : 20'000;
    int range = 2 * n;
    Lcg random(1);
    SortedList list;
    for (int i = 0; i < n; i++) {
        list.insert(random.next(range));
    }
    std::cout << "sorted: " << list.checksum() << '\n';

    int removed = 0;
    for (int i = 0; i < n; i++) {
        if (list.remove(random.next(range))) {
            removed++;
        }
    }
    list.reverse();
    std::cout << "removed: " << removed << '\n';
    std::cout << "reversed: " << list.checksum() << '\n';
}
