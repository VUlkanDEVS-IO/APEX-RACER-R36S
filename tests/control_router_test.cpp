#include "../src/control_router.hpp"
#include <cassert>
#include <iostream>
#include <string>
#include <vector>

struct FakeSink {
    bool down[2]{};
    int x[2]{}, y[2]{};
    std::vector<std::string> events;

    void contactDown(int slot, int px, int py) {
        assert(slot >= 0 && slot < 2 && !down[slot]);
        down[slot] = true; x[slot] = px; y[slot] = py;
        events.push_back("down:" + std::to_string(slot));
    }
    void contactMove(int slot, int px, int py) {
        assert(slot >= 0 && slot < 2 && down[slot]);
        x[slot] = px; y[slot] = py;
        events.push_back("move:" + std::to_string(slot));
    }
    void contactUp(int slot) {
        assert(slot >= 0 && slot < 2 && down[slot]);
        down[slot] = false;
        events.push_back("up:" + std::to_string(slot));
    }
};

int main() {
    using Touch = MultiTouchTracker<FakeSink>;
    using Gestures = GestureMachine<Touch>;
    using Router = TouchControlRouter<Touch, Gestures>;
    using namespace std::chrono;

    const Gestures::TimePoint t0{};
    FakeSink sink;
    Touch touch(sink);
    Gestures gestures(touch, 304, 305, 307, 308, 311, 35, 90, 80);
    Router router(touch, gestures, 317, 640, 480, 480, 400,
                  140, 0, SecondaryMotion::MirrorPointer);

    router.setPointer(320, 240);
    router.buttonDown(317, t0);
    assert(touch.active(1) && touch.activeCount() == 1);
    assert(sink.x[1] == 460 && sink.y[1] == 240);

    // Secondary + R1 is a two-finger hold/drag. The loader cursor remains
    // the only visible cursor; the bridge emits contacts, not mouse movement.
    router.buttonDown(311, t0 + milliseconds(1));
    assert(touch.active(0) && touch.active(1) && touch.activeCount() == 2);
    router.setPointer(340, 250);
    assert(sink.x[0] == 340 && sink.y[0] == 250);
    assert(sink.x[1] == 440 && sink.y[1] == 230);

    router.buttonUp(311);
    assert(!touch.active(0) && touch.active(1) && touch.activeCount() == 1);
    router.buttonUp(317);
    assert(touch.activeCount() == 0);

    // Secondary + B/A produces a two-finger tap, then releases only slot 0.
    router.setPointer(200, 200);
    router.buttonDown(317, t0 + milliseconds(200));
    router.buttonDown(304, t0 + milliseconds(210));
    assert(touch.activeCount() == 2);
    router.update(t0 + milliseconds(245));
    assert(!touch.active(0) && touch.active(1) && touch.activeCount() == 1);
    router.buttonUp(317);
    assert(touch.activeCount() == 0);

    // Secondary + X/Y preserves the second finger through both taps.
    router.buttonDown(317, t0 + milliseconds(400));
    router.buttonDown(307, t0 + milliseconds(401));
    router.update(t0 + milliseconds(436));
    assert(!touch.active(0) && touch.active(1));
    router.update(t0 + milliseconds(526));
    assert(touch.active(0) && touch.active(1));
    router.update(t0 + milliseconds(561));
    assert(!touch.active(0) && touch.active(1));
    router.buttonUp(317);
    assert(touch.activeCount() == 0);

    // Cancel releases both fingers even if the caller exits mid-gesture.
    router.buttonDown(317, t0 + milliseconds(700));
    router.buttonDown(311, t0 + milliseconds(701));
    assert(touch.activeCount() == 2);
    router.cancel();
    assert(touch.activeCount() == 0);

    // Follow mode maintains the configured offset while both fingers move.
    FakeSink followSink;
    Touch followTouch(followSink);
    Gestures followGestures(followTouch, 304, 305, 307, 308, 311, 35, 90, 80);
    Router follow(followTouch, followGestures, 317, 640, 480, 480, 400,
                  120, 30, SecondaryMotion::FollowPointer);
    follow.setPointer(100, 100);
    follow.buttonDown(317, t0);
    assert(followSink.x[1] == 220 && followSink.y[1] == 130);
    follow.setPointer(160, 140);
    assert(followSink.x[1] == 280 && followSink.y[1] == 170);
    follow.cancel();
    assert(followTouch.activeCount() == 0);

    // Fixed mode remains anchored while the primary cursor moves elsewhere.
    FakeSink fixedSink;
    Touch fixedTouch(fixedSink);
    Gestures fixedGestures(fixedTouch, 304, 305, 307, 308, 311, 35, 90, 80);
    Router fixed(fixedTouch, fixedGestures, 317, 640, 480, 510, 390,
                 120, 30, SecondaryMotion::Fixed);
    fixed.setPointer(100, 100);
    fixed.buttonDown(317, t0);
    assert(fixedSink.x[1] == 510 && fixedSink.y[1] == 390);
    fixed.setPointer(200, 180);
    assert(fixedSink.x[1] == 510 && fixedSink.y[1] == 390);
    fixed.cancel();
    assert(fixedTouch.activeCount() == 0);

    std::cout << "control_router_test: one cursor, chorded gestures, fixed/follow/mirror and cleanup passed\n";
    return 0;
}
