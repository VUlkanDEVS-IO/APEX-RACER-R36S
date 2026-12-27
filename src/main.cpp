#include <linux/input.h>
#include <linux/uinput.h>
#include <fcntl.h>
#include <unistd.h>
#include <sys/ioctl.h>
#include <sys/time.h>
#include <dirent.h>
#include <algorithm>
#include <cerrno>
#include <chrono>
#include <cmath>
#include <cstring>
#include <fstream>
#include <iostream>
#include <optional>
#include <stdexcept>
#include <string>
#include <thread>
#include <vector>

struct Config {
    std::string gamepad = "auto", gamepadName = "GO-Super Gamepad", uinput = "/dev/uinput";
    int width = 640, height = 480, xAxis = ABS_RX, yAxis = ABS_RY;
    int xMin = 0, xMax = 0, yMin = 0, yMax = 0, deadzone = 3500;
    int tap = BTN_SOUTH, doubleTap = BTN_EAST, hold = BTN_WEST;
    int tapMs = 35, doubleGapMs = 90;
    bool invertX = false, invertY = false;
};
static std::string trim(std::string s) {
    const auto a=s.find_first_not_of(" \t\r\n"); if(a==std::string::npos)return {};
    const auto b=s.find_last_not_of(" \t\r\n"); return s.substr(a,b-a+1);
}
static bool boolean(const std::string& v) { return v=="1"||v=="true"||v=="yes"||v=="on"; }
static bool loadConfig(const char* path, Config& c) {
    std::ifstream f(path); if(!f)return false; std::string line,section;
    while(std::getline(f,line)) {
        line=trim(line); if(line.empty()||line[0]=='#'||line[0]==';')continue;
        if(line.front()=='['&&line.back()==']'){section=line.substr(1,line.size()-2);continue;}
        const auto p=line.find('='); if(p==std::string::npos)continue;
        const auto k=trim(line.substr(0,p)),v=trim(line.substr(p+1));
        try {
            if(section=="device"&&k=="gamepad")c.gamepad=v;
            else if(section=="device"&&k=="gamepad_name")c.gamepadName=v;
            else if(section=="device"&&k=="uinput")c.uinput=v;
            else if(section=="screen"&&k=="width")c.width=std::stoi(v);
            else if(section=="screen"&&k=="height")c.height=std::stoi(v);
            else if(section=="pointer"&&k=="x_axis")c.xAxis=std::stoi(v);
            else if(section=="pointer"&&k=="y_axis")c.yAxis=std::stoi(v);
            else if(section=="pointer"&&k=="x_min")c.xMin=std::stoi(v);
            else if(section=="pointer"&&k=="x_max")c.xMax=std::stoi(v);
            else if(section=="pointer"&&k=="y_min")c.yMin=std::stoi(v);
            else if(section=="pointer"&&k=="y_max")c.yMax=std::stoi(v);
            else if(section=="pointer"&&k=="deadzone")c.deadzone=std::stoi(v);
            else if(section=="pointer"&&k=="invert_x")c.invertX=boolean(v);
            else if(section=="pointer"&&k=="invert_y")c.invertY=boolean(v);
            else if(section=="buttons"&&k=="tap")c.tap=std::stoi(v);
            else if(section=="buttons"&&k=="double_tap")c.doubleTap=std::stoi(v);
            else if(section=="buttons"&&k=="hold")c.hold=std::stoi(v);
            else if(section=="gestures"&&k=="tap_ms")c.tapMs=std::stoi(v);
            else if(section=="gestures"&&k=="double_gap_ms")c.doubleGapMs=std::stoi(v);
        } catch(...) { return false; }
    }
    return c.width>0&&c.height>0&&c.width<=8192&&c.height<=8192&&c.deadzone>=0&&c.tapMs>=10&&c.tapMs<=500&&c.doubleGapMs>=30&&c.doubleGapMs<=500;
}
static bool hasEvent(int fd,unsigned type,unsigned code) {
    std::vector<unsigned long> bits((code/(8*sizeof(unsigned long)))+1);
    if(ioctl(fd,EVIOCGBIT(type,bits.size()*sizeof(unsigned long)),bits.data())<0)return false;
    return (bits[code/(8*sizeof(unsigned long))]>>(code%(8*sizeof(unsigned long))))&1UL;
}
static std::string deviceName(int fd) {
    char name[256]{}; if(ioctl(fd,EVIOCGNAME(sizeof(name)),name)<0)return {}; return name;
}
#include "diagnostics.hpp"
static int openGamepad(const Config& c) {
    if(c.gamepad!="auto") {
        int fd=open(c.gamepad.c_str(),O_RDONLY|O_NONBLOCK|O_CLOEXEC);
        if(fd<0)throw std::runtime_error("Cannot open gamepad "+c.gamepad+": "+std::strerror(errno));
        return fd;
    }
    DIR* dir=opendir("/dev/input"); if(!dir)throw std::runtime_error("Cannot scan /dev/input");
    std::vector<std::string> candidates; dirent* ent;
    while((ent=readdir(dir))) if(std::strncmp(ent->d_name,"event",5)==0)candidates.push_back(std::string("/dev/input/")+ent->d_name);
    closedir(dir); std::sort(candidates.begin(),candidates.end());
    for(const auto& path:candidates) {
        int fd=open(path.c_str(),O_RDONLY|O_NONBLOCK|O_CLOEXEC); if(fd<0)continue;
        const auto name=deviceName(fd);
        if(name.find(c.gamepadName)!=std::string::npos&&hasEvent(fd,EV_ABS,c.xAxis)&&hasEvent(fd,EV_ABS,c.yAxis)&&hasEvent(fd,EV_KEY,c.tap)) {
            std::cout<<"[input] selected "<<path<<" ("<<name<<")\n"; return fd;
        }
        close(fd);
    }
    throw std::runtime_error("No matching gamepad found. Set device.gamepad to its /dev/input/eventN path.");
}
class Touchscreen {
    int fd_=-1,w_,h_,tracking_=1; bool down_=false;
    bool emit(unsigned short t,unsigned short c,int v) {
        input_event e{}; gettimeofday(&e.time,nullptr); e.type=t;e.code=c;e.value=v;
        return write(fd_,&e,sizeof(e))==static_cast<ssize_t>(sizeof(e));
    }
    void sync(){ if(!emit(EV_SYN,SYN_REPORT,0))throw std::runtime_error("uinput write failed"); }
    int clampX(int x)const{return std::clamp(x,0,w_-1);}
    int clampY(int y)const{return std::clamp(y,0,h_-1);}
public:
    explicit Touchscreen(const Config& c):w_(c.width),h_(c.height) {
        fd_=open(c.uinput.c_str(),O_WRONLY|O_NONBLOCK|O_CLOEXEC);
        if(fd_<0)throw std::runtime_error("Cannot open "+c.uinput+"; check /dev/uinput and permissions");
        auto req=[&](int request,int value,const char* what){if(ioctl(fd_,request,value)<0)throw std::runtime_error(std::string("uinput setup failed: ")+what);};
        req(UI_SET_EVBIT,EV_KEY,"EV_KEY"); req(UI_SET_EVBIT,EV_ABS,"EV_ABS");
        req(UI_SET_KEYBIT,BTN_TOUCH,"BTN_TOUCH"); req(UI_SET_KEYBIT,BTN_TOOL_FINGER,"BTN_TOOL_FINGER");
        for(int code:{ABS_X,ABS_Y,ABS_MT_SLOT,ABS_MT_TRACKING_ID,ABS_MT_POSITION_X,ABS_MT_POSITION_Y})req(UI_SET_ABSBIT,code,"ABS");
#ifdef UI_SET_PROPBIT
        if(ioctl(fd_,UI_SET_PROPBIT,INPUT_PROP_DIRECT)<0)std::cerr<<"[warn] direct-touch property unavailable\n";
#endif
        uinput_user_dev d{}; std::strncpy(d.name,"DARKZ Apex Racer TouchBridge",UINPUT_MAX_NAME_SIZE-1);
        d.id.bustype=BUS_USB;d.id.vendor=0xD4A2;d.id.product=0x0010;d.id.version=1;
        for(int code:{ABS_X,ABS_MT_POSITION_X}){d.absmin[code]=0;d.absmax[code]=w_-1;}
        for(int code:{ABS_Y,ABS_MT_POSITION_Y}){d.absmin[code]=0;d.absmax[code]=h_-1;}
        d.absmin[ABS_MT_SLOT]=0;d.absmax[ABS_MT_SLOT]=0;
        d.absmin[ABS_MT_TRACKING_ID]=0;d.absmax[ABS_MT_TRACKING_ID]=65535;
        if(write(fd_,&d,sizeof(d))!=static_cast<ssize_t>(sizeof(d))||ioctl(fd_,UI_DEV_CREATE)<0)
            throw std::runtime_error("Could not create virtual touchscreen");
        std::this_thread::sleep_for(std::chrono::milliseconds(250));
        std::cout<<"[touch] virtual direct touchscreen ready "<<w_<<"x"<<h_<<"\n";
    }
    ~Touchscreen(){release();if(fd_>=0){ioctl(fd_,UI_DEV_DESTROY);close(fd_);}}
    void move(int x,int y) {
        x=clampX(x);y=clampY(y);emit(EV_ABS,ABS_X,x);emit(EV_ABS,ABS_Y,y);
        if(down_){emit(EV_ABS,ABS_MT_SLOT,0);emit(EV_ABS,ABS_MT_POSITION_X,x);emit(EV_ABS,ABS_MT_POSITION_Y,y);} sync();
    }
    void press(int x,int y) {
        if(down_)return; x=clampX(x);y=clampY(y);down_=true;
        emit(EV_KEY,BTN_TOUCH,1);emit(EV_KEY,BTN_TOOL_FINGER,1);
        emit(EV_ABS,ABS_MT_SLOT,0);emit(EV_ABS,ABS_MT_TRACKING_ID,tracking_++);
        emit(EV_ABS,ABS_MT_POSITION_X,x);emit(EV_ABS,ABS_MT_POSITION_Y,y);
        emit(EV_ABS,ABS_X,x);emit(EV_ABS,ABS_Y,y);sync();
    }
    void release(){if(!down_)return;emit(EV_ABS,ABS_MT_SLOT,0);emit(EV_ABS,ABS_MT_TRACKING_ID,-1);emit(EV_KEY,BTN_TOUCH,0);emit(EV_KEY,BTN_TOOL_FINGER,0);sync();down_=false;}
};
static int mapAxis(int value,int minimum,int maximum,int extent,int deadzone,bool invert) {
    if(maximum<=minimum)throw std::runtime_error("Invalid axis range");
    const double center=(static_cast<double>(minimum)+maximum)/2.0;
    if(std::abs(static_cast<double>(value)-center)<=deadzone)value=static_cast<int>(std::lround(center));
    double t=std::clamp((static_cast<double>(value)-minimum)/(maximum-minimum),0.0,1.0);
    if(invert)t=1.0-t;
    return std::clamp(static_cast<int>(std::lround(t*(extent-1))),0,extent-1);
}
int main(int argc,char** argv) {
    if(argc==2&&std::string(argv[1])=="--list-devices")return listInputDevices();
    if((argc==3||argc==4)&&std::string(argv[1])=="--probe"){
        int seconds=10;
        try{if(argc==4)seconds=std::stoi(argv[3]);}catch(...){return 2;}
        return probeInputDevice(argv[2],seconds);
    }
    if(argc!=2){std::cerr<<"Usage: darkz-touchbridge profile.ini | --list-devices | --probe /dev/input/eventN [seconds]\n";return 2;}
    Config c;if(!loadConfig(argv[1],c)){std::cerr<<"Invalid config file or values\n";return 2;}
    int input=-1;
    try {
        input=openGamepad(c);
        input_absinfo ax{},ay{};
        if(ioctl(input,EVIOCGABS(c.xAxis),&ax)<0||ioctl(input,EVIOCGABS(c.yAxis),&ay)<0)
            throw std::runtime_error("Cannot query stick axis ranges");
        const int xmin=c.xMax>c.xMin?c.xMin:ax.minimum, xmax=c.xMax>c.xMin?c.xMax:ax.maximum;
        const int ymin=c.yMax>c.yMin?c.yMin:ay.minimum, ymax=c.yMax>c.yMin?c.yMax:ay.maximum;
        std::cout<<"[input] axes x="<<c.xAxis<<" ["<<xmin<<","<<xmax<<"] y="<<c.yAxis<<" ["<<ymin<<","<<ymax<<"]\n";
        Touchscreen touch(c);int x=c.width/2,y=c.height/2;bool held=false;
        std::cout<<"DARKZ TouchBridge BUILD 001 ready. Ctrl+C/exit closes virtual device.\n";
        for(;;) {
            input_event e{};const auto n=read(input,&e,sizeof(e));
            if(n==static_cast<ssize_t>(sizeof(e))) {
                if(e.type==EV_ABS&&e.code==c.xAxis){x=mapAxis(e.value,xmin,xmax,c.width,c.deadzone,c.invertX);touch.move(x,y);}
                else if(e.type==EV_ABS&&e.code==c.yAxis){y=mapAxis(e.value,ymin,ymax,c.height,c.deadzone,c.invertY);touch.move(x,y);}
                else if(e.type==EV_KEY&&e.value==1) {
                    if(e.code==c.tap){touch.press(x,y);std::this_thread::sleep_for(std::chrono::milliseconds(c.tapMs));touch.release();}
                    else if(e.code==c.doubleTap){for(int i=0;i<2;i++){touch.press(x,y);std::this_thread::sleep_for(std::chrono::milliseconds(c.tapMs));touch.release();if(i==0)std::this_thread::sleep_for(std::chrono::milliseconds(c.doubleGapMs));}}
                    else if(e.code==c.hold&&!held){touch.press(x,y);held=true;}
                } else if(e.type==EV_KEY&&e.value==0&&e.code==c.hold&&held){touch.release();held=false;}
            } else if(n<0&&errno!=EAGAIN&&errno!=EINTR)throw std::runtime_error(std::string("evdev read error: ")+std::strerror(errno));
            else std::this_thread::sleep_for(std::chrono::milliseconds(2));
        }
    } catch(const std::exception& e){std::cerr<<"[fatal] "<<e.what()<<"\n";if(input>=0)close(input);return 4;}
    if(input>=0)close(input);return 0;
}
