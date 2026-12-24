#include "parts.h"
// All ordinary enemies. Lengths are sprite pixels, the front of a creature points to +x.
static float T;static int KIND;
// Expression of the actions: extra opening of the mouth, eyelids (negative = torn open), then the
// whole body: lean to the back, stretch along x and y, push to the front.
static float GAPE,LIDS,LEAN,WIDE_=1,HIGH=1,PUSH;
static S look(S s,V p,V e,float r,V l,V iris,V skin,float lid,float tilt){return eye(s,p,e,r,l,iris,skin,cl(lid+LIDS,.02f,.96f),tilt);}
#define eye look

static S clockbat(V p){
 float up=sinf(T);V o=P(0,-up*2.5f,0),q=sub(p,o),ax=norm(v(1,-.02f,.0f));
 float rust=noi(mul(q,7));V met=mixv(v(.70f,.20f,.13f),v(.42f,.20f,.12f),cl((rust-.5f)*5,0,1));
 S s=M(disc(q,P(0,0,0),ax,14.5f/U_,6.5f/U_),met,.7f);s=B(s,ell(q,P(-5,0,0),P(7,13,13)),met,.7f,.05f);
 s.d+=(noi(mul(q,9))-.5f)*.02f;
 s=U(s,M(disc(q,P(6.2f,0,0),ax,11.8f/U_,1.2f/U_),mixv(v(.93f,.84f,.60f),v(.60f,.42f,.22f),cl(noi(mul(q,6))*1.6f-.7f,0,1)),.3f));
 s=U(s,M(torus(q,P(7,0,0),ax,12.8f/U_,1.9f/U_),BRA,1.2f));
 for(int k=0;k<12;k++){float a=k*.5236f;V c=P(7.4f,sinf(a)*10.2f,cosf(a)*10.2f);s=U(s,M(box(p,add(o,c),P(.5f,.8f,.8f),.005f),INKC,.2f));}
 // hands of the clock are the brows
 s=eye(s,q,P(5.8f,2.8f,4.6f),4.3f,v(1,-.1f,.1f),v(.85f,.10f,.08f),v(.80f,.62f,.38f),.36f,-.5f*0);s=eye(s,q,P(5.8f,3.0f,-4.4f),3.5f,v(1,-.1f,.1f),v(.85f,.10f,.08f),v(.80f,.62f,.38f),.42f,0);
 s=U(s,M(bone(q,P(9.8f,4.4f,.6f),P(9.6f,9.0f,8.2f),1.2f/U_,.6f/U_),INKC,.8f));s=U(s,M(bone(q,P(9.8f,4.4f,-.6f),P(9.6f,8.2f,-7.0f),1.2f/U_,.6f/U_),INKC,.8f));
 {float m=2.2f+1.4f*sinf(T*2)+GAPE*.6f;V c=P(7.5f,-5.2f,0);float cav=ell(q,c,P(5,m+1,7.4f));if(-cav>s.d-.02f)s=M(smax(s.d,-cav,.01f),v(.24f,.02f,.06f),.5f);
  for(int i=0;i<6;i++){float z=-5.6f+i*2.25f;s=tooth(s,q,P(7.6f,-5.0f+m*.95f,z),v(.1f,-1,0),2.8f+(i%3),1.15f);if(i%2)s=tooth(s,q,P(7.6f,-5.6f-m,z+1),v(.1f,1,0),3.0f,1.1f);}}
 // bells with a hammer in between
 for(int i=-1;i<=1;i+=2){V b=P(0,14.5f,i*8);V n=norm(v(0,1,i*.55f));s=U(s,M(bone(q,P(0,11,i*6),b,1.2f/U_,1.2f/U_),STEEL,1));float bell=smax(sph(q,b,5.6f/U_),-dot(sub(q,b),n),.012f);s=U(s,M(bell,BRA,1.4f));s=U(s,M(sph(q,add(b,mul(n,5.8f/U_)),1.2f/U_),STEEL,1.2f));}
 {V h=P(0,20,3.6f*sinf(T*3));s=U(s,M(bone(q,P(0,12,0),h,.9f/U_,.9f/U_),STEEL,1.2f));s=U(s,M(sph(q,h,2.2f/U_),STEEL,1.2f));}
 // bat wings: arm, fingers and skin between them
 V MEM={.44f,.16f,.50f},BON2={.34f,.12f,.38f};
 for(int i=-1;i<=1;i+=2){float f=up*13;V a=P(-3,3,i*11),b=P(-6,13+f*.5f,i*24),t1=P(-3,10+f*1.5f,i*41),t2=P(-7,-3+f*.9f,i*36),t3=P(-9,-9+f*.35f,i*24),r=P(-4,-7,i*11);
  s=B(s,bone(q,a,b,2.6f/U_,1.7f/U_),BON2,.3f,.02f);V t[3]={t1,t2,t3};for(int k=0;k<3;k++)s=U(s,M(bone(q,b,t[k],1.3f/U_,.5f/U_),BON2,.4f));
  float m=tri(q,b,t1,t2,.010f);m=fminf(m,tri(q,b,t2,t3,.010f));m=fminf(m,tri(q,b,t3,a,.010f));m=fminf(m,tri(q,a,t3,r,.010f));m+=.010f*(noi(mul(q,12))-.5f);
  float ve=ridge(q,8);S w=M(m,mixv(MEM,v(.80f,.30f,.44f),ve>.88f?.6f:.0f),.25f);s=B(s,w.d,w.c,w.g,.012f);s=tooth(s,q,b,norm(v(.4f,1,0)),4.5f,1.2f);}
 for(int i=-1;i<=1;i+=2){V k=P(1,-17+up,i*5);s=B(s,bone(q,P(0,-12,i*5),k,1.8f/U_,1.3f/U_),v(.86f,.58f,.18f),.3f,.02f);s=talon(s,q,k,v(.86f,.58f,.18f));}
 return s;}

