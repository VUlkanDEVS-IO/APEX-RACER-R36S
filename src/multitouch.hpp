#pragma once

// Two independent Type-B multitouch contacts. The sink owns the platform
// event protocol; this tracker owns contact lifetimes and rejects duplicates.
template<class Sink>
class MultiTouchTracker {
    Sink& sink_;
    bool down_[2]{};
public:
    explicit MultiTouchTracker(Sink& sink) : sink_(sink) {}
    ~MultiTouchTracker() { releaseAll(); }

    MultiTouchTracker(const MultiTouchTracker&) = delete;
    MultiTouchTracker& operator=(const MultiTouchTracker&) = delete;

    void press(int x, int y) { pressContact(0, x, y); }
    void move(int x, int y) { moveContact(0, x, y); }
    void release() { releaseContact(0); }

    void pressSecondary(int x, int y) { pressContact(1, x, y); }
    void moveSecondary(int x, int y) { moveContact(1, x, y); }
    void releaseSecondary() { releaseContact(1); }

    void pressContact(int slot, int x, int y) {
        if (slot < 0 || slot > 1 || down_[slot]) return;
        sink_.contactDown(slot, x, y);
        down_[slot] = true;
    }
    void moveContact(int slot, int x, int y) {
        if (slot < 0 || slot > 1 || !down_[slot]) return;
        sink_.contactMove(slot, x, y);
    }
    void releaseContact(int slot) {
        if (slot < 0 || slot > 1 || !down_[slot]) return;
        sink_.contactUp(slot);
        down_[slot] = false;
    }
    void releaseAll() {
        releaseContact(1);
        releaseContact(0);
    }
    bool active(int slot) const {
        return slot >= 0 && slot <= 1 && down_[slot];
    }
    int activeCount() const {
        return static_cast<int>(down_[0]) + static_cast<int>(down_[1]);
    }
};
