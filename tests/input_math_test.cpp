#include "../src/input_math.hpp"
#include <cassert>
#include <iostream>
#include <stdexcept>

int main() {
    assert(mapAxis(-32768,-32768,32767,640,3500,false)==0);
    assert(mapAxis(32767,-32768,32767,640,3500,false)==639);
    assert(mapAxis(0,-32768,32767,640,3500,false)==320);
    assert(mapAxis(1200,-32768,32767,640,3500,false)==320);
    assert(mapAxis(-32768,-32768,32767,640,3500,true)==639);
    assert(mapAxis(32767,-32768,32767,640,3500,true)==0);
    assert(mapAxis(-40000,-32768,32767,480,3500,false)==0);
    assert(mapAxis(40000,-32768,32767,480,3500,false)==479);
    assert(mapAxis(32767,-32768,32767,480,3500,false)==479);
    bool rejected=false;
    try { (void)mapAxis(0,10,10,640,3500,false); } catch(const std::runtime_error&) { rejected=true; }
    assert(rejected);
    std::cout<<"input_math_test: 10 assertions passed\n";
    return 0;
}