static S dentures(V p){
 float gap=.10f+.34f*(.5f+.5f*sinf(T*2))+GAPE*.07f;V o=P(0,26+1.5f*fabsf(sinf(T)),0),q=sub(p,o);
 V GUMD={.62f,.12f,.24f};S s=M(9,GUMC,0);
 for(int j=0;j<2;j++){ // lower and upper half turn around the hinge at the back
  V h=P(-15,3,0),w=rotz(sub(q,h),j?-gap:gap*.35f);w=add(w,h);float sg=j?1:-1;
  float R=17;V c=P(-3,sg*7+2,0);V u=sub(w,c);
  float ho=sqrtf(u.x*u.x*1.0f+u.z*u.z*1.25f)-R*.86f/U_;float rim=smax(fabsf(ho)-4.6f/U_,fabsf(u.y)-5.2f/U_,.07f);
  float pal=ell(w,add(c,P(-1,sg*3.4f,0)),P(17,j?9:5.5f,14));pal=smax(pal,-sg*(u.y-sg*.2f/U_),.03f);
  S g=M(rim,GUMC,1.1f);g=B(g,pal,mixv(GUMC,GUMD,.25f),1.1f,.05f);
  g.d+=.010f*(noi(mul(w,8))-.5f);float ve=ridge(add(w,v(0,j,0)),5);if(ve>.93f)g.c=mixv(g.c,GUMD,.7f);
  g.d=smax(g.d,-smax(sph(w,P(-22,2,0),8/U_),0,.02f),.03f);s=U(s,g);
  for(int k=-5;k<=5;k++){float a=k*.262f;V n=v(cosf(a),0,sinf(a)*.9f);V t=add(P(-3,0,0),mul(n,R*.96f/U_));t.y=(2-sg*.2f)/U_+sg*2.0f/U_;float wd=fabsf(k)<2?2.35f:fabsf(k)<4?2.0f:2.4f;float ht=(k==2&&j==0)?3.0f:5.6f+(fabsf(k)==2?1.2f:0);
   V m=sub(w,t);float al=dot(m,n),sd=m.x*-n.z/.95f+m.z*n.x;float d=smax(smax(fabsf(al)-1.7f/U_,fabsf(sd)-wd/U_,.02f),smax(-sg*m.y-ht/U_,sg*m.y-2.4f/U_,.02f),.025f);
   if(k==1&&j==0)continue;V tc=mixv(BONE,v(.98f,.96f,.88f),.5f);tc=mixv(tc,v(.62f,.44f,.18f),cl(.25f+sg*m.y*9,0,.75f));if(k==-2&&j)tc=v(1.f,.72f,.12f);s=B(s,d,tc,k==-2&&j?1.6f:1.1f,.008f);}
  if(j){V HK=GUMC;V e1=rotz(sub(add(P(1,19,8),P(0,0,0)),h),gap);e1=add(e1,h);V e2=rotz(sub(P(3,18.5f,-6),h),gap);e2=add(e2,h);s=B(s,sph(q,e1,6.4f/U_),HK,1.f,.06f);s=B(s,sph(q,e2,5.4f/U_),HK,1.f,.06f);s=eye(s,q,add(e1,P(1.5f,1,1)),5.0f,v(1,-.15f,.25f),v(.35f,.62f,.10f),HK,.40f,-.2f);s=eye(s,q,add(e2,P(1.5f,.8f,.5f)),4.2f,v(1,-.15f,.25f),v(.35f,.62f,.10f),HK,.30f,.2f);}
  else{S t=M(ell(w,P(-1,-1.5f,0),P(13,2.6f,7)),v(.80f,.22f,.30f),1.2f);t.d+=.012f*expf(-powf(w.z*18,2));s=U(s,t);}}
 V CH={.93f,.66f,.20f};for(int i=0;i<2;i++){float ph=T+i*3.1416f;float x=-cosf(ph)*11,l=fmaxf(0,sinf(ph))*8;V hip=P(-3,17,i?-6:6),kn=P(-7+x*.35f,11+l*.4f,i?-7:7),ft=P(-1+x,2.6f+l,i?-7:7);
  s=B(s,sph(p,hip,4.2f/U_),FLESH,.4f,.05f);s=B(s,bone(p,hip,kn,3.2f/U_,1.8f/U_),CH,.3f,.03f);s=B(s,sph(p,kn,2.3f/U_),CH,.3f,.02f);S lg=M(bone(p,kn,ft,1.6f/U_,1.5f/U_),CH,.3f);lg.d+=.007f*sinf(p.y*150);s=B(s,lg.d,lg.c,lg.g,.012f);s=talon(s,p,ft,CH);}
 return s;}

static S eyeball(V p){
 V c=P(3,17,0),q=sub(p,c);float r=16.5f/U_;V f=norm(v(cosf(T),-sinf(T),.38f));V n=norm(q);float a=dot(n,f);
 V col=v(.95f,.91f,.82f);V rq=rotz(q,T);float v1=ridge(add(mul(rq,1),v(2,5,1)),6.0f),v2=ridge(add(mul(rq,1),v(7,1,3)),11);
 float deep=cl(.75f-a,0,1);col=mixv(col,v(.90f,.50f,.42f),deep*.45f);if(a<.74f){if(v1>.90f)col=v(.72f,.08f,.10f);else if(v2>.94f)col=v(.84f,.26f,.22f);}
 float d=sph(p,c,r);if(a>.76f){float an=atan2f(dot(n,norm(cross(f,v(0,0,1)))),dot(n,norm(cross(f,cross(f,v(0,0,1))))));float st=.5f+.5f*sinf(an*17+4*noi(mul(n,5)));col=mixv(v(.60f,.26f,.04f),v(1.f,.74f,.14f),st*(.4f+.6f*cl((a-.76f)*9,0,1)));if(a<.79f)col=v(.22f,.09f,.03f);if(a>.925f)col=v(.02f,.01f,.02f);d-=.03f*cl((a-.76f)*4.5f,0,1);}
 if(a<.74f)d-=.012f*cl((v1-.84f)*8,0,1);S s=M(d,col,1.6f);
 // torn muscles and the optic nerve trailing behind
 for(int i=0;i<5;i++){float an=i*1.257f+T*.0f;V b=add(c,P(-13,sinf(an)*8.5f,cosf(an)*8.5f)),e=add(b,P(-7-2*sinf(T+i),sinf(an)*3+1.5f*sinf(T*2+i),cosf(an)*2));s=B(s,bone(p,b,e,2.8f/U_,.7f/U_),FLESH,.9f,.05f);}
 V l=add(c,P(-14,0,0));for(int i=1;i<=6;i++){V e=add(c,P(-14-i*3.4f,-1.2f*i*.6f+sinf(T*2-i*.9f)*(1+i*.75f),0));S t=M(bone(p,l,e,(3.4f-i*.28f)/U_,(3.2f-i*.28f)/U_),mixv(GUMC,FLESH,.5f),1.f);s=B(s,t.d,t.c,t.g,.03f);l=e;}
 for(int i=-1;i<=1;i++)s=B(s,bone(p,l,add(l,P(-4,i*3,i*2)),1.2f/U_,.4f/U_),v(.95f,.62f,.40f),1.f,.02f);
 return s;}

