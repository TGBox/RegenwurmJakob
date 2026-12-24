#include "parts.h"
// The six bosses. They look to +x; the sheet is mirrored afterwards.
static int KIND;
static struct{float step,jaw,l1,l2,wave,sq,tilt,bob,spin,door,brow,wreck,x0,y0,x1,y1;}A;
static V WHI={.93f,.93f,.95f},REDC={.80f,.12f,.14f},RUSTC={.46f,.22f,.10f},CLO={.24f,.26f,.36f},WAXC={.92f,.62f,.14f},POT={.72f,.52f,.30f},ROOT={.50f,.32f,.18f};

// Shoulder, elbow and hand of an arm that swings from hanging (0) to overhead (1).
typedef struct{V s,e,h,d;}Arm;
static Arm arm(V sh,float side,float lift,float l1,float l2){
 float a=-1.35f+lift*2.75f,b=a+.55f+.35f*lift+.12f*A.wave*side;Arm r;r.s=sh;
 r.e=add(sh,P(cosf(a)*l1*.75f,sinf(a)*l1,side*l1*.42f));r.h=add(r.e,P(cosf(b)*l2,sinf(b)*l2,side*l2*.10f));r.d=norm(sub(r.h,r.e));return r;}
static S hand(S s,V p,Arm a,float side,float z,V c,V nail,float open){
 V d=a.d,up=norm(cross(v(0,0,1),d)),sd=v(0,0,1);
 #define Q(x,y,k) add(a.h,add(add(mul(d,(x)*z/U_),mul(up,(y)*z/U_)),mul(sd,(k)*z/U_)))
 S h=M(ell(p,Q(4,0,0),v(6*z/U_,6*z/U_,7*z/U_)),c,.4f);
 for(int i=-1;i<=2;i++){V k0=Q(7,1,i*3.6f-1.8f),k1=Q(13,2.5f-open,i*4.4f-2.2f),k2=Q(17-3*(1-open*.3f),-3-open*.5f,i*4.6f-2.3f);h=B(h,bone(p,k0,k1,2.7f*z/U_,2.4f*z/U_),c,.4f,.025f);h=B(h,sph(p,k1,2.9f*z/U_),mul(c,1.12f),.4f,.015f);h=B(h,bone(p,k1,k2,2.4f*z/U_,1.9f*z/U_),c,.4f,.015f);
  V td=norm(sub(k2,k1));h=U(h,M(bone(p,k2,add(k2,mul(td,4.5f*z/U_)),1.6f*z/U_,.3f*z/U_),nail,.9f));}
 V t0=Q(3,4,side*-3),t1=Q(8,10,side*-3.5f);h=B(h,bone(p,t0,t1,3.0f*z/U_,2.2f*z/U_),c,.4f,.04f);h=U(h,M(bone(p,t1,add(t1,mul(add(d,up),2.6f*z/U_)),1.5f*z/U_,.3f*z/U_),nail,.9f));
 return U(s,h);}
static S sleeve(S s,V p,Arm a,float r0,float r1,V c,float g,float k){s=B(s,bone(p,a.s,a.e,r0/U_,r1*.9f/U_),c,g,k);s=B(s,bone(p,a.e,a.h,r1/U_,r1*1.05f/U_),c,g,.04f);return s;}
static S boot(S s,V p,V f,float z,V c,float g){S b=M(bone(p,add(f,P(-2*z,4*z,0)),add(f,P(-2*z,11*z,0)),5.2f*z/U_,5.4f*z/U_),c,g);b=B(b,ell(p,add(f,P(3*z,3.6f*z,0)),P(10*z,4.8f*z,6*z)),c,g,.06f);b.d=smax(b.d,-(p.y-f.y),.015f);b=U(b,M(smax(ell(p,add(f,P(3*z,1,0)),P(11*z,4*z,6.8f*z)),fabsf(p.y-f.y-.9f*z/U_)-1.0f*z/U_,.012f),v(.12f,.08f,.08f),.3f));return U(s,b);}
static V foot(int i){return i?P(A.x1,A.y1,-15):P(A.x0,A.y0,15);}

