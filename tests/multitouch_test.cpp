#include "../src/multitouch.hpp"
#include <cassert>
#include <iostream>
#include <string>
#include <vector>

struct FakeSink {
    std::vector<std::string> events;
    void contactDown(int slot, int x, int y) {
        events.push_back("down:" + std::to_string(slot) + ":" +
                         std::to_string(x) + ":" + std::to_string(y));
    }
    void contactMove(int slot, int x, int y) {
        events.push_back("move:" + std::to_string(slot) + ":" +
                         std::to_string(x) + ":" + std::to_string(y));
    }
    void contactUp(int slot) { events.push_back("up:" + std::to_string(slot)); }
};

int main() {
    FakeSink sink;
    {
        MultiTouchTracker<FakeSink> touch(sink);
        assert(touch.activeCount() == 0);
        touch.press(100, 200);
        assert(touch.active(0) && touch.activeCount() == 1);
        touch.press(300, 400);
        assert(touch.activeCount() == 1);

        touch.pressSecondary(500, 420);
        assert(touch.active(0) && touch.active(1) && touch.activeCount() == 2);
        touch.move(120, 210);
        touch.moveSecondary(510, 430);
        touch.releaseSecondary();
        assert(touch.active(0) && !touch.active(1) && touch.activeCount() == 1);

        touch.pressSecondary(520, 440);
        touch.release();
        assert(!touch.active(0) && touch.active(1) && touch.activeCount() == 1);
        touch.releaseAll();
        assert(touch.activeCount() == 0);
        touch.releaseAll();
    }
    assert(sink.events.size() == 8);
    assert(sink.events[0] == "down:0:100:200");
    assert(sink.events[1] == "down:1:500:420");
    assert(sink.events[2] == "move:0:120:210");
    assert(sink.events[3] == "move:1:510:430");
    assert(sink.events[4] == "up:1");
    assert(sink.events[5] == "down:1:520:440");
    assert(sink.events[6] == "up:0");
    assert(sink.events[7] == "up:1");
    std::cout << "multitouch_test: independent slots/lifetimes/release-all passed\n";
    return 0;
}