static S coffee(V p){
 float w=sinf(T);float hop=1.4f*fabsf(cosf(T));V o=P(0,8+hop,0);V q=rotz(sub(p,o),.06f*w);
 float n=noi(mul(q,6)),f=noi(mul(q,16));V red=mixv(v(.78f,.10f,.10f),v(.46f,.22f,.12f),cl((n-.58f)*7,0,1));float gl=n>.62f?.2f:1.3f;
 S s=M(box(q,P(0,21,0),P(13,17,13),.10f),red,gl);s=B(s,box(q,P(-2,37,0),P(12,4,12),.07f),STEEL,1.3f,.02f);s.d+=(noi(mul(q,5))-.5f)*.035f;
 for(int i=0;i<4;i++){s=U(s,M(box(q,P(-9+i*0,4+0,0),P(5,1,13.6f),.01f),STEEL,1.f));}
 // the brewing bay is a mouth, the filter holder its upper teeth, the drip tray a lip
 float jaw=1.2f+1.2f*sinf(T*2)+GAPE*.7f;float cav=box(q,P(12,12-jaw*.3f,0),P(9,6.5f+jaw,9.2f),.05f);if(-cav>s.d-.02f)s=M(smax(s.d,-cav,.02f),v(.16f,.03f,.05f),.4f);
 s=B(s,box(q,P(14,4-jaw,0),P(6.5f,1.8f,11.5f),.035f),STEEL,1.3f,.015f);s=U(s,M(ell(q,P(13,7-jaw,0),P(7,1.8f,5.5f)),v(.42f,.20f,.08f),1.6f));
 for(int i=0;i<5;i++)s=tooth(s,q,P(13.4f,19.5f,-7.6f+i*3.8f),v(.12f,-1,0),5.f+(i*7%3),1.6f);for(int i=0;i<4;i++)s=tooth(s,q,P(17.5f,5-jaw,-6.5f+i*4.4f),v(.1f,1,0),4.2f+(i%2)*1.5f,1.4f);
 // pressure gauges as eye sockets
 for(int i=-1;i<=1;i+=2){V e=P(12.6f,29+(i>0?0:.8f),i*6.4f);s=U(s,M(torus(q,add(e,P(1.0f,0,0)),v(1,0,0),(i>0?5.4f:4.8f)/U_,1.3f/U_),BRA,1.4f));s=eye(s,q,e,i>0?4.9f:4.3f,v(1,-.18f,.12f),v(.20f,.50f,.75f),v(.72f,.22f,.16f),.44f,i*.0f);}
 s=B(s,bone(q,P(15.5f,32.5f,1.5f),P(14.5f,36.5f,11.5f),1.7f/U_,1.1f/U_),v(.30f,.10f,.10f),.6f,.015f);s=B(s,bone(q,P(15.5f,32.5f,-1.5f),P(14.5f,36.0f,-10.5f),1.7f/U_,1.1f/U_),v(.30f,.10f,.10f),.6f,.015f);
 // steam pipe with claw, kettle knobs, cups on the roof
 V a=P(4,26,13),b=P(3,19,20),c=P(12,14+3*w,22);s=U(s,M(bone(q,a,b,1.9f/U_,1.9f/U_),STEEL,1.4f));s=U(s,M(bone(q,b,c,1.9f/U_,1.7f/U_),STEEL,1.4f));s=U(s,M(sph(q,b,2.7f/U_),BRA,1.3f));for(int i=-1;i<=1;i++)s=tooth(s,q,c,norm(v(.9f,i*.5f,.1f)),5.5f,1.4f);
 a=P(4,26,-13);b=P(4,22,-20);c=P(13,30-3*w,-21);s=U(s,M(bone(q,a,b,1.9f/U_,1.9f/U_),STEEL,1.4f));s=U(s,M(bone(q,b,c,1.9f/U_,1.7f/U_),STEEL,1.4f));for(int i=-1;i<=1;i++)s=tooth(s,q,c,norm(v(.6f,.7f+i*.2f,i*.5f)),5.5f,1.4f);
 for(int i=0;i<2;i++){V k=P(-6+i*8,43.5f,i?-4:4);float cu=smax(fabsf(len(v(q.x-k.x,0,q.z-k.z))-(3.6f+(q.y*U_-43)*.18f)/U_)-.7f/U_,fabsf(q.y-k.y)-3/U_,.01f);s=U(s,M(cu,v(.95f,.92f,.84f),1.3f));s=U(s,M(torus(q,add(k,P(0,0,i?-4.6f:4.6f)),v(1,0,0),1.7f/U_,.6f/U_),v(.95f,.92f,.84f),1.3f));s=U(s,M(disc(q,add(k,P(0,1.2f,0)),v(0,1,0),3.4f/U_,.6f/U_),v(.30f,.14f,.06f),1.5f));}
 s=U(s,M(sph(q,P(13.2f,22.8f,-10),1.5f/U_),v(.2f,1.3f,.4f),1));
 for(int i=0;i<4;i++){float ph=T+(i%2?3.14f:0)+(i/2)*3.14f;V h=P(i<2?7:-7,9+hop,i%2?-8:8),k=add(h,P(3*cosf(ph)*-1,-4.5f,i%2?-2:2)),e=add(k,P(-3*cosf(ph)*.6f,-3.0f-hop*0+fmaxf(0,sinf(ph))*2,0));e.y=fmaxf(e.y,1.6f/U_);s=U(s,M(bone(p,h,k,2.2f/U_,1.7f/U_),v(.25f,.24f,.30f),.7f));s=U(s,M(bone(p,k,e,1.7f/U_,2.0f/U_),v(.25f,.24f,.30f),.7f));s=U(s,M(ell(p,add(e,P(1.2f,0,0)),P(3.4f,1.7f,2.4f)),v(.12f,.11f,.14f),.7f));}
 return s;}

