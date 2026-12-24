// Shapes, eyes, teeth and claws shared by the creatures. Lengths are sprite pixels.
#include "core.h"
#define U_ 40.f
static V P(float x,float y,float z){return v(x/U_,y/U_,z/U_);}
static V INKC={.05f,.03f,.06f},BONE={.93f,.85f,.62f},BRA={.90f,.62f,.18f},STEEL={.62f,.66f,.74f},GUMC={.86f,.30f,.38f},FLESH={.80f,.36f,.34f};
static float box(V p,V c,V h,float r){V q=sub(p,c);float x=fabsf(q.x)-h.x+r,y=fabsf(q.y)-h.y+r,z=fabsf(q.z)-h.z+r;return len(v(fmaxf(x,0),fmaxf(y,0),fmaxf(z,0)))+fminf(fmaxf(x,fmaxf(y,z)),0)-r;}
static V cross(V a,V b){return v(a.y*b.z-a.z*b.y,a.z*b.x-a.x*b.z,a.x*b.y-a.y*b.x);}
static float tri(V p,V a,V b,V c,float th){V ba=sub(b,a),pa=sub(p,a),cb=sub(c,b),pb=sub(p,b),ac=sub(a,c),pc=sub(p,c),n=cross(ba,ac);
 #define SG(x) ((x)<0?-1.f:1.f)
 float d;if(SG(dot(cross(ba,n),pa))+SG(dot(cross(cb,n),pb))+SG(dot(cross(ac,n),pc))<2){float d1=len(sub(mul(ba,cl(dot(ba,pa)/dot(ba,ba),0,1)),pa)),d2=len(sub(mul(cb,cl(dot(cb,pb)/dot(cb,cb),0,1)),pb)),d3=len(sub(mul(ac,cl(dot(ac,pc)/dot(ac,ac),0,1)),pc));d=fminf(d1,fminf(d2,d3));}else d=fabsf(dot(n,pa))/len(n);return d-th;}
static float disc(V p,V c,V n,float r,float h){V q=sub(p,c);float a=dot(q,n);float ra=sqrtf(fmaxf(dot(q,q)-a*a,0));return smax(ra-r,fabsf(a)-h,.012f);}
static float torus(V p,V c,V n,float R,float r){V q=sub(p,c);float a=dot(q,n);float ra=sqrtf(fmaxf(dot(q,q)-a*a,0));return sqrtf((ra-R)*(ra-R)+a*a)-r;}
static float ridge(V p,float f){float n=noi(mul(p,f));return 1-fabsf(2*n-1);}
// Eye set into a body: sunken, bloodshot, with a skin-coloured lid that comes down by `lid` (0..1).
static S eye(S s,V p,V e,float r,V look,V iris,V skin,float lid,float tilt){
 r/=U_;V f=norm(look);s.d=smax(s.d,-sph(p,add(e,mul(f,r*.35f)),r*1.12f),.03f);
 V q=sub(p,e),n=norm(q);float a=dot(n,f);V c=v(.95f,.92f,.84f);
 float ve=ridge(add(mul(q,1),v(3,1,2)),62*.12f/r*.6f);if(a<.80f&&ve>.90f)c=v(.80f,.16f,.14f);c=mixv(c,v(.92f,.55f,.45f),cl(.55f-a,0,.6f));
 if(a>.80f)c=mul(iris,.55f+1.2f*cl((a-.80f)*8,0,1));if(a>.80f&&a<.83f)c=mul(iris,.25f);if(a>.935f)c=v(.02f,.01f,.03f);
 V hl=norm(add(f,v(-.30f,.38f,.22f)));if(dot(n,hl)>.975f)c=v(1.5f,1.5f,1.5f);
 s=U(s,M(sph(p,e,r),c,1.2f));
 V up=norm(sub(v(tilt,1,0),mul(f,dot(v(tilt,1,0),f))));float cut=dot(q,up)-r*(1-2*lid);
 s=B(s,smax(sph(p,e,r*1.17f),-cut,.012f),skin,.3f,.012f);
 return B(s,smax(sph(p,e,r*1.15f),dot(q,up)+r*.62f,.012f),mul(skin,.8f),.3f,.012f);}
static S tooth(S s,V p,V a,V d,float l,float r){return U(s,M(bone(p,a,add(a,mul(d,l/U_)),r/U_,r*.28f/U_),mixv(BONE,v(.72f,.50f,.22f),cl(.4f-dot(sub(p,a),d)*U_/l,0,.6f)),.9f));}
static S talon(S s,V p,V a,V c){for(int i=-1;i<=2;i++){V b=i<2?add(a,P(5.5f,-1.4f,i*3.2f)):add(a,P(-4.5f,-1.2f,0));s=B(s,bone(p,a,b,1.4f/U_,1.1f/U_),c,.3f,.012f);s=U(s,M(bone(p,b,add(b,P(i<2?2.6f:-2.2f,-1.6f,0)),1.0f/U_,.25f/U_),v(.12f,.10f,.10f),.9f));}return s;}
// Row of crooked teeth in an oval mouth, the mouth itself and patches of rust.
static S teethrow(S s,V p,V m,float w,float up,float dn,int n,float l,float r,float curve){for(int i=0;i<n;i++){float t=(i+.5f)/n*2-1,z=t*w,x=-curve*t*t,k=sqrtf(fmaxf(.04f,1-t*t));s=tooth(s,p,add(m,P(x,up*k,z)),norm(v(.05f,-1,t*.15f)),l*(.75f+.25f*((i*5)%3)),r);if(i%2)s=tooth(s,p,add(m,P(x-.5f,-dn*k,z+w/n)),norm(v(.05f,1,0)),l*.8f,r*.95f);}return s;}
static S cavity(S s,float cv,V c){if(-cv>s.d-.02f)s=M(smax(s.d,-cv,.015f),c,.5f);return s;}
static V rusty(V p,V c,float a){return mixv(c,mixv(v(.64f,.30f,.12f),v(.40f,.18f,.09f),noi(mul(p,13))),cl((noi(mul(p,4.2f))-a)*6,0,1));}
