#pragma once
#include <poll.h>

static int listInputDevices() {
    DIR* dir=opendir("/dev/input");
    if(!dir){std::cerr<<"Cannot open /dev/input: "<<std::strerror(errno)<<"\n";return 3;}
    std::vector<std::string> paths; dirent* ent;
    while((ent=readdir(dir)))if(std::strncmp(ent->d_name,"event",5)==0)paths.push_back(std::string("/dev/input/")+ent->d_name);
    closedir(dir);std::sort(paths.begin(),paths.end());
    for(const auto& path:paths) {
        int fd=open(path.c_str(),O_RDONLY|O_NONBLOCK|O_CLOEXEC);if(fd<0)continue;
        input_id id{};ioctl(fd,EVIOCGID,&id);
        std::cout<<path<<" | "<<deviceName(fd)<<" | "<<std::hex<<id.vendor<<":"<<id.product<<std::dec<<"\n";
        for(int code:{ABS_X,ABS_Y,ABS_RX,ABS_RY,ABS_Z,ABS_RZ}) {
            input_absinfo a{};
            if(ioctl(fd,EVIOCGABS(code),&a)==0)
                std::cout<<"  ABS "<<code<<" min="<<a.minimum<<" max="<<a.maximum<<" current="<<a.value<<" fuzz="<<a.fuzz<<" flat="<<a.flat<<"\n";
        }
        std::cout<<"  buttons:";
        for(int code:{BTN_SOUTH,BTN_EAST,BTN_WEST,BTN_NORTH,BTN_TL,BTN_TR,BTN_SELECT,BTN_START,BTN_THUMBL,BTN_THUMBR})
            if(hasEvent(fd,EV_KEY,static_cast<unsigned>(code)))std::cout<<" "<<code;
        std::cout<<"\n";close(fd);
    }
    return 0;
}
static int probeInputDevice(const char* path,int seconds) {
    if(seconds<1||seconds>60){std::cerr<<"Probe duration must be 1..60 seconds\n";return 2;}
    int fd=open(path,O_RDONLY|O_NONBLOCK|O_CLOEXEC);
    if(fd<0){std::cerr<<"Cannot open "<<path<<": "<<std::strerror(errno)<<"\n";return 3;}
    std::cout<<"[probe] "<<path<<" | "<<deviceName(fd)<<" | recording "<<seconds<<" seconds\n";
    pollfd pfd{fd,POLLIN,0};const auto end=std::chrono::steady_clock::now()+std::chrono::seconds(seconds);
    unsigned long count=0;
    while(std::chrono::steady_clock::now()<end) {
        const int ready=poll(&pfd,1,100);
        if(ready<0){if(errno==EINTR)continue;std::cerr<<"poll: "<<std::strerror(errno)<<"\n";close(fd);return 4;}
        if(ready==0)continue;
        input_event e{};
        while(read(fd,&e,sizeof(e))==static_cast<ssize_t>(sizeof(e))) {
            if(e.type==EV_KEY)std::cout<<"KEY code="<<e.code<<" value="<<e.value<<"\n";
            else if(e.type==EV_ABS)std::cout<<"ABS code="<<e.code<<" value="<<e.value<<"\n";
            if(++count%64==0)std::cout.flush();
        }
    }
    std::cout<<"[probe] captured "<<count<<" events\n";close(fd);return 0;
}