static S horst(V p,V q){
 float n=noi(mul(q,3.2f)),f=noi(mul(q,11));
 V c=WHI;float rust=cl((n-.60f)*6,0,1);float run=cl((noi(v(q.x*9,q.y*1.1f,q.z*9))-.60f)*5,0,1)*cl(.9f-q.y*.35f,0,1);c=mixv(c,mixv(v(.66f,.32f,.12f),RUSTC,f),fmaxf(rust,run*.85f));
 S s=M(box(q,P(0,45,0),P(29,45,35),.14f),c,1.1f*(1-rust));
 s.d+=(noi(mul(q,2.1f))-.5f)*.10f;                                  // years of dents
 s.d=smax(s.d,-(fabsf(q.y-16/U_)-.5f/U_),.01f)*1.f;if(fabsf(q.y-16/U_)<.8f/U_)s.c=mul(s.c,.35f);
 // lid ajar, laundry spilling out
 {V l=rotz(sub(q,P(-26,92,0)),-.22f-.10f*sinf(A.spin));s=U(s,M(box(l,P(27,2,0),P(28,2.4f,34),.05f),c,1.1f));
  for(int i=0;i<4;i++){V a=P(8+i*7,90,-24+i*15),b=P(33+i,86-i*3+2*sinf(A.spin+i),-26+i*15),d=P(35+i,72-i*4,-27+i*15);V k=i==0?v(.92f,.34f,.50f):i==1?v(.40f,.70f,.95f):i==2?v(.96f,.78f,.20f):v(.60f,.85f,.30f);S t=M(bone(q,a,b,5/U_,4.4f/U_),k,.1f);t=B(t,bone(q,b,d,4.4f/U_,5.2f/U_),k,.1f,.05f);if(sinf(q.y*42)>.3f)t.c=mul(t.c,.6f);s=U(s,t);}}
 // control panel with eyes in the dials
 s=B(s,box(q,P(28,77,0),P(6,10,33),.05f),v(.16f,.24f,.36f),1.f,.02f);
 V SK={.30f,.40f,.55f};for(int i=-1;i<=1;i+=2){V e=P(32,78,i*15);s=U(s,M(torus(q,add(e,P(2,0,0)),v(1,0,0),(i>0?10.6f:9)/U_,2/U_),STEEL,1.5f));s=eye(s,q,e,i>0?9.6f:8.0f,v(1,-.25f,.15f),v(.90f,.12f,.06f),SK,.36f-.18f*(A.brow<0),i*-.0f);
  s=B(s,bone(q,P(37,84-A.brow*3,i*3),P(35,91+A.brow*2.5f,i*25),3.6f/U_,2.2f/U_),v(.10f,.09f,.13f),.7f,.02f);}
 s=U(s,M(disc(q,P(35,70.5f,0),v(1,0,0),2.6f/U_,1.6f/U_),sinf(A.spin*2)>0?v(1.6f,.3f,.2f):v(.4f,.05f,.05f),1));
 // porthole: chrome ring, drum with swirling laundry, ring of fangs
 V C=P(29,41,0),X=v(1,0,0);float R=25;V u=sub(q,C);float ra=len(v(0,u.y,u.z))*U_;
 float cav=smax(ra-R,-(u.x*U_+22),.02f)/U_;s.d=smax(s.d,-fmaxf((ra-R)/U_,-(u.x*U_+20)/U_),.02f);(void)cav;
 if(ra<R+.5f&&u.x*U_<1){float an=atan2f(u.y,u.z)+A.spin*1.4f+ra*.10f;int k=(int)floorf(an/6.2832f*5+50)%5;V co=k==0?v(.95f,.30f,.45f):k==1?v(.60f,.90f,.18f):k==2?v(.98f,.76f,.12f):k==3?v(.30f,.65f,.95f):v(.55f,.25f,.75f);float fold=sinf(an*5+ra*.5f);
  S d=M((-(u.x*U_+13-ra*.18f+fold*1.6f)>0?1:-1)*0+fabsf(u.x+(13+ra*.12f+fold*1.4f)/U_)-1.6f/U_,mul(co,.62f+.38f*fold),.2f);d.d=smax(d.d*.55f,(ra-R)/U_,.01f);s=U(s,d);
  float m=(9+A.jaw*9);S th=M(fabsf(u.x+11.5f/U_)*1.f-1.2f/U_,v(.26f,.02f,.07f),.5f);th.d=smax(th.d,(ra-m)/U_,.02f);s=U(s,th);}
 s=U(s,M(torus(q,add(C,P(2,0,0)),X,(R+3)/U_,4.2f/U_),mixv(STEEL,WHI,.3f),1.7f));for(int i=0;i<8;i++){float a=i*.785f+.4f;s=U(s,M(sph(q,add(C,P(5.6f,sinf(a)*(R+3),cosf(a)*(R+3))),1.5f/U_),STEEL,1.2f));}
 for(int i=0;i<13;i++){float a=i*.4833f+.1f;V r=v(0,sinf(a),cosf(a));s=tooth(s,q,add(add(C,P(1.5f,0,0)),mul(r,(R+1)/U_)),norm(add(mul(r,-1),v(.22f-.3f*A.jaw,0,0))),9.5f+(i*5%3)*2.6f+A.jaw*2,3.2f);}
 {V t0=add(C,P(-8,-10,2)),t1=add(C,P(6,-16-4*A.jaw,3)),t2=add(C,P(13,-28-10*A.jaw,4));if(A.jaw>.25f){S t=M(bone(q,t0,t1,7/U_,6.4f/U_),v(.86f,.26f,.36f),1.4f);t=B(t,bone(q,t1,t2,6.4f/U_,4/U_),v(.90f,.32f,.40f),1.4f,.06f);t.d+=.02f*expf(-powf((q.z-3/U_)*16,2));s=B(s,t.d,t.c,t.g,.01f);}}
 if(A.door>0){V h=add(C,P(4,0,-(R+4)));V w=roty(sub(q,h),-2.0f*A.door);V o=P(0,0,R+4);s=U(s,M(torus(w,o,X,(R+1)/U_,3/U_),STEEL,1.6f));s=U(s,M(smax(sph(w,add(o,P(-26,0,0)),36/U_),-(w.x-1/U_),.01f),v(.62f,.86f,.98f),2.f));}
 // hoses at the back, socks for arms
 for(int i=0;i<2;i++){V l=P(-28,60-i*30,i?14:-12);for(int k=1;k<=6;k++){float t=k/6.f;V e=add(P(-28-16*sinf(t*3.1f),60-i*30-t*34,i?14:-12),P(0,2*sinf(A.spin+t*5),0));S h=M(bone(q,l,e,3.6f/U_,3.6f/U_)+.012f*sinf(len(sub(q,l))*95),i?v(.20f,.45f,.75f):v(.78f,.20f,.18f),.5f);s=U(s,h);l=e;}}
 for(int i=0;i<2;i++){float sd=i?-1:1;Arm a=arm(P(2,62,sd*36),sd,i?A.l2:A.l1,24,24);S t=M(bone(q,a.s,a.e,7.6f/U_,7/U_),REDC,.1f);t=B(t,bone(q,a.e,a.h,7/U_,8/U_),REDC,.1f,.05f);float al=len(sub(q,a.s))*U_;t.d+=.014f*sinf(al*1.1f)+.012f*noi(mul(q,20));t.c=((int)floorf(al/6))&1?WHI:REDC;
  // the toe of the sock is a snapping puppet
  V n0=add(a.h,mul(a.d,6/U_)),up=norm(cross(v(0,0,1),a.d));float g=.35f+.35f*sinf(A.spin*2+i);
  t=B(t,bone(q,n0,add(n0,add(mul(a.d,12/U_),mul(up,(3+4*g)/U_))),8.6f/U_,5.8f/U_),REDC,.1f,.05f);t=B(t,bone(q,n0,add(n0,add(mul(a.d,11/U_),mul(up,-(3+5*g)/U_))),7/U_,4.6f/U_),mul(REDC,.85f),.1f,.03f);
  V m=add(n0,mul(a.d,13/U_));float cv=ell(q,m,v(.26f,.05f+.10f*g,.13f));if(-cv>t.d-.02f)t=M(smax(t.d,-cv,.01f),v(.20f,.02f,.05f),.3f);s=U(s,t);
  for(int k=-1;k<=1;k+=2){V e=add(n0,add(add(mul(a.d,4/U_),mul(up,8.4f/U_)),v(0,0,k*3.6f/U_)));s=U(s,M(sph(q,e,3.3f/U_),v(.97f,.97f,.92f),1.3f));s=U(s,M(sph(q,add(e,add(mul(a.d,2/U_),mul(up,.8f/U_))),1.9f/U_),INKC,1.3f));for(int w=0;w<2;w++)s=tooth(s,q,add(n0,add(add(mul(a.d,(9+w*5)/U_),mul(up,(1.5f+3*g)/U_)),v(0,0,k*3.4f/U_))),mul(up,-1),3.6f,1.3f);}}
 return s;}
static S horstlegs(S s,V p,float base){for(int i=0;i<2;i++){V f=foot(i),h=P(i?4:-4,base+2,i?-18:18),k=add(mixv(h,f,.5f),P(5,2,0));s=U(s,M(bone(p,h,k,5.4f/U_,4.2f/U_),STEEL,1.4f));s=B(s,bone(p,k,add(f,P(0,8,0)),4.2f/U_,5/U_),BRA,1.4f,.04f);S t=M(ell(p,add(f,P(3,5.4f,0)),P(12,6.6f,9)),BRA,1.5f);t.d=smax(t.d,-(p.y-f.y),.012f);s=B(s,t.d,t.c,t.g,.04f);for(int j=-1;j<=1;j++){V a=add(f,P(12,4,j*6));s=B(s,bone(p,add(f,P(4,6,j*4)),a,4/U_,3.4f/U_),BRA,1.5f,.03f);s=tooth(s,p,a,norm(v(.8f,-.5f,0)),6.5f,2.2f);}}return s;}