static S folder(V p){
 // A ring binder that became a demon: covers are jaws, rings are fangs, sheets are the wings.
 float w=sinf(T),jaw=.30f+.12f*sinf(T*2)+GAPE*.06f;V o=P(-2,-w*2.5f,0),q=sub(p,o);V LE={.20f,.24f,.42f},RDD={.66f,.10f,.12f};V h=P(-13,0,0);S s=M(9,LE,0);
 for(int j=0;j<2;j++){float sg=j?1:-1;V u=add(rotz(sub(q,h),j?-jaw-.12f:jaw),h);float c=box(u,P(1,sg*4.6f,0),P(15,1.7f,12.5f),.03f);c+=(noi(mul(u,7))-.5f)*.02f;
  float ed=fmaxf(fabsf(u.x-1/U_)*U_-12.6f,fabsf(u.z)*U_-10.2f);s=U(s,M(c,ed>0?BRA:mixv(LE,v(.30f,.34f,.56f),noi(mul(u,20))),ed>0?1.3f:.5f));
  S pg=M(box(u,P(.0f,sg*2.0f,0),P(13,1.6f,11),.01f),v(.92f,.88f,.74f),.1f);pg.d+=.008f*sinf(u.y*330);s=U(s,pg);
  if(!j){S t=M(ell(u,P(6,-.2f,0),P(13,1.6f,5)),v(.86f,.16f,.22f),1.3f);t=B(t,ell(u,P(18,-1.5f-2*w,0),P(5,1.4f,3.6f)),v(.86f,.16f,.22f),1.3f,.05f);t.d+=.012f*expf(-powf(u.z*22,2));s=U(s,t);}
  for(int i=0;i<6;i++){float z=-9.5f+i*3.8f;s=tooth(s,u,P(13.4f-fabsf(z)*.12f,sg*2.6f,z),v(.18f,-sg,0),5+(i*5%3)*1.3f,1.25f);}
  for(int i=0;i<3;i++)s=tooth(s,u,P(5-i*6,sg*2.6f,11.2f),v(0,-sg,.1f),4,1.2f);
  if(j){V LI=mixv(LE,RDD,.25f);for(int i=-1;i<=1;i+=2){V e=P(5.5f,8.5f,i*5.8f);s=B(s,sph(u,e,5.0f/U_),LI,.5f,.05f);s=eye(s,u,add(e,P(1.2f,.7f,i*.4f)),4.3f,v(1,-.1f,.25f),v(1.f,.66f,.05f),LI,.46f,-.1f);s=B(s,bone(u,add(e,P(4.6f,2.6f,-i*3.6f)),add(e,P(2.0f,5.4f,i*4)),1.5f/U_,1.0f/U_),mul(LE,.5f),.5f,.015f);
   V a=P(-2,8,i*8),b=P(-5,14,i*12),c=P(-1,20,i*13);S hn=M(bone(u,a,b,2.7f/U_,2.0f/U_),v(.55f,.12f,.12f),.9f);hn=B(hn,bone(u,b,c,2.0f/U_,.3f/U_),v(.90f,.60f,.35f),.9f,.02f);hn.d+=.006f*sinf(u.y*160);s=B(s,hn.d,hn.c,hn.g,.03f);}}}
 s=U(s,M(bone(q,P(-14,-6,0),P(-14,7,0),4.4f/U_,4.4f/U_)+0,mul(LE,.8f),.6f));s=U(s,M(box(q,P(-18.2f,1,0),P(.6f,4,3),.005f),v(.92f,.88f,.74f),.1f));
 for(int i=-1;i<=1;i+=2){float f=w*15;for(int k=0;k<4;k++){float z0=12;V a=P(-6-k*2.2f,5-k,i*z0),b=P(-4-k*5.5f,14+f*(.9f-k*.08f)-k*2.6f,i*(25+0*k)),c=P(-9-k*6.5f,12+f*1.35f-k*4.6f,i*(39-k*3.0f));V d=P(-13-k*5,1+f*.5f-k*3,i*(25-k));float m=fminf(tri(q,a,b,d,.008f),tri(q,b,c,d,.008f));int line=((int)floorf(len(sub(q,a))*26))%2;s=U(s,M(m,line?v(.93f,.90f,.78f):v(.70f,.68f,.66f),.05f));if(k==0){s=U(s,M(bone(q,a,b,1.9f/U_,1.4f/U_),RDD,.5f));s=U(s,M(bone(q,b,c,1.4f/U_,.6f/U_),RDD,.5f));}}}
 V l=P(-16,-4,0);for(int i=1;i<=6;i++){V e=P(-16-i*3.2f,-4-i*1.6f+sinf(T-i*.8f)*(i*.8f),0);s=U(s,M(bone(q,l,e,(1.9f-i*.15f)/U_,(1.8f-i*.15f)/U_),RDD,.6f));l=e;}s=U(s,M(tri(q,add(l,P(2,3.5f,0)),add(l,P(2,-3.5f,0)),add(l,P(-5,0,0)),.018f),RDD,.6f));
 return s;}

