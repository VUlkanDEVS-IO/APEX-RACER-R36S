#include "../src/gesture.hpp"
#include <cassert>
#include <chrono>
#include <iostream>
#include <string>
#include <vector>

struct FakeTouch {
    bool down = false;
    int x = 0, y = 0;
    std::vector<std::string> events;
    void press(int px, int py) { assert(!down); down = true; x = px; y = py; events.push_back("down"); }
    void release() { assert(down); down = false; events.push_back("up"); }
    void move(int px, int py) { x = px; y = py; events.push_back("move"); }
};

int main() {
    using G = GestureMachine<FakeTouch>;
    using namespace std::chrono;
    const G::TimePoint t0{};
    FakeTouch touch;
    G gestures(touch, 304, 305, 307, 308, 311, 35, 90, 80);

    // B (304) and A (305) both generate one direct touch.
    gestures.buttonDown(304, t0);
    assert(touch.down && gestures.active());
    gestures.move(639, 479);
    assert(touch.x == 639 && touch.y == 479);
    gestures.update(t0 + milliseconds(34));
    assert(touch.down);
    gestures.update(t0 + milliseconds(35));
    assert(!touch.down && !gestures.active());

    gestures.buttonDown(305, t0 + milliseconds(200));
    assert(touch.down);
    gestures.update(t0 + milliseconds(235));
    assert(!touch.down && !gestures.active());

    // X (307) and Y (308) both generate a double-tap.
    gestures.buttonDown(307, t0 + milliseconds(400));
    assert(touch.down);
    gestures.update(t0 + milliseconds(435));
    assert(!touch.down && gestures.active());
    gestures.update(t0 + milliseconds(524));
    assert(!touch.down);
    gestures.update(t0 + milliseconds(525));
    assert(touch.down);
    gestures.update(t0 + milliseconds(560));
    assert(!touch.down && !gestures.active());

    gestures.buttonDown(308, t0 + milliseconds(700));
    assert(touch.down);
    gestures.update(t0 + milliseconds(735));
    assert(!touch.down && gestures.active());
    gestures.update(t0 + milliseconds(825));
    assert(touch.down);
    gestures.update(t0 + milliseconds(860));
    assert(!touch.down && !gestures.active());

    // R1 holds contact until release and follows the right-stick position.
    gestures.buttonDown(311, t0 + milliseconds(1000));
    assert(touch.down);
    gestures.move(12, 34);
    assert(touch.x == 12 && touch.y == 34 && touch.down);
    gestures.buttonUp(311);
    assert(!touch.down && !gestures.active());

    // Debounce suppresses an immediate repeat of the same physical button.
    gestures.buttonDown(304, t0 + milliseconds(1200));
    assert(touch.down);
    gestures.update(t0 + milliseconds(1235));
    assert(!touch.down);
    gestures.buttonDown(304, t0 + milliseconds(1250));
    assert(!touch.down);
    gestures.buttonDown(304, t0 + milliseconds(1300));
    assert(touch.down);
    gestures.cancel();
    assert(!touch.down && !gestures.active());

    std::cout << "gesture_test: A/B click, X/Y double-tap, R1 hold/drag, debounce and cancel passed\n";
    return 0;
}