static S locher(V p,V q){
 // torso in a worn suit jacket with shirt, tie and pens
 float cl1=.010f*sinf(q.y*60+8*noi(mul(q,4)));S s=M(ell(q,P(-2,20,0),P(25,24,29))+cl1,CLO,.15f);s=B(s,ell(q,P(-6,40,0),P(21,14,31)),CLO,.15f,.12f);
 {float w=fabsf(q.z)*U_-(3+cl((q.y*U_-6)*.36f,0,12));if(q.x>0&&w<0&&q.y*U_>2){s.c=mixv(WHI,v(.70f,.68f,.62f),noi(mul(q,8))*.6f);s.d+=.02f;}else if(q.x>0&&w<3.4f&&q.y*U_>12)s.c=mul(CLO,1.35f);}
 {V t=q;float y=t.y*U_;float hw=(y>34?3.6f:2.6f+(36-y)*.16f);float sw=2*sinf(A.step);float d=smax(fabsf(t.z*U_-(36-y)*.06f*sw)-hw,fabsf(t.x*U_-(24.5f-fabsf(y-20)*.18f+2))-1.8f,1.5f);d=smax(d,fabsf(y-21)-18+fabsf(t.z*U_)*.6f,1.f)/U_*.7f;s=U(s,M(d,((int)floorf((y+t.z*U_*.7f)/4.5f))&1?v(.10f,.52f,.52f):v(.90f,.70f,.16f),.5f));}
 for(int i=0;i<3;i++)s=U(s,M(bone(q,P(18.5f,26,15+i*2.6f),P(18,37+i,15+i*2.6f),1.1f/U_,1.1f/U_),i==0?REDC:i==1?v(.15f,.35f,.8f):BRA,1.f));
 s=U(s,M(disc(q,P(24,9,-4),v(1,0,0),2/U_,1/U_),BRA,1.3f));
 // arms: suit sleeves, white cuffs, red hands; the far one carries a stamp
 for(int i=0;i<2;i++){float sd=i?-1:1;Arm a=arm(P(-2,42,sd*29),sd,i?A.l2:A.l1,21,20);s=sleeve(s,q,a,9.5f,7.6f,CLO,.15f,.10f);s.d+=0;s=U(s,M(bone(q,add(a.h,mul(a.d,-2/U_)),add(a.h,mul(a.d,2/U_)),7/U_,7/U_),WHI,.2f));s=hand(s,q,a,sd,1.12f,v(.86f,.44f,.36f),v(.90f,.82f,.60f),.4f);
  if(i){V up=norm(cross(v(0,0,1),a.d)),c=add(a.h,mul(a.d,11/U_));s=U(s,M(bone(q,add(c,mul(up,-9/U_)),add(c,mul(up,9/U_)),2.6f/U_,3.6f/U_),v(.46f,.22f,.10f),1.2f));V b=add(c,mul(up,-13/U_));V w=sub(q,b);s=U(s,M(smax(fabsf(dot(w,up))-3.4f/U_,fmaxf(fabsf(dot(w,a.d))-6/U_,fabsf(w.z)-9/U_),.02f),v(.18f,.16f,.20f),.5f));s=U(s,M(smax(fabsf(dot(w,up)+4.2f/U_)-1.2f/U_,fmaxf(fabsf(dot(w,a.d))-5.6f/U_,fabsf(w.z)-8.6f/U_),.01f),REDC,1.f));}}
 // collar and the punch as a head
 s=U(s,M(torus(q,P(0,51,0),norm(v(.25f,1,0)),13/U_,4/U_),WHI,.2f));s=B(s,bone(q,P(0,48,0),P(0,58,0),11/U_,12/U_),v(.86f,.44f,.36f),.4f,.02f);
 V h=P(-22,64,0);float open=.04f+.52f*A.jaw;float ru=noi(mul(q,5));
 S b=M(box(q,P(4,60,0),P(31,5.5f,27),.05f),mixv(STEEL,RUSTC,cl((ru-.62f)*6,0,.8f)),1.4f);b=U(b,M(box(q,P(4,54,0),P(29,2.5f,25),.03f),INKC,.4f));
 b=U(b,M(ell(q,P(10,65,0),P(20,3.4f,13)),v(.84f,.22f,.32f),1.4f));
 for(int i=0;i<7;i++){float z=-20+i*6.7f;b=tooth(b,q,P(33-fabsf(z)*.12f,64,z),v(.05f,1,0),7+(i%2)*3.5f,2.7f);}for(int i=0;i<3;i++)b=tooth(b,q,P(20-i*12,64,25),v(0,1,.1f),6,2.4f);
 V u=add(rotz(sub(q,h),-open),h);V LA={.78f,.10f,.10f};float sc=noi(mul(u,6));V lc=mixv(LA,v(.50f,.46f,.46f),cl((sc-.68f)*8,0,1));
 S t=M(ell(u,P(4,78,0),P(32,22,28)),lc,1.7f);t.d=smax(t.d,-(u.y-71/U_),.06f);t=B(t,box(u,P(5,73,0),P(31,3.6f,27),.06f),mul(LA,.7f),1.2f,.04f);t.d+=(noi(mul(u,3))-.5f)*.05f;
 for(int i=0;i<7;i++){float z=-20+i*6.7f;t=tooth(t,u,P(34-fabsf(z)*.14f,70,z),v(.05f,-1,0),i==1||i==5?15:8+(i%2)*2,i==1||i==5?3.4f:2.7f);}for(int i=0;i<3;i++)t=tooth(t,u,P(20-i*12,70,26),v(0,-1,.1f),7,2.5f);
 for(int i=-1;i<=1;i+=2){V e=P(27.5f,84,i*11);t=B(t,sph(u,e,9.6f/U_),LA,1.4f,.06f);t=eye(t,u,add(e,P(2.6f,1,i*.6f)),i>0?8.6f:7.4f,v(1,-.22f,.18f),v(.95f,.66f,.05f),LA,.40f,0);
  t=U(t,M(torus(u,add(e,P(10,-1,i*1)),norm(v(1,.05f,i*.15f)),8.4f/U_,1.0f/U_),BRA,1.6f));t=B(t,bone(u,P(36,89,i*3),P(31,97,i*20),3.2f/U_,1.8f/U_),v(.22f,.05f,.06f),.6f,.03f);
  t=U(t,M(bone(u,P(4,98,i*10),P(6,104,i*11),3.4f/U_,3.4f/U_),STEEL,1.4f));t=U(t,M(bone(u,P(35,84,i*18),P(4,86,i*28),.9f/U_,.9f/U_),BRA,1.4f));}
 t=U(t,M(bone(u,P(37,83,-3),P(37,83,3),1/U_,1/U_),BRA,1.6f));
 for(int i=0;i<6;i++)t=U(t,M(bone(u,P(-8+i*3,98.5f-i*.2f,-4),P(-14+i*5,103+(i%2)*3,-9+i*4),.8f/U_,.4f/U_),INKC,.3f)); // last hairs
 s=U(s,b);return U(s,t);}