static S fish(V p){
 float w=sinf(T);V q=p;q.z+=.10f*sinf(T-q.x*3.0f)*cl(.2f-q.x*1.4f,0,1.2f);V SC={.10f,.50f,.56f},BEL={.86f,.80f,.56f},DK={.05f,.22f,.32f};
 S s=M(ell(q,P(2,0,0),P(18,13,9)),SC,1.f);s=B(s,ell(q,P(9,3,0),P(11,10,9)),SC,1.f,.06f);s=B(s,bone(q,P(-8,0,0),P(-20,1,0),6.5f/U_,2.6f/U_),SC,1.f,.10f);
 float bel=cl(-q.y*4-.15f,0,1);s.c=mixv(s.c,BEL,bel);s.c=mixv(s.c,DK,cl(q.y*4-.55f,0,.8f));
 {float a=q.x*U_/3.2f,b=q.y*U_/2.8f+((int)floorf(a)&1)*.5f;float fx=a-floorf(a)-.5f,fy=b-floorf(b)-.5f;float sc=sqrtf(fx*fx+fy*fy);if(q.x*U_<4)s.d-=.012f*cl(.6f-sc,0,.4f)*2;}
 s.d+=.014f*expf(-powf((len(sub(q,P(12,0,0)))-14/U_)*28,2)); // gill
 float j=1.5f+1.5f*sinf(T*2)+GAPE;S jw=M(ell(q,P(14,-7-j*.6f,0),P(10,4.0f,7.6f)),BEL,1.f);jw=B(jw,bone(q,P(3,-5,0),P(12,-8-j*.5f,0),6/U_,5/U_),BEL,1.f,.06f);s=B(s,jw.d,jw.c,jw.g,.03f);s=B(s,ell(q,P(16,-1.5f,0),P(6,3.2f,7)),v(.62f,.24f,.28f),1.2f,.04f);
 float cav=ell(q,P(19,-4.6f-j*.4f,0),P(11,1.6f+j*.8f,7.4f));if(-cav>s.d-.02f)s=M(smax(s.d,-cav,.012f),v(.24f,.02f,.08f),.5f);
 for(int i=0;i<7;i++){float z=-6+i*2.0f,x=22.6f-z*z*.17f;s=tooth(s,q,P(x-.6f,-6.4f-j,z),norm(v(.15f,1,0)),6.2f-(i%2)*1.8f,1.25f);if(i%2)s=tooth(s,q,P(x-2.6f,-2.6f,z),v(.1f,-1,0),4.2f,1.1f);}
 s=eye(s,q,P(11.5f,5.0f,6.6f),4.7f,v(.75f,-.05f,.85f),v(1.f,.74f,.10f),SC,.34f,.3f);s=eye(s,q,P(13.5f,5.0f,-6.4f),4.2f,v(.9f,-.05f,-.4f),v(1.f,.74f,.10f),SC,.34f,.3f);s=B(s,bone(q,P(17.5f,7.0f,6.5f),P(8,11,8.2f),1.8f/U_,1.2f/U_),DK,.6f,.03f);
 // toothbrush grown into the back: handle spine and tufts of bristles
 s=B(s,bone(q,P(9,12,0),P(-12,9.5f,0),2.3f/U_,2.0f/U_),v(.94f,.94f,.96f),1.3f,.02f);
 for(int i=0;i<7;i++){V a=P(8-i*3.1f,12.6f-i*.35f,0);for(int k=-1;k<=1;k++){V t=add(a,P(-2.6f+.8f*w,8.6f+(i%2)*1.2f-i*.35f,k*1.8f));float d=bone(q,add(a,P(0,0,k*1.1f)),t,1.15f/U_,1.35f/U_);s=U(s,M(d,i%3==1?v(.24f,.60f,.92f):v(.95f,.95f,.98f),.2f));}}
 // tail and side fins with rays
 V r=P(-19,1,0);V tp=P(-31,13+2*w,0),lo=P(-31,-11+2*w,0),mi=P(-25,1,0);float tf=fminf(tri(q,r,tp,mi,.014f),tri(q,r,mi,lo,.014f));V d=sub(q,r);tf+=.006f*sinf(atan2f(d.y,-d.x)*26);s=B(s,tf,v(.88f,.34f,.24f),.8f,.03f);
 V fa=P(4,-4,8),fb=P(-7,-9+3*w,16),fc=P(-6,-1+3*w,15);float pf=tri(q,fa,fb,fc,.014f)+.006f*sinf(len(sub(q,fa))*3+q.y*140);s=B(s,pf,v(.88f,.34f,.24f),.8f,.02f);
 return s;}

