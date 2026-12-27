#include "../src/gesture.hpp"
#include <cassert>
#include <chrono>
#include <iostream>
#include <string>
#include <vector>

struct FakeTouch {
    bool down=false;int x=0,y=0;std::vector<std::string> events;
    void press(int px,int py){assert(!down);down=true;x=px;y=py;events.push_back("down");}
    void release(){assert(down);down=false;events.push_back("up");}
    void move(int px,int py){x=px;y=py;events.push_back("move");}
};
int main(){
    using G=GestureMachine<FakeTouch>;using namespace std::chrono;
    const G::TimePoint t0{};FakeTouch t;G g(t,304,305,307,35,90,80);
    g.buttonDown(304,t0);assert(t.down&&g.active());
    g.move(639,479);assert(t.x==639&&t.y==479);
    g.update(t0+milliseconds(34));assert(t.down);
    g.update(t0+milliseconds(35));assert(!t.down&&!g.active());
    const auto before=t.events.size();
    g.buttonDown(305,t0+milliseconds(200));assert(t.down);
    g.update(t0+milliseconds(235));assert(!t.down);
    g.update(t0+milliseconds(324));assert(!t.down);
    g.update(t0+milliseconds(325));assert(t.down);
    g.update(t0+milliseconds(359));assert(t.down);
    g.update(t0+milliseconds(360));assert(!t.down&&!g.active());
    assert(t.events.size()==before+4);
    g.buttonDown(307,t0+milliseconds(500));assert(t.down);
    g.move(12,34);assert(t.x==12&&t.y==34&&t.down);
    g.buttonUp(307);assert(!t.down&&!g.active());
    g.buttonDown(304,t0+milliseconds(600));assert(t.down);
    g.update(t0+milliseconds(635));assert(!t.down);
    g.buttonDown(304,t0+milliseconds(650));assert(!t.down);
    g.buttonDown(304,t0+milliseconds(700));assert(t.down);
    g.cancel();assert(!t.down&&!g.active());
    std::cout<<"gesture_test: tap/double/hold/drag/debounce/cancel passed\n";
    return 0;
}