static S suitlegs(S s,V p,float base,V c,V shoe){for(int i=0;i<2;i++){V f=foot(i),h=P(i?2:-3,base+5,i?-12:12),k=add(mixv(h,f,.5f),P(3,3,0));s=B(s,bone(p,h,k,9/U_,7/U_),c,.15f,.06f);s=B(s,bone(p,k,add(f,P(-2,9,0)),7/U_,6.4f/U_),c,.15f,.03f);s=boot(s,p,f,1.25f,shoe,1.4f);}return s;}

static S duck(V p,V q){
 V Y={.98f,.74f,.08f},O={.96f,.42f,.06f},NV={.10f,.16f,.38f};float gr=noi(mul(q,6));V yc=mixv(Y,v(.70f,.52f,.14f),cl((gr-.6f)*4,0,.7f));
 S s=M(ell(q,P(-4,22,0),P(37,24,29)),yc,1.5f);s=B(s,ell(q,P(14,30,0),P(22,23,25)),yc,1.5f,.16f);s=B(s,bone(q,P(-28,30,0),P(-50,50,0),13/U_,3/U_),yc,1.5f,.18f);for(int i=-1;i<=1;i++)s=B(s,bone(q,P(-38,38,i*4),P(-54-i*2,54+i*4,i*8),5/U_,1.6f/U_),yc,1.5f,.05f);
 s.d+=.012f*expf(-powf(q.z*60,2));                                   // moulding seam
 // uniform sash, medals, gun ports
 {float d=fabsf(dot(sub(q,P(14,34,0)),norm(v(.25f,.78f,.55f))));if(d<3.6f/U_&&q.x*U_>-26){s.c=d<2.2f/U_?v(.80f,.08f,.12f):BRA;s.d-=.02f;}}
 for(int i=0;i<3;i++){V m=P(33-i*2.5f,34-i*3,10+i*6);s=U(s,M(bone(q,add(m,P(-2,6,0)),m,2/U_,2.2f/U_),i==1?v(.2f,.6f,.3f):v(.25f,.35f,.8f),.3f));s=U(s,M(disc(q,add(m,P(1,-3,0)),norm(v(1,.1f,.4f)),3.6f/U_,1.1f/U_),BRA,1.8f));}
 for(int i=0;i<3;i++){V m=P(12-i*15,16-i*.5f,27.5f-i*1.2f);V n=norm(v(.06f-.12f*i,-.1f,1));s=U(s,M(torus(q,m,n,5.4f/U_,1.6f/U_),BRA,1.6f));s=U(s,M(bone(q,add(m,mul(n,-3/U_)),add(m,mul(n,7/U_)),3.2f/U_,3.6f/U_),v(.20f,.20f,.25f),1.2f));s=U(s,M(disc(q,add(m,mul(n,10.4f/U_)),n,2.3f/U_,.5f/U_),INKC,.1f));}
 // wings as arms with golden epaulettes
 for(int i=0;i<2;i++){float sd=i?-1:1;Arm a=arm(P(2,40,sd*25),sd,(i?A.l2:A.l1)*.9f+.1f,19,17);s=sleeve(s,q,a,8.5f,7,yc,1.4f,.10f);for(int k=-1;k<=2;k++){V up=norm(cross(v(0,0,1),a.d));V t=add(a.h,add(mul(a.d,(17-fabsf(k-.5f)*3)/U_),add(mul(up,(k*4.6f-2)/U_),v(0,0,sd*2/U_))));s=B(s,bone(q,add(a.h,mul(up,(k*2.4f-1)/U_)),t,4.6f/U_,2.6f/U_),yc,1.4f,.03f);}
  V e=add(a.s,P(0,7,sd*2));s=U(s,M(ell(q,e,P(11,3.6f,9)),BRA,1.6f));for(int k=0;k<9;k++){float an=k*.698f;V b=add(e,P(cosf(an)*10,-1,sinf(an)*8));s=U(s,M(bone(q,b,add(b,P(0,-6,0)),1.5f/U_,1.2f/U_),BRA,1.5f));}}
 // head on a thick neck, serrated beak, furious eyes, cap with an anchor
 s=B(s,bone(q,P(16,44,0),P(20,62,0),17/U_,16/U_),yc,1.5f,.14f);s=B(s,ell(q,P(20,72,0),P(20,18.5f,18)),yc,1.5f,.08f);for(int i=-1;i<=1;i+=2)s=B(s,ell(q,P(29,66,i*11),P(8,7,6)),yc,1.5f,.08f);
 float o=A.jaw*.62f+.05f;V h=P(30,67,0);V a=rotz(sub(q,h),-o*.35f),b=rotz(sub(q,h),o);
 S up=M(ell(a,P(15,2.5f,0),P(21,6.2f,14.5f)),O,1.6f);up=B(up,ell(a,P(30,4,0),P(8,4.6f,11)),O,1.6f,.08f);up.d=smax(up.d,-(a.y+1.2f/U_),.025f);for(int i=-1;i<=1;i+=2)up.d=smax(up.d,-ell(a,P(17,8.4f,i*4),P(3.4f,1.6f,1.4f)),.015f);
 S lo=M(ell(b,P(13,-4,0),P(19,5.0f,12.5f)),mul(O,.86f),1.6f);lo.d=smax(lo.d,b.y+2.6f/U_,.025f);
 for(int i=0;i<6;i++){float x=6+i*5.0f,z=13.2f*sqrtf(fmaxf(.05f,1-powf((x-14)/22,2)));for(int k=-1;k<=1;k+=2){up=tooth(up,a,P(x,-1,k*z*.9f),v(.05f,-1,0),4.6f+(i%2)*2,1.8f);if(i%2)lo=tooth(lo,b,P(x-1,-3,k*z*.8f),v(.05f,1,0),4.4f,1.6f);}}
 lo=U(lo,M(ell(b,P(12,-2.4f,0),P(15,2.4f,6.5f)),v(.84f,.20f,.28f),1.4f));s=U(s,up);s=U(s,lo);if(A.jaw>.05f){float cv=ell(q,P(33,65,0),P(9,4+8*A.jaw,11));if(-cv>s.d-.02f)s=M(smax(s.d,-cv,.01f),v(.22f,.02f,.06f),.4f);}
 for(int i=-1;i<=1;i+=2){V e=P(32,79,i*8.8f);s=eye(s,q,e,i>0?8.0f:6.8f,v(1,-.18f,i*.12f+.12f),v(.88f,.10f,.06f),yc,.38f,0);s=B(s,bone(q,P(40,82,i*2.2f),P(34,90,i*16),3.2f/U_,1.8f/U_),v(.34f,.20f,.04f),.5f,.03f);}
 {V c=rotz(sub(q,P(17,88,0)),-.10f-.03f*sinf(A.step));S k=M(ell(c,P(0,2,0),P(20,7,19)),NV,.5f);k=B(k,ell(c,P(-1,9,0),P(25,6.5f,24)),NV,.5f,.05f);k.d+=.008f*sinf(atan2f(c.z,c.x)*16);k=U(k,M(torus(c,P(0,1.5f,0),v(0,1,0),18.8f/U_,2.6f/U_),v(.90f,.90f,.92f),.6f));
  float vis=smax(ell(c,P(13,-1,0),P(18,4,17)),-(c.x-12/U_),.02f);k=U(k,M(fabsf(vis)-.8f/U_,INKC,2.f));k=U(k,M(disc(c,P(21.5f,7,0),norm(v(1,.2f,0)),4.4f/U_,1.4f/U_),BRA,1.8f));k=U(k,M(bone(c,P(23.4f,3.8f,0),P(23.4f,10,0),1/U_,1/U_),v(.95f,.2f,.15f),1));k=U(k,M(bone(c,P(23.4f,5,-2.6f),P(23.4f,5,2.6f),1/U_,1/U_),v(.95f,.2f,.15f),1));s=U(s,k);}
 return s;}