static S brain(V p){
 float w=sinf(T),b=1.3f*fabsf(cosf(T));V o=P(0,26+b,0),q=sub(p,o);
 S s=M(ell(q,P(-1,5,0),P(15.5f,13,13.5f)),v(.90f,.46f,.50f),1.3f);
 float wv=sinf(q.x*15+9*noi(mul(q,4.5f)))+sinf(q.y*17+9*noi(add(mul(q,4.5f),v(5,2,1))));float gr=cl(fabsf(wv)*1.15f,0,1);s.d+=.085f*(1-gr)*(1-gr);s.c=mixv(v(.50f,.10f,.20f),v(.96f,.56f,.56f),gr);
 s.d+=.05f*expf(-powf(q.z*13,2))*(q.y>.1f);
 // steel skull cup with rivets, bolts and a dented jaw
 float n=noi(mul(q,7));V st=mixv(STEEL,v(.48f,.26f,.14f),cl((n-.6f)*7,0,1));float cup=ell(q,P(0,0,0),P(16.5f,12.5f,14.5f));cup=smax(cup,q.y-.5f/U_,.02f);S c=M(cup+(n-.5f)*.02f,st,1.2f);c=U(c,M(torus(q,P(0,.4f,0),v(0,1,0),14.6f/U_,1.7f/U_),BRA,1.3f));
 float j=1.5f+1.4f*sinf(T*2)+GAPE*.8f;float cav=ell(q,P(13,-6.2f,0),P(9,2.0f+j,9));if(-cav>c.d-.02f)c=M(smax(c.d,-cav,.012f),v(.18f,.02f,.06f),.5f);s=U(s,c);
 for(int i=0;i<6;i++){float z=-7+i*2.8f,x=14.6f-z*z*.055f;s=tooth(s,q,P(x,-3.6f+j*.5f,z),v(.05f,-1,0),4.2f+(i%2)*1.6f,1.3f);if(i%2)s=tooth(s,q,P(x-.4f,-9-j*.6f,z+1),v(.05f,1,0),4.0f,1.2f);}
 for(int i=-1;i<=1;i+=2){V e=P(13.0f,6.2f,i*5.6f);V LD={.86f,.40f,.44f};s=B(s,sph(q,e,5.4f/U_),LD,1.f,.04f);s=eye(s,q,add(e,P(1.6f,.3f,i*.4f)),i>0?4.9f:4.1f,v(1,-.15f,.2f),v(.12f,.75f,.60f),LD,i>0?.32f:.50f,i*.15f);}
 for(int i=-1;i<=1;i+=2){V k=P(-3,2,i*15);s=U(s,M(bone(q,k,add(k,P(0,0,i*5)),2.4f/U_,1.5f/U_),STEEL,1.3f));V e=add(k,P(0,7,i*6));s=U(s,M(bone(q,add(k,P(0,0,i*5)),e,.7f/U_,.7f/U_),STEEL,1.f));s=U(s,M(sph(q,e,2.0f/U_),v(1.2f,.9f,.2f),1.f));}
 // two hydraulic legs with springs
 for(int i=0;i<2;i++){float ph=T+i*3.1416f;float x=-cosf(ph)*7,l=fmaxf(0,sinf(ph))*6;float z=i?-7:7;V h=P(-1,16+b,z),k=P(-5+x*.4f,9.5f+l*.4f,z*1.3f),e=P(1+x,3+l,z*1.15f);s=U(s,M(sph(p,h,3.4f/U_),STEEL,1.2f));S t=M(bone(p,h,k,2.1f/U_,2.1f/U_),v(.90f,.60f,.16f),1.1f);t.d+=.016f*sinf((p.y-p.x*.4f)*120);s=U(s,t);s=U(s,M(sph(p,k,2.8f/U_),STEEL,1.2f));s=U(s,M(bone(p,k,e,1.7f/U_,2.0f/U_),STEEL,1.2f));float ft=ell(p,add(e,P(2,-1.2f,0)),P(6.2f,3.0f,4));ft=smax(ft,-(p.y-(l+.2f)/U_),.01f);s=U(s,M(ft,v(.28f,.27f,.34f),.9f));}
 return s;}

static S egg(V p){
 float w=sinf(T);V q=p;float r=len(v(q.x,0,q.z));float rr=fminf(r,.8f),fl=.42f*w*rr*rr; // the flap must not grow beyond the body
 q.y-=fl-.10f;float an=atan2f(q.z,q.x);float R=(25+3.5f*sinf(an*3+1)+2.5f*sinf(an*5+T*.5f))/U_;
 float th=(4.6f*(1-r/R*.62f))/U_;float d=smax(fabsf(q.y)-th,r-R,.05f)*.6f;V wh=v(.96f,.95f,.90f);float cr=cl((r/R-.80f)*5,0,1);V c=mixv(wh,v(.62f,.34f,.12f),cr*(.4f+.6f*noi(mul(q,14))));S s=M(d+(noi(mul(q,7))-.5f)*.025f-(ridge(q,5)>.9f?.006f:0),c,.9f);
 for(int i=0;i<7;i++){float a=i*2.4f,b=(15+i%3*3)/U_;V k=v(cosf(a)*b,q.y>0?th*.6f:0,sinf(a)*b);s=B(s,sph(q,k,(1.6f+i%2)/U_),wh,1.1f,.015f);}
 V Y=P(4,5,0);V YC=v(1.f,.62f,.06f);S y=M(ell(q,Y,P(12.5f,11,12)),YC,1.8f);s=B(s,y.d,y.c,y.g,.03f);
 s=eye(s,q,P(9.6f,7.6f,2.2f),7.4f,v(1,.0f,.22f),v(.40f,.10f,.55f),YC,.30f+.10f*(sinf(T)>.9f),.15f);s=B(s,bone(q,P(17,13,-3),P(12,16.5f,9),1.9f/U_,1.1f/U_),v(.70f,.32f,.04f),.8f,.03f);
 // mouth under the rim with a torn lip of egg white
 float j=1.6f+1.2f*sinf(T*2)+GAPE*.8f;V m=P(13,-3.5f,1);s=B(s,ell(q,P(12,-4,1),P(8,3.8f+j*.4f,9)),wh,1.f,.05f);float cav=ell(q,add(m,P(6,-.4f,0)),P(7,1.4f+j,7.2f));if(-cav>s.d-.02f)s=M(smax(s.d,-cav,.012f),v(.34f,.04f,.08f),.7f);
 for(int i=0;i<6;i++){float z=-5+i*2.2f;s=tooth(s,q,P(18.4f-z*z*.05f,-3.0f+j*.6f,z+1),v(.05f,-1,0),3.6f+(i%2)*1.6f,1.1f);if(i%2)s=tooth(s,q,P(18-z*z*.05f,-5.4f-j,z),v(.05f,1,0),3.4f,1.f);}
 s.d*=.8f;return s;}

