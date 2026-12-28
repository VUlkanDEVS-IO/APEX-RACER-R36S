#pragma once
#include <chrono>

template<class Touch>
class GestureMachine {
public:
    using Clock = std::chrono::steady_clock;
    using TimePoint = Clock::time_point;
private:
    enum class State { Idle, TapDown, DoubleFirstDown, DoubleGap, DoubleSecondDown, HoldDown };
    Touch& touch_;
    State state_ = State::Idle;
    int tapCode_, tapAltCode_, doubleCode_, doubleAltCode_, holdCode_;
    int tapMs_, gapMs_, debounceMs_;
    int x_ = 320, y_ = 240, lastCode_ = -1;
    TimePoint deadline_{}, lastTrigger_{};
    bool hasLastTrigger_ = false;

    void press() { touch_.press(x_, y_); }
    void release() { touch_.release(); }
public:
    GestureMachine(Touch& touch, int tapCode, int tapAltCode,
                   int doubleCode, int doubleAltCode, int holdCode,
                   int tapMs, int gapMs, int debounceMs)
        : touch_(touch), tapCode_(tapCode), tapAltCode_(tapAltCode),
          doubleCode_(doubleCode), doubleAltCode_(doubleAltCode), holdCode_(holdCode),
          tapMs_(tapMs), gapMs_(gapMs), debounceMs_(debounceMs) {}

    void move(int x, int y) {
        x_ = x;
        y_ = y;
        touch_.move(x_, y_);
    }

    void buttonDown(int code, TimePoint now) {
        const bool isTap = code == tapCode_ || code == tapAltCode_;
        const bool isDouble = code == doubleCode_ || code == doubleAltCode_;
        if (!isTap && !isDouble && code != holdCode_) return;
        if (hasLastTrigger_ && code == lastCode_ &&
            now - lastTrigger_ < std::chrono::milliseconds(debounceMs_)) return;
        hasLastTrigger_ = true;
        lastCode_ = code;
        lastTrigger_ = now;
        if (state_ != State::Idle) return;

        if (code == holdCode_) {
            press();
            state_ = State::HoldDown;
        } else if (isTap) {
            press();
            state_ = State::TapDown;
            deadline_ = now + std::chrono::milliseconds(tapMs_);
        } else {
            press();
            state_ = State::DoubleFirstDown;
            deadline_ = now + std::chrono::milliseconds(tapMs_);
        }
    }

    void buttonUp(int code) {
        if (state_ == State::HoldDown && code == holdCode_) {
            release();
            state_ = State::Idle;
        }
    }

    void update(TimePoint now) {
        while (state_ != State::Idle && state_ != State::HoldDown && now >= deadline_) {
            if (state_ == State::TapDown) {
                release();
                state_ = State::Idle;
            } else if (state_ == State::DoubleFirstDown) {
                release();
                state_ = State::DoubleGap;
                deadline_ += std::chrono::milliseconds(gapMs_);
            } else if (state_ == State::DoubleGap) {
                press();
                state_ = State::DoubleSecondDown;
                deadline_ += std::chrono::milliseconds(tapMs_);
            } else if (state_ == State::DoubleSecondDown) {
                release();
                state_ = State::Idle;
            }
        }
    }

    void cancel() {
        if (state_ != State::Idle) release();
        state_ = State::Idle;
    }

    bool active() const { return state_ != State::Idle; }
};