static S webbed(S s,V p,float base,V c){for(int i=0;i<2;i++){V f=foot(i),h=P(i?0:-6,base+6,i?-12:12);S l=M(bone(p,h,add(f,P(-4,6,0)),5/U_,4/U_),c,1.2f);l.d+=.012f*sinf(p.y*80);s=B(s,l.d,l.c,l.g,.05f);for(int k=-1;k<=1;k++){V t=add(f,P(17,1.8f,k*9));s=B(s,bone(p,add(f,P(-4,4,0)),t,3.4f/U_,2.2f/U_),c,1.2f,.03f);s=tooth(s,p,t,v(1,-.15f,0),4.5f,1.6f);if(k<1)s=B(s,tri(p,add(f,P(-4,3,0)),t,add(f,P(17,1.8f,(k+1)*9)),.022f),mul(c,.9f),1.2f,.02f);}s=B(s,bone(p,add(f,P(-4,4,0)),add(f,P(-12,2,0)),2.6f/U_,1.6f/U_),c,1.2f,.02f);}return s;}

static S professor(V p,V q){
 // dented pot with a mouth, soup boiling over, brain with goggles on a noodle neck
 float n=noi(mul(q,4));V st=mixv(v(.66f,.70f,.78f),RUSTC,cl((n-.64f)*6,0,.8f));float r=len(v(q.x,0,q.z))*U_,y=q.y*U_;
 float R=26+5.5f*sinf(cl(y/52,0,1)*2.6f);S s=M(smax((r-R)/U_,fabsf(y-26)/U_-26/U_,.10f)*.85f,st,1.5f);s.d+=(noi(mul(q,2.6f))-.5f)*.07f;
 s=U(s,M(torus(q,P(0,52,0),v(0,1,0),30/U_,3.4f/U_),st,1.6f));s=U(s,M(torus(q,P(0,12,0),v(0,1,0),29.4f/U_,1.6f/U_),BRA,1.5f));
 for(int i=-1;i<=1;i+=2){V c=P(-2,40,i*31);s=U(s,M(torus(q,add(c,P(0,0,i*4)),norm(v(0,1,i*.4f)),7/U_,2.4f/U_),v(.22f,.20f,.24f),.8f));}
 V SO={.96f,.60f,.10f};{float w=.03f*sinf(q.x*22+A.step*2)*sinf(q.z*20+A.step);S l=M(ell(q,P(0,51,0),P(30,8,30))+w,SO,1.8f);for(int i=0;i<7;i++){float a=i*.9f+.3f;float L=8+i*5%13;V b=P(cosf(a)*31,54,sinf(a)*31);l=B(l,bone(q,b,add(b,P(cosf(a)*2.5f,-L,sinf(a)*2.5f)),4/U_,2.6f/U_),SO,1.8f,.05f);l=B(l,sph(q,add(b,P(cosf(a)*2.8f,-L-1,sinf(a)*2.8f)),3.4f/U_),SO,1.8f,.03f);}
  for(int i=0;i<6;i++){float a=i*1.1f+.2f;V c=P(cosf(a)*22,58+2*sinf(A.step*2+i),sinf(a)*22);if(i%2)l=U(l,M(sph(q,c,(3+i%3)/U_),mixv(SO,WHI,.35f),2.f));else l=U(l,M(torus(q,c,norm(v(cosf(a*2),1,sinf(a))),4/U_,1.5f/U_),v(.98f,.88f,.55f),1.2f));}
  l=U(l,M(ell(q,P(24,59,-14),P(6,3,6)),v(.92f,.40f,.10f),1.f));s=U(s,l);}
 {float j=3+9*A.jaw;V m=P(29,25,0);s=B(s,ell(q,P(27,25,0),P(6,7+j,23)),st,1.5f,.06f);float cv=ell(q,m,P(16,3+j,19.5f));if(-cv>s.d-.02f)s=M(smax(s.d,-cv,.02f),v(.22f,.03f,.05f),.5f);s=U(s,M(ell(q,P(25,20-j*.6f,0),P(13,3.4f,10)),v(.84f,.22f,.30f),1.4f));
  for(int i=0;i<8;i++){float z=-16+i*4.6f;float c=sqrtf(fmaxf(.05f,1-z*z/400));s=tooth(s,q,P(28.5f*sqrtf(1-z*z/1900),25+(3+j)*c-.5f,z),v(.06f,-1,0),6.5f+(i%2)*3,2.4f);if(i%2)s=tooth(s,q,P(28.5f*sqrtf(1-z*z/1900),25-(3+j)*c+.5f,z),v(.06f,1,0),6.5f,2.3f);}}
 // arms of flexible steel with a ladle and a whisk
 for(int i=0;i<2;i++){float sd=i?-1:1;Arm a=arm(P(0,38,sd*32),sd,i?A.l2:A.l1,20,20);S t=M(bone(q,a.s,a.e,5/U_,4.6f/U_),STEEL,1.6f);t=B(t,bone(q,a.e,a.h,4.6f/U_,4.6f/U_),STEEL,1.6f,.05f);t.d+=.016f*sinf(len(sub(q,a.s))*78);s=U(s,t);s=U(s,M(sph(q,a.h,6/U_),BRA,1.5f));V e=add(a.h,mul(a.d,16/U_));s=U(s,M(bone(q,a.h,e,2.2f/U_,2/U_),STEEL,1.6f));V up=norm(cross(v(0,0,1),a.d));
  if(!i){V c=add(e,mul(a.d,8/U_));float l=fabsf(sph(q,c,9/U_))-1.1f/U_;l=smax(l,dot(sub(q,c),up)-1/U_,.01f);s=U(s,M(l,STEEL,1.8f));s=U(s,M(smax(sph(q,c,8.4f/U_),dot(sub(q,c),up)+1.5f/U_,.02f),SO,1.8f));}
  else for(int k=0;k<4;k++){float an=k*.785f;V sd2=add(mul(up,cosf(an)),v(0,0,sinf(an)));V c=add(e,mul(a.d,11/U_));V w=sub(q,c);float x=dot(w,a.d)/1.5f,yy=dot(w,sd2),z=len(sub(w,add(mul(a.d,dot(w,a.d)),mul(sd2,yy))));s=U(s,M((len(v(sqrtf(x*x+yy*yy)-7.6f/U_,z,0))-.9f/U_)*.8f,STEEL,1.8f));}}
 // the thinking part
 V H=P(3+3*sinf(A.tilt*4),82+1.5f*sinf(A.step),0);s=B(s,bone(q,P(0,54,0),H,10/U_,10/U_),v(.96f,.84f,.56f),1.f,.05f);V BR={.93f,.46f,.54f};
 S h=M(ell(q,add(H,P(-2,8,0)),P(24,20,22)),BR,1.4f);V w=sub(q,H);float wv=sinf(w.x*9+7*noi(mul(w,2.8f)))+sinf(w.y*11+7*noi(add(mul(w,2.8f),v(5,2,1))));float g=cl(fabsf(wv)*1.2f,0,1);h.d+=.11f*(1-g)*(1-g);h.c=mixv(v(.46f,.08f,.20f),BR,g);h.d+=.08f*expf(-powf(w.z*8,2))*(w.y>.1f);
 S f=M(ell(q,add(H,P(12,-7,0)),P(14,10,16)),v(.94f,.66f,.50f),.6f);f=B(f,bone(q,add(H,P(24,-4,0)),add(H,P(33,-9,0)),4.6f/U_,5/U_),v(.93f,.48f,.38f),.9f,.05f);h=B(h,f.d,f.c,f.g,.05f);s=U(s,h);
 for(int i=-1;i<=1;i+=2){V e=add(H,P(20,2,i*9));s=U(s,M(bone(q,add(e,P(-9,0,0)),add(e,P(2,0,0)),9.4f/U_,9/U_),v(.30f,.20f,.14f),.5f));s=eye(s,q,add(e,P(5,0,0)),i>0?8.6f:7.2f,v(1,-.15f,.15f),v(.10f,.62f,.50f),v(.94f,.60f,.46f),.22f,0);s=U(s,M(torus(q,add(e,P(7,0,0)),norm(v(1,0,i*.1f)),9.4f/U_,2/U_),BRA,1.7f));
  for(int k=0;k<5;k++){V b=add(H,P(26,-13,i*(2+k*1.0f)));s=B(s,bone(q,b,add(b,P(2-k*.5f,-3-k*.6f+(k==4)*5,i*(8+k*1.6f))),2/U_,.8f/U_),WHI,.2f,.02f);V c=add(H,P(-8,2-k*3,i*20));s=B(s,bone(q,c,add(c,P(-6-k*1.5f,6-k*3,i*(8+k%2*4))),3/U_,.9f/U_),WHI,.2f,.03f);}}
 return s;}