static S wasp(V p){
 float w=sinf(T*2);V q=p;V YE={.98f,.70f,.08f},BL={.10f,.07f,.09f};
 S s=M(ell(q,P(1,1,0),P(8.5f,8,7.5f)),BL,.5f);s.d-=.018f*noi(mul(q,24));s.c=mixv(BL,v(.80f,.52f,.14f),noi(mul(q,20))*.8f);
 V k=rotz(sub(q,P(-6,-1,0)),-.42f-.08f*sinf(T)+fmaxf(GAPE,0)*.24f);float ab=ell(k,P(-10,0,0),P(12,7.6f,7.4f));float st=sinf(k.x*U_*.86f);ab-=.010f*st;s=U(s,M(ab,st>-.1f?YE:BL,1.4f));
 {V a=P(-21,0,0),b=P(-31,0,0);s=U(s,M(bone(k,a,b,1.0f/U_,1.0f/U_),v(.86f,.92f,.98f),1.f));float sw=ell(k,P(-32,0,0),P(4.2f,2.9f,2.9f))+.02f*(noi(mul(k,22))-.5f);s=U(s,M(sw,mixv(v(.96f,.95f,.92f),v(.78f,.62f,.16f),cl(-k.x*U_*.3f-9.6f,0,1)),.1f));}
 S h=M(ell(q,P(12,3,0),P(7.8f,8.4f,8.6f)),YE,1.1f);h=B(h,ell(q,P(16,-1.5f,0),P(4.5f,3.6f,5)),v(.90f,.52f,.08f),1.1f,.05f);s=U(s,h);
 for(int i=-1;i<=1;i+=2){s=eye(s,q,P(15.0f,5.6f,i*4.9f),4.6f,v(1,-.12f,i*.25f+.1f),v(.75f,.06f,.08f),v(.92f,.60f,.08f),.44f,0);s=B(s,bone(q,P(19.2f,6.8f,i*1.2f),P(16.6f,11,i*8),1.5f/U_,.9f/U_),BL,.6f,.012f);
  V a=P(14,10,i*3),b=P(18,17+w*.6f,i*6),c=P(24,20+w,i*7.5f);s=U(s,M(bone(q,a,b,.9f/U_,.8f/U_),BL,.8f));s=U(s,M(bone(q,b,c,.8f/U_,.8f/U_),BL,.8f));s=U(s,M(ell(q,c,P(2.9f,2.3f,2.3f))+.02f*(noi(mul(q,22))-.5f),v(.96f,.95f,.92f),.1f));
  V m=P(18.5f,-3,i*3.2f),n=P(23.5f,-5.5f,i*(3.6f+w*.8f));s=B(s,bone(q,m,n,1.7f/U_,1.2f/U_),v(.40f,.16f,.06f),1.f,.015f);s=tooth(s,q,n,norm(v(.3f,-.5f,-i*.8f)),4,1.1f);
  for(int t=0;t<2;t++){float up=w*(t?.8f:1.f);V r=P(-1-t*3,7.5f,i*4),e=P(-9-t*9,24-t*6+up*7,i*(24-t*5));V d=norm(sub(e,r));V u=sub(q,mixv(r,e,.55f));float al=dot(u,d);V sd=norm(cross(d,norm(v(.2f,.3f,i))));V nn=cross(d,sd);float ac=dot(u,sd),nl=dot(u,nn);float L=len(sub(e,r))*.56f;float wg=smax((sqrtf(al*al/(L*L)+ac*ac/(.17f*.17f))-1)*.16f,fabsf(nl)-.010f,.01f)*.8f;float ve=ridge(add(v(al,ac,0),v(t,i,3)),9);s=U(s,M(wg,ve>.86f?v(.34f,.46f,.60f):v(.78f,.90f,1.f),1.5f));}
  for(int l=0;l<3;l++){V a2=P(5-l*4,-5,i*4.5f),b2=P(8-l*6,-10,i*10),c2=P(6-l*6+sinf(T+l),-18,i*9);s=U(s,M(bone(q,a2,b2,1.1f/U_,.9f/U_),BL,.8f));s=U(s,M(bone(q,b2,c2,.9f/U_,.35f/U_),BL,.8f));}}
 return s;}

static S spore(V p){
 float br=1+.05f*sinf(T);V q=mul(p,1/br);V G={.40f,.50f,.16f},D={.20f,.28f,.10f};float fz=noi(mul(q,26));
 S s=M(ell(q,P(0,0,0),P(14.5f,13.5f,14)),G,.05f);s.d-=.045f*fz*fz;s.c=mixv(D,v(.66f,.74f,.32f),fz);s=B(s,ell(q,P(4,-7,0),P(10,6,10.5f)),mixv(G,v(.70f,.66f,.36f),.4f),.1f,.08f);
 for(int i=0;i<15;i++){float y=1-(i+.5f)/15*2,a=i*2.4f,r=sqrtf(1-y*y);V n=v(cosf(a)*r,y,sinf(a)*r);if(n.x>.62f&&fabsf(n.y)<.75f)continue;V b=mul(n,13/U_),e=add(mul(n,(20.5f+1.8f*sinf(T+i))/U_),v(0,.03f*sinf(T+i),0));s=B(s,bone(q,b,e,1.3f/U_,.8f/U_),v(.72f,.70f,.44f),.3f,.02f);
  if(i%3){s=U(s,M(sph(q,e,(2.5f+i%2*.8f)/U_),i%2?v(.95f,.52f,.08f):v(.62f,.86f,.14f),1.2f));}else{float cp=smax(ell(q,e,P(4.4f,3.2f,4.4f)),-dot(sub(q,e),n),.01f);s=U(s,M(cp,v(.72f,.24f,.40f),.8f));}}
 V SK={.52f,.60f,.24f};s=eye(s,q,P(10.6f,3.4f,5.4f),4.7f,v(1,-.1f,.15f),v(.85f,.60f,.05f),SK,.52f,.1f);s=eye(s,q,P(11.4f,3.6f,-4.4f),4.1f,v(1,-.1f,.15f),v(.85f,.60f,.05f),SK,.44f,-.1f);
 s=B(s,ell(q,P(14.2f,-.8f,.6f),P(3.6f,2.6f,2.8f)),v(.66f,.70f,.30f),.5f,.03f);
 float j=1.2f+1.2f*sinf(T)+GAPE*.7f;float cav=ell(q,P(14,-6.2f,.4f),P(7,1.2f+j,7.2f));if(-cav>s.d-.02f)s=M(smax(s.d,-cav,.015f),v(.20f,.05f,.08f),.4f);
 static const float zt[4]={-4.5f,-1.2f,2.4f,5.4f};for(int i=0;i<4;i++){s=tooth(s,q,P(13.4f-fabsf(zt[i])*.25f,i%2?-7-j:-4.6f+j*.5f,zt[i]),v(.05f,i%2?1:-1,0),4.2f,1.5f);}
 return s;}

