#pragma once
#include <algorithm>
#include <cmath>
#include <stdexcept>

inline int mapAxis(int value,int minimum,int maximum,int extent,int deadzone,bool invert) {
    if(maximum<=minimum||extent<=0||deadzone<0)throw std::runtime_error("Invalid axis mapping parameters");
    const double center=(static_cast<double>(minimum)+maximum)/2.0;
    if(std::abs(static_cast<double>(value)-center)<=deadzone)
        return static_cast<int>(std::lround((extent-1)/2.0));
    double t=std::clamp((static_cast<double>(value)-minimum)/(maximum-minimum),0.0,1.0);
    if(invert)t=1.0-t;
    return std::clamp(static_cast<int>(std::lround(t*(extent-1))),0,extent-1);
}