static S queen(V p,V q){
 float y=q.y*U_;float dr=noi(v(q.x*3,0,q.z*3));V W=mixv(WAXC,v(.70f,.36f,.06f),cl((noi(mul(q,3.4f))-.55f)*4,0,.8f));
 // flowing gown of wax: rings of drips over each other
 S s=M(ell(q,P(-4,8,0),P(52,20,42)),W,1.5f);s.d=smax(s.d,-(q.y-0),.02f);s=B(s,ell(q,P(-2,30,0),P(31,30,29)),W,1.5f,.30f);s=B(s,ell(q,P(1,60,0),P(20,24,20)),W,1.5f,.22f);
 float an=atan2f(q.z,q.x);for(int k=0;k<3;k++){float Y=16+k*17+5*sinf(an*(5+k)+k)+3*sinf(an*11+k*2);float h=(y-Y)/6;s.d-=.045f*cl(h,0,1)*cl((60-y)/20,0,1);if(h>0&&h<.25f)s.c=mul(s.c,.72f);}
 s.d+=.014f*(dr-.5f);
 for(int i=0;i<9;i++){float a=i*.698f+.2f;float L=6+(i*7%5)*3+2*sinf(A.step+i);V b=P(cosf(a)*29,30,sinf(a)*27);s=B(s,bone(q,b,add(b,P(cosf(a)*5,-L,sinf(a)*5)),4.2f/U_,3/U_),W,1.6f,.07f);s=B(s,sph(q,add(b,P(cosf(a)*5.4f,-L-1,sinf(a)*5.4f)),3.8f/U_),v(.98f,.74f,.24f),1.8f,.03f);}
 // necklace of hearing-aid batteries and a brooch
 for(int i=0;i<9;i++){float a=-1.25f+i*.3125f;V c=P(cosf(a)*21+2,49-7*cosf(a*1.1f),sinf(a)*20);s=U(s,M(ell(q,c,P(3.2f,3.2f,3.2f)),i%2?v(.90f,.92f,.96f):v(.55f,.20f,.75f),1.9f));}
 s=U(s,M(ell(q,P(25,37,0),P(4,6.5f,5.4f)),v(.80f,.10f,.35f),2.f));s=U(s,M(torus(q,P(25,37,0),v(1,0,0),6.4f/U_,1.5f/U_),BRA,1.7f));
 // ears like wings
 for(int i=-1;i<=1;i+=2){float fl=.12f*sinf(A.step*2)+.25f*A.wave*.4f;V b=P(-4,58,i*17);V n=norm(v(.72f,.05f,i*-.55f+fl));V d=norm(v(-.25f,.45f+fl,i*1.f));d=norm(sub(d,mul(n,dot(d,n))));V u=norm(cross(n,d));V w=sub(q,add(b,mul(d,21/U_)));float x=dot(w,d)*U_,z=dot(w,u)*U_,t=dot(w,n)*U_;float e=sqrtf(x*x/(24.f*24)+z*z/(18.f*18));float shell=smax((e-1)*17/U_,fabsf(t-6*e*e)/U_-3/U_,.05f)*.7f;V EA=mixv(v(.92f,.50f,.46f),v(.98f,.70f,.60f),cl(e,0,1));shell-=.05f*expf(-powf((e-.92f)*9,2));shell+=.06f*expf(-powf((e-.62f+.12f*sinf(atan2f(z,x)*1.0f))*9,2));if(e<.30f)EA=v(.45f,.10f,.14f);s=B(s,shell,EA,.9f,.05f);if(i>0||1)s=U(s,M(torus(q,add(b,add(mul(d,20/U_),mul(u,(i>0?-1:1)*-20/U_))),d,4/U_,1.2f/U_),BRA,1.8f));}
 // arms with claws
 for(int i=0;i<2;i++){float sd=i?-1:1;Arm a=arm(P(6,46,sd*20),sd,i?A.l2:A.l1,17,18);s=sleeve(s,q,a,7,5.4f,W,1.5f,.10f);s=U(s,M(torus(q,add(a.h,mul(a.d,-2/U_)),a.d,5.6f/U_,1.7f/U_),BRA,1.8f));s=hand(s,q,a,sd,.95f,W,v(.85f,.08f,.25f),.8f);}
 // face: brows, lashes, painted lips
 s=B(s,ell(q,P(8,74,0),P(19,16,18)),W,1.5f,.10f);s=B(s,ell(q,P(17,62,0),P(12,9,14)),W,1.5f,.08f);s=B(s,bone(q,P(26,72,0),P(31,68,0),3.2f/U_,4/U_),W,1.5f,.04f);
 for(int i=-1;i<=1;i+=2){V e=P(22,78,i*8.8f);s=eye(s,q,e,i>0?7.8f:6.6f,v(1,-.1f,.12f),v(.50f,.14f,.72f),v(.62f,.24f,.62f),.42f,0);for(int k=0;k<5;k++){float a=(k-2)*.34f;V b=add(e,P(6.0f,5.2f,i*(sinf(a)*7.6f)));s=U(s,M(bone(q,b,add(b,P(4.4f,5+cosf(a)*2,i*sinf(a)*5+i*1)),1/U_,.3f/U_),INKC,.8f));}
  s=B(s,bone(q,P(26,88,i*3),P(20,94-A.jaw*2,i*17),2.4f/U_,1.2f/U_),v(.36f,.12f,.08f),.5f,.03f);s=B(s,ell(q,P(25,66,i*13),P(4,4,4)),v(.96f,.44f,.30f),1.4f,.06f);}
 {float j=1.5f+8*A.jaw;V m=P(27,58-j*.4f,0);V LI={.86f,.06f,.18f};float o=ell(q,m,P(9,4.4f+j,12.5f));s=B(s,o,LI,1.9f,.03f);float cv=ell(q,add(m,P(7,0,0)),P(12,.8f+j,9.2f));if(-cv>s.d-.02f)s=M(smax(s.d,-cv,.012f),v(.24f,.02f,.07f),.5f);for(int i=0;i<6;i++){float z=-7+i*2.8f;float c=sqrtf(1-z*z/90);s=tooth(s,q,P(33-fabsf(z)*.2f,m.y*U_+(.8f+j)*c,z),v(0,-1,0),4.4f+(i%2)*2.4f,1.7f);if(i%2)s=tooth(s,q,P(33-fabsf(z)*.2f,m.y*U_-(.8f+j)*c,z),v(0,1,0),4.6f,1.6f);}}
 // crown of cotton swabs
 s=U(s,M(torus(q,P(2,90,0),norm(v(-.10f,1,0)),13/U_,2.8f/U_),BRA,1.8f));for(int i=0;i<7;i++){float a=i*.8976f+.45f;V b=P(2+cosf(a)*13,91,sinf(a)*13),t=P(2+cosf(a)*(21+2*sinf(A.step+i)),110,sinf(a)*21);s=U(s,M(bone(q,b,t,1.4f/U_,1.4f/U_),v(.35f,.65f,.95f),1.2f));V d=norm(sub(t,b));s=U(s,M(bone(q,t,add(t,mul(d,4/U_)),3.4f/U_,3.0f/U_)+.03f*(noi(mul(q,14))-.5f),mixv(WHI,WAXC,i%3==0?.45f:.0f),.1f));s=U(s,M(sph(q,P(2+cosf(a+.45f)*14.6f,90.4f,sinf(a+.45f)*14.6f),2/U_),i%2?v(.85f,.1f,.25f):v(.2f,.7f,.4f),2.f));}
 return s;}