static S louse(V p,int ball){
 V SH={.36f,.42f,.52f},ED={.62f,.68f,.76f},UN={.74f,.56f,.44f};S s=M(9,SH,0);
 if(ball){V c=P(0,15,0),q=rotz(sub(p,c),T);float r=len(q),an=atan2f(q.y,q.x);float k=an/6.2832f*9;float fr=k-floorf(k);
  float d=ell(q,P(0,0,0),P(14.5f,14.5f,12.5f))-.045f*fr;V col=mixv(ED,SH,cl(fr*2.2f,0,1));col=mixv(col,v(.20f,.22f,.30f),cl((fr-.86f)*7,0,1));col=mixv(col,v(.60f,.40f,.26f),noi(mul(q,9))>.72f?.5f:0);(void)r;s=M(d+(noi(mul(q,14))-.5f)*.014f,col,1.f);
  for(int i=0;i<9;i++){float a=(i+.05f)/9*6.2832f;V n=v(cosf(a),sinf(a),0);s=tooth(s,q,mul(n,14.6f/U_),n,3.6f,1.5f);}
  for(int i=-1;i<=1;i+=2)s=U(s,M(torus(q,P(0,0,i*10.4f),v(0,0,1),4.5f/U_,1.2f/U_),UN,.4f));return s;}
 float w=T;for(int i=7;i>=0;i--){float x=13-i*4.9f;float h=9.5f+4.8f*sinf((i+1.2f)/8.5f*3.14f)+.5f*sinf(w*2-i*.9f);float rz=8.5f+4.5f*sinf((i+1.4f)/8.8f*3.14f);V c=P(x,5.0f,0);float d=ell(p,c,P(5.8f,h,rz));d=smax(d,-(p.y-4.2f/U_),.02f);
  float fr=(p.x-c.x)*U_/5+.5f;V col=mixv(ED,SH,cl((fr-.05f)*2.4f,0,1));if(noi(mul(p,9))>.70f)col=mixv(col,v(.60f,.40f,.26f),.5f);S g=M(d+(noi(mul(p,14))-.5f)*.012f,col,1.1f);s=U(s,g);
  s=tooth(s,p,add(c,P(-1.5f,h-.5f,0)),norm(v(-.5f,1,0)),3.4f,1.4f);}
 s=U(s,M(ell(p,P(-3,5,0),P(17,3.2f,8.5f)),UN,.4f));
 for(int i=0;i<7;i++)for(int k=-1;k<=1;k+=2){float ph=w*1.0f+i*1.1f+(k>0?0:3.14f);float x=11-i*4.4f;V a=P(x,4.8f,k*8),b=P(x-cosf(ph)*1.2f,4.6f,k*12.5f),e=P(x-cosf(ph)*2.6f+1,.8f+fmaxf(0,sinf(ph))*2.4f,k*14);s=U(s,M(bone(p,a,b,1.3f/U_,1.1f/U_),UN,.6f));s=U(s,M(bone(p,b,e,1.1f/U_,.5f/U_),mul(UN,.7f),.6f));}
 S h=M(ell(p,P(18.5f,7.2f,0),P(6.8f,6.4f,7.4f)),v(.50f,.46f,.50f),.8f);h=B(h,ell(p,P(22.5f,4.6f,0),P(4.2f,3.2f,5)),UN,.6f,.04f);s=B(s,h.d,h.c,h.g,.02f);
 V LD={.48f,.44f,.50f};s=eye(s,p,P(21.4f,9.6f,4.1f),3.9f,v(1,.0f,.2f),v(.90f,.55f,.06f),LD,.46f,0);s=eye(s,p,P(21.8f,9.8f,-3.6f),3.4f,v(1,.0f,.2f),v(.90f,.55f,.06f),LD,.46f,0);
 for(int k=-1;k<=1;k+=2){V a=P(22,12,k*2.4f),b=P(27,18+sinf(w+k),k*5),c=P(33,16+2*sinf(w+k),k*7);s=U(s,M(bone(p,a,b,1.0f/U_,.8f/U_),v(.30f,.28f,.36f),.7f));s=U(s,M(bone(p,b,c,.8f/U_,.4f/U_),v(.30f,.28f,.36f),.7f));s=B(s,bone(p,P(24.5f,3.4f,k*2.4f),P(28,2.0f,k*(2.6f+.8f*sinf(w*2))),1.4f/U_,1.0f/U_),v(.44f,.22f,.12f),.9f,.012f);s=tooth(s,p,P(28,2,k*(2.6f+.8f*sinf(w*2))),norm(v(.5f,0,-k*.8f)),3.2f,1.f);}
 return s;}

static S creature(V p){
 switch(KIND){case 0:return coffee(p);case 1:return folder(p);case 2:return fish(p);case 3:return brain(p);case 4:return egg(p);case 5:return wasp(p);case 6:return spore(p);case 7:return louse(p,0);case 8:return louse(p,1);case 9:return clockbat(p);case 10:return dentures(p);default:return eyeball(p);}}
S scene(V p){p.x-=PUSH/U_;p=rotz(p,-LEAN);p.x/=WIDE_;p.z/=WIDE_;p.y/=HIGH;S s=creature(p);s.d*=fminf(WIDE_,HIGH);return s;}
// One picture per line on stdin: kind, phase, width, height, middle of the picture, turn of the
// camera, size and the expression.
int main(int c,char**a){int W,H,n=0;float cx,cy,yaw,size,z=atof(a[2]);
 while(scanf("%d %f %d %d %f %f %f %f %f %f %f %f %f %f",&KIND,&T,&W,&H,&cx,&cy,&yaw,&size,&GAPE,&LIDS,&LEAN,&WIDE_,&HIGH,&PUSH)==14){char out[600];snprintf(out,600,"%s%03d",a[1],n++);render(out,W*z,H*z,cx/U_*cosf(yaw),cy/U_,U_*z*size,yaw,.10f);}return 0;}
