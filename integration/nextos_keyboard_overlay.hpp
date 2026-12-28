#pragma once
// Include from the NextOS GLES2 frame loop and call draw(width,height) after
// the Unity scene has rendered but immediately before eglSwapBuffers().
#include <GLES2/gl2.h>
#include <sys/socket.h>
#include <sys/un.h>
#include <unistd.h>
#include <cerrno>
#include <cstdio>
#include <cstring>
#include <string>
#include <algorithm>

namespace darkz {
class NextOSKeyboardOverlay {
    int fd_=-1;
    bool visible_=false;
    int row_=0,col_=0;
    char text_[129]{};
    static constexpr const char* socketPath="/tmp/darkz-apex-keyboard.sock";

    static unsigned char glyph(char c,int r){
        static const unsigned char font[36][7]={
          {14,17,17,31,17,17,17},{30,17,17,30,17,17,30},{14,17,16,16,16,17,14},
          {30,17,17,17,17,17,30},{31,16,16,30,16,16,31},{31,16,16,30,16,16,16},
          {14,17,16,23,17,17,15},{17,17,17,31,17,17,17},{14,4,4,4,4,4,14},
          {7,2,2,2,18,18,12},{17,18,20,24,20,18,17},{16,16,16,16,16,16,31},
          {17,27,21,21,17,17,17},{17,25,21,19,17,17,17},{14,17,17,17,17,17,14},
          {30,17,17,30,16,16,16},{14,17,17,17,21,18,13},{30,17,17,30,20,18,17},
          {15,16,16,14,1,1,30},{31,4,4,4,4,4,4},{17,17,17,17,17,17,14},
          {17,17,17,17,17,10,4},{17,17,17,21,21,21,10},{17,17,10,4,10,17,17},
          {17,17,10,4,4,4,4},{31,1,2,4,8,16,31},
          {14,17,19,21,25,17,14},{4,12,4,4,4,4,14},{14,17,1,2,4,8,31},
          {30,1,1,14,1,1,30},{2,6,10,18,31,2,2},{31,16,16,30,1,1,30},
          {14,16,16,30,17,17,14},{31,1,2,4,8,8,8},{14,17,17,14,17,17,14},
          {14,17,17,15,1,1,14},{14,17,17,17,17,17,14},{4,12,4,4,4,4,14}
        };
        if(c>='a'&&c<='z')c=static_cast<char>(c-'a'+'A');
        if(c>='A'&&c<='Z')return font[c-'A'][r];
        if(c>='0'&&c<='9')return font[26+c-'0'][r];
        if(c=='-')return r==3?31:0;
        if(c=='.')return r==6?4:0;
        if(c==':')return (r==2||r==5)?4:0;
        return 0;
    }
    static void rect(int x,int y,int w,int h,int screenH,float r,float g,float b,float a=1.f){
        glEnable(GL_SCISSOR_TEST);
        glScissor(x,screenH-y-h,w,h);
        glClearColor(r,g,b,a);
        glClear(GL_COLOR_BUFFER_BIT);
    }
    static void drawText(int x,int y,const char* s,int scale,int screenH,float r,float g,float b){
        for(;*s;++s,x+=6*scale){
            for(int yy=0;yy<7;++yy){unsigned char bits=glyph(*s,yy);
                for(int xx=0;xx<5;++xx)if(bits&(1u<<(4-xx)))rect(x+xx*scale,y+yy*scale,scale,scale,screenH,r,g,b);}
        }
    }
    void pollState(){
        if(fd_<0)return;
        char buf[256];
        for(;;){
            const auto n=recv(fd_,buf,sizeof(buf)-1,MSG_DONTWAIT);
            if(n<0){if(errno==EAGAIN||errno==EWOULDBLOCK)break;return;}
            buf[n]='\0';
            if(std::strncmp(buf,"KBD1|",5)!=0)continue;
            char* p=buf+5; char* a=std::strchr(p,'|');if(!a)continue;*a++='\0';
            char* b=std::strchr(a,'|');if(!b)continue;*b++='\0';
            char* c=std::strchr(b,'|');if(!c)continue;*c++='\0';
            visible_=std::atoi(p)!=0;row_=std::clamp(std::atoi(a),0,3);col_=std::clamp(std::atoi(b),0,9);
            std::strncpy(text_,c,sizeof(text_)-1);text_[sizeof(text_)-1]='\0';
        }
    }
public:
    NextOSKeyboardOverlay(){
        fd_=socket(AF_UNIX,SOCK_DGRAM|SOCK_NONBLOCK|SOCK_CLOEXEC,0);
        if(fd_<0)return;
        sockaddr_un addr{};addr.sun_family=AF_UNIX;
        std::strncpy(addr.sun_path,socketPath,sizeof(addr.sun_path)-1);
        unlink(socketPath);
        if(bind(fd_,reinterpret_cast<sockaddr*>(&addr),sizeof(addr))<0){close(fd_);fd_=-1;}
    }
    ~NextOSKeyboardOverlay(){if(fd_>=0)close(fd_);unlink(socketPath);}
    void draw(int width,int height){
        pollState();if(!visible_)return;
        const int panelY=height-218;
        rect(6,panelY,width-12,212,height,.035f,.045f,.055f);
        rect(12,panelY+6,width-24,24,height,.08f,.12f,.10f);
        drawText(20,panelY+13,"DARKZ VIRTUAL KEYBOARD",1,height,.55f,1.f,.68f);
        rect(14,panelY+36,width-28,24,height,.01f,.015f,.02f);
        drawText(22,panelY+44,text_,1,height,.95f,.98f,.95f);
        static const char* rows[4]={"1234567890","qwertyuiop","asdfghjkl","SHIFTzxcvbnm"};
        static const char* specials[4][2]={{"",""},{"",""},{"","BACK"},{"SPACE","ENTER"}};
        const int keyY[4]={panelY+68,panelY+101,panelY+134,panelY+167};
        for(int row=0;row<4;++row){
            const int count=row==3?10:(row==2?10:10);
            for(int col=0;col<count;++col){
                int x=14+col*((width-28)/10),kw=(width-28)/10-3;
                const bool selected=row==row_&&col==col_;
                rect(x,keyY[row],kw,27,height,selected?.12f:.10f,selected?.42f:.14f,selected?.20f:.13f);
                char label[2]={rows[row][col],0};
                if(row==2&&col==9)std::strcpy(label,"");
                drawText(x+kw/2-3,keyY[row]+10,label,1,height,.95f,.98f,.95f);
            }
        }
        // Dedicated large action keys are always visible; controller confirm/back map to them.
        rect(width-150,panelY+167,64,27,height,.15f,.18f,.20f);
        drawText(width-142,panelY+177,"BACK",1,height,1.f,1.f,1.f);
        rect(width-80,panelY+167,66,27,height,.12f,.35f,.18f);
        drawText(width-72,panelY+177,"ENTER",1,height,1.f,1.f,1.f);
        glDisable(GL_SCISSOR_TEST);
    }
};
} // namespace darkz