static S potato(V p,V q){
 float n=noi(mul(q,2.4f)),f=noi(mul(q,13));V c=mixv(POT,v(.50f,.32f,.16f),cl((n-.5f)*3,0,1));c=mixv(c,v(.86f,.68f,.42f),cl((f-.66f)*4,0,.6f));
 S s=M(ell(q,P(-4,36,0),P(39,38,40)),c,.35f);s=B(s,ell(q,P(6,60,-3),P(30,27,31)),c,.35f,.25f);s=B(s,ell(q,P(-18,30,10),P(24,24,26)),c,.35f,.2f);s=B(s,ell(q,P(16,24,0),P(27,20,31)),c,.35f,.16f);
 s.d+=(noi(mul(q,2.2f))-.5f)*.16f+(noi(mul(q,7))-.5f)*.035f;
 static const float ey[8][3]={{-20,66,24},{10,44,38},{-28,44,30},{-6,20,38},{2,82,18},{-34,62,8},{24,40,-30},{-14,48,39}};
 for(int i=0;i<8;i++){V e=P(ey[i][0],ey[i][1],ey[i][2]);V m=norm(sub(e,P(-2,42,0)));float d=sph(q,e,6/U_);s.d+=.10f*expf(-powf(fmaxf(d,0)*16,2))*(d<.12f);s.c=mixv(s.c,v(.34f,.18f,.10f),cl(.8f-fmaxf(d,0)*14,0,.8f));V t=add(e,mul(m,13/U_));V k=add(t,P(1,7+2*sinf(A.step+i),0));s=B(s,bone(q,sub(e,mul(m,4/U_)),t,2.2f/U_,1.6f/U_),v(.62f,.72f,.30f),.6f,.03f);s=B(s,bone(q,t,k,1.6f/U_,1.1f/U_),v(.56f,.80f,.24f),.6f,.02f);s=U(s,M(ell(q,add(k,P(2.5f,1,0)),P(4,1.4f,2.4f)),v(.40f,.78f,.18f),.8f));s=U(s,M(ell(q,add(k,P(-2.5f,1.6f,0)),P(4,1.4f,2.4f)),v(.48f,.86f,.22f),.8f));}
 // gnarled roots for arms
 for(int i=0;i<2;i++){float sd=i?-1:1;Arm a=arm(P(2,52,sd*34),sd,i?A.l2:A.l1,22,21);S t=M(bone(q,a.s,a.e,10/U_,6.4f/U_),ROOT,.25f);t=B(t,sph(q,a.e,8/U_),ROOT,.25f,.05f);t=B(t,bone(q,a.e,a.h,6.4f/U_,8/U_),ROOT,.25f,.05f);t.d+=.045f*(ridge(v(q.x*2,q.y*2,q.z*2),3)-.5f);s=B(s,t.d,t.c,t.g,.12f);V b=add(a.e,P(-6,-8,sd*4));s=B(s,bone(q,a.e,b,3/U_,.8f/U_),ROOT,.25f,.04f);s=hand(s,q,a,sd,1.25f,ROOT,v(.84f,.76f,.50f),.6f);}
 // heavy brow, sunken eyes, broken grin, beard of roots
 V BRW=mul(c,.72f);for(int i=-1;i<=1;i+=2){s=B(s,bone(q,P(36,68,i*3),P(30,77,i*24),6.4f/U_,4/U_),BRW,.35f,.08f);V e=P(33,63,i*12);s=eye(s,q,e,i>0?8.4f:7,v(1,-.12f,.15f),v(.92f,.14f,.05f),BRW,.36f,0);s=B(s,ell(q,P(35,51,i*15),P(7,5,8)),c,.35f,.06f);}
 s=B(s,ell(q,P(40,55,0),P(7,6,8)),mixv(c,v(.70f,.32f,.18f),.5f),.6f,.06f);
 {float j=2+10*A.jaw;V m=P(38,37-j*.35f,0);s=B(s,ell(q,P(33,36-j*.4f,0),P(9,7+j,24)),c,.35f,.08f);float cv=ell(q,m,P(15,2.5f+j,20));if(-cv>s.d-.02f)s=M(smax(s.d,-cv,.025f),v(.18f,.03f,.05f),.5f);s=U(s,M(ell(q,P(31,31-j,0),P(12,3.2f,9)),v(.78f,.20f,.26f),1.3f));
  static const float tz[7]={-15,-10.5f,-5,1,6.5f,11,15.5f};for(int i=0;i<7;i++){float z=tz[i],x=41-z*z*.036f,k=sqrtf(1-z*z/420);s=tooth(s,q,P(x,m.y*U_+(2+j)*k,z),norm(v(.05f,-1,(i%3-1)*.15f)),7+(i*5%3)*2.6f,2.8f);if(i%2==0)s=tooth(s,q,P(x,m.y*U_-(2+j)*k,z+1),norm(v(.05f,1,(i%3-1)*.12f)),i==2?13:8,2.9f);}
  for(int i=0;i<7;i++){V b=P(33-fabsf(i-3)*1.5f,24-j,(i-3)*5.4f);s=B(s,bone(q,b,add(b,P(4+sinf(A.step+i)*2,-12-(i*3%4)*2.5f,(i-3)*1.2f)),2.8f/U_,.7f/U_),ROOT,.25f,.05f);}}
 // crown: a rusty ring of forks
 s=U(s,M(torus(q,P(3,86,-2),norm(v(-.06f,1,.03f)),17/U_,3/U_),mixv(BRA,RUSTC,noi(mul(q,8))*.7f),1.3f));for(int i=0;i<6;i++){float a=i*1.0472f+.3f;V b=P(3+cosf(a)*17,87,-2+sinf(a)*17),t=add(b,P(cosf(a)*3,9,sinf(a)*3));s=U(s,M(bone(q,b,t,1.7f/U_,2.6f/U_),STEEL,1.5f));V sd=v(-sinf(a),0,cosf(a));for(int k=-1;k<=1;k++)s=U(s,M(bone(q,add(t,mul(sd,k*2.6f/U_)),add(t,add(mul(sd,k*3/U_),P(cosf(a)*2,9,sinf(a)*2))),1.1f/U_,.4f/U_),STEEL,1.6f));}
 return s;}
