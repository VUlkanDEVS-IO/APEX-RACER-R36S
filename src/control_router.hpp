#pragma once

#include <algorithm>
#include "gesture.hpp"
#include "multitouch.hpp"

// The loader remains the only visible cursor. This router emits touch contacts
// only; it never creates a mouse device or a second on-screen pointer.
enum class SecondaryMotion {
    Fixed,
    FollowPointer,
    MirrorPointer
};

template<class Touch, class Gestures>
class TouchControlRouter {
    Touch& touch_;
    Gestures& gestures_;
    int secondaryCode_;
    int width_, height_;
    int secondaryX_, secondaryY_;
    int offsetX_, offsetY_;
    SecondaryMotion secondaryMotion_;
    int pointerX_, pointerY_;
    int anchorX_, anchorY_;
    bool secondaryDown_ = false;

    int clampX(int x) const { return std::clamp(x, 0, width_ - 1); }
    int clampY(int y) const { return std::clamp(y, 0, height_ - 1); }

    void updateSecondaryPosition() {
        if (!secondaryDown_) return;
        if (secondaryMotion_ == SecondaryMotion::Fixed) return;

        int x = pointerX_ + offsetX_;
        int y = pointerY_ + offsetY_;
        if (secondaryMotion_ == SecondaryMotion::MirrorPointer) {
            x = anchorX_ + offsetX_ - (pointerX_ - anchorX_);
            y = anchorY_ + offsetY_ - (pointerY_ - anchorY_);
        }
        touch_.moveSecondary(clampX(x), clampY(y));
    }

public:
    using TimePoint = typename Gestures::TimePoint;

    TouchControlRouter(Touch& touch, Gestures& gestures,
                       int secondaryCode, int width, int height,
                       int secondaryX, int secondaryY,
                       int offsetX, int offsetY,
                       SecondaryMotion secondaryMotion)
        : touch_(touch), gestures_(gestures), secondaryCode_(secondaryCode),
          width_(width), height_(height), secondaryX_(secondaryX),
          secondaryY_(secondaryY), offsetX_(offsetX), offsetY_(offsetY),
          secondaryMotion_(secondaryMotion),
          pointerX_(width / 2), pointerY_(height / 2),
          anchorX_(width / 2), anchorY_(height / 2) {}

    void setPointer(int x, int y) {
        pointerX_ = clampX(x);
        pointerY_ = clampY(y);
        gestures_.move(pointerX_, pointerY_);
        updateSecondaryPosition();
    }

    void buttonDown(int code, TimePoint now) {
        if (secondaryCode_ > 0 && code == secondaryCode_) {
            if (secondaryDown_) return;
            secondaryDown_ = true;
            anchorX_ = pointerX_;
            anchorY_ = pointerY_;
            int x = secondaryX_;
            int y = secondaryY_;
            if (secondaryMotion_ != SecondaryMotion::Fixed) {
                x = pointerX_ + offsetX_;
                y = pointerY_ + offsetY_;
            }
            touch_.pressSecondary(clampX(x), clampY(y));
            return;
        }
        gestures_.buttonDown(code, now);
    }

    void buttonUp(int code) {
        if (secondaryCode_ > 0 && code == secondaryCode_) {
            if (!secondaryDown_) return;
            touch_.releaseSecondary();
            secondaryDown_ = false;
            return;
        }
        gestures_.buttonUp(code);
    }

    void update(TimePoint now) { gestures_.update(now); }

    void cancel() {
        gestures_.cancel();
        if (secondaryDown_) {
            touch_.releaseSecondary();
            secondaryDown_ = false;
        }
    }

    bool secondaryActive() const { return secondaryDown_; }
    int pointerX() const { return pointerX_; }
    int pointerY() const { return pointerY_; }
};