static S rootlegs(S s,V p,float base){for(int i=0;i<2;i++){V f=foot(i),h=P(i?0:-4,base+8,i?-18:18),k=add(mixv(h,f,.5f),P(5,1,0));S l=M(bone(p,h,k,11/U_,8/U_),ROOT,.25f);l=B(l,bone(p,k,add(f,P(-1,6,0)),8/U_,6.4f/U_),ROOT,.25f,.05f);l.d+=.04f*(ridge(mul(p,2),3)-.5f);for(int j=-1;j<=1;j++){V t=add(f,P(15-fabsf(j)*2,2.6f,j*8));l=B(l,bone(p,add(f,P(0,5,j*2)),t,4.6f/U_,2.6f/U_),ROOT,.25f,.04f);l=B(l,bone(p,t,add(t,P(6,-1.4f,j*3)),2.4f/U_,.6f/U_),ROOT,.25f,.02f);}l=B(l,bone(p,add(f,P(-2,5,0)),add(f,P(-13,1.6f,0)),4/U_,.9f/U_),ROOT,.25f,.04f);s=B(s,l.d,l.c,l.g,.05f);}return s;}

S scene(V p){
 static const float hip[6]={18,20,12,16,0,14};float base=hip[KIND]+A.bob;
 V q=rotz(sub(p,P(0,base,0)),-A.tilt);q.y/=A.sq;float w=1/(1+(1-A.sq)*.38f);q.x*=w;q.z*=w;
 // the whole figure fits into this ball; far away its distance is enough
 float far_=sph(p,P(0,base+50*A.sq,0),92/U_);if(far_>.6f)return M(far_,WHI,0);
 S s=KIND==0?horst(p,q):KIND==1?locher(p,q):KIND==2?duck(p,q):KIND==3?professor(p,q):KIND==4?queen(p,q):potato(p,q);
 if(A.wreck>0){float cr=ridge(add(q,v(3,1,2)),2.6f+A.wreck*.25f);float k=cl((cr-(1-.022f*A.wreck))*40,0,1);s.d+=.05f*k;s.c=mixv(s.c,v(.06f,.03f,.05f),k);}
 s.d*=fminf(A.sq,1)*.82f;
 if(KIND==0)s=horstlegs(s,p,base);if(KIND==1)s=suitlegs(s,p,base,mul(CLO,.75f),v(.16f,.09f,.07f));if(KIND==2)s=webbed(s,p,base,v(.96f,.42f,.06f));if(KIND==3)s=suitlegs(s,p,base,v(.86f,.86f,.84f),v(.70f,.20f,.16f));if(KIND==5)s=rootlegs(s,p,base);
 for(int i=0;i<(int)(A.wreck*2);i++){float a=i*2.4f+A.wreck*.5f,r=(30+A.wreck*6+(i%3)*5);V c=P(cosf(a)*r*.6f+8,base+48+sinf(a)*r*.75f,cosf(a*1.7f)*r*.8f);V u=rotz(roty(sub(p,c),a),a*2);s=U(s,M(box(u,P(0,0,0),P(4.5f-(i%3),3.2f,2.6f),.02f),KIND==5?POT:KIND==4?WAXC:KIND==2?v(.98f,.74f,.08f):i%2?STEEL:REDC,1.f));}
 return s;}
// One picture per line on stdin: kind, width, height, turn of the camera and the pose.
int main(int c,char**a){int W,H,n=0;float yaw,z=atof(a[2]);
 while(scanf("%d %d %d %f",&KIND,&W,&H,&yaw)==4){float*f=(float*)&A;for(unsigned i=0;i<sizeof(A)/sizeof(float);i++)if(scanf("%f",f+i)!=1)return 1;
  char out[600];snprintf(out,600,"%s%03d",a[1],n++);render(out,W*z,H*z,0,(H/2-4)/U_,U_*z,yaw,.07f);}return 0;}
