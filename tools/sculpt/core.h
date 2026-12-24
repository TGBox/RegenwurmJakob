// Small sculpting engine: signed distance fields, smooth blending, one lighting setup.
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef struct{float x,y,z;}V;
static inline V v(float x,float y,float z){V r={x,y,z};return r;}
static inline V add(V a,V b){return v(a.x+b.x,a.y+b.y,a.z+b.z);}
static inline V sub(V a,V b){return v(a.x-b.x,a.y-b.y,a.z-b.z);}
static inline V mul(V a,float s){return v(a.x*s,a.y*s,a.z*s);}
static inline float dot(V a,V b){return a.x*b.x+a.y*b.y+a.z*b.z;}
static inline float len(V a){return sqrtf(dot(a,a));}
static inline V norm(V a){return mul(a,1/(len(a)+1e-9f));}
static inline V mixv(V a,V b,float t){return add(mul(a,1-t),mul(b,t));}
static inline float cl(float x,float a,float b){return x<a?a:x>b?b:x;}
static inline V rotz(V p,float a){float c=cosf(a),s=sinf(a);return v(c*p.x-s*p.y,s*p.x+c*p.y,p.z);}
static inline V roty(V p,float a){float c=cosf(a),s=sinf(a);return v(c*p.x+s*p.z,p.y,-s*p.x+c*p.z);}
static inline V rotx(V p,float a){float c=cosf(a),s=sinf(a);return v(p.x,c*p.y-s*p.z,s*p.y+c*p.z);}
// distance + surface: colour, gloss
typedef struct{float d;V c;float g;}S;
static inline float ell(V p,V c,V r){V q=sub(p,c);V a=v(q.x/r.x,q.y/r.y,q.z/r.z);V b=v(a.x/r.x,a.y/r.y,a.z/r.z);float k=len(a);return k*(k-1)/(len(b)+1e-6f);}
static inline float sph(V p,V c,float r){return len(sub(p,c))-r;}
static inline float bone(V p,V a,V b,float r1,float r2){V ba=sub(b,a),pa=sub(p,a);float h=cl(dot(pa,ba)/dot(ba,ba),0,1);return len(sub(pa,mul(ba,h)))-(r1+(r2-r1)*h);}
static inline float smin(float a,float b,float k){float h=cl(.5f+.5f*(b-a)/k,0,1);return b+(a-b)*h-k*h*(1-h);}
static inline float smax(float a,float b,float k){return -smin(-a,-b,k);}
static inline S U(S a,S b){return a.d<b.d?a:b;}
static inline S B(S a,float d,V c,float g,float k){float h=cl(.5f+.5f*(a.d-d)/k,0,1);S r;r.d=a.d+(d-a.d)*h-k*h*(1-h);r.c=mixv(a.c,c,h);r.g=a.g+(g-a.g)*h;return r;}
static inline S M(float d,V c,float g){S s={d,c,g};return s;}
static float hash(int x,int y,int z){unsigned n=x*374761393u+y*668265263u+z*2147483647u*3u;n=(n^(n>>13))*1274126177u;return ((n^(n>>16))&0xffff)/65535.f;}
static float noi(V p){int x=floorf(p.x),y=floorf(p.y),z=floorf(p.z);float a=p.x-x,b=p.y-y,c=p.z-z;a=a*a*(3-2*a);b=b*b*(3-2*b);c=c*c*(3-2*c);
#define L(p,q,t) ((p)+((q)-(p))*(t))
 return L(L(L(hash(x,y,z),hash(x+1,y,z),a),L(hash(x,y+1,z),hash(x+1,y+1,z),a),b),L(L(hash(x,y,z+1),hash(x+1,y,z+1),a),L(hash(x,y+1,z+1),hash(x+1,y+1,z+1),a),b),c);}
S scene(V p);
static V grad(V p){float e=.004f;return norm(v(scene(v(p.x+e,p.y,p.z)).d-scene(v(p.x-e,p.y,p.z)).d,scene(v(p.x,p.y+e,p.z)).d-scene(v(p.x,p.y-e,p.z)).d,scene(v(p.x,p.y,p.z+e)).d-scene(v(p.x,p.y,p.z-e)).d));}
// Renders the scene seen from the front-right into RGBA.
static void render(const char*out,int W,int H,float cx,float cy,float scale,float yaw,float pitch){
 unsigned char*im=calloc(W*H,4);
 #pragma omp parallel for schedule(dynamic,4)
 for(int j=0;j<H;j++)for(int i=0;i<W;i++){V acc=v(0,0,0);int hit=0;
  for(int s=0;s<4;s++){ float px=(i+.25f+.5f*(s&1)-W/2.f)/scale,py=-(j+.25f+.5f*(s>>1)-H/2.f)/scale;
   V o=v(px,py,4),d=v(0,0,-1);
   o=rotx(o,-pitch);d=rotx(d,-pitch);o=roty(o,yaw);d=roty(d,yaw);o=add(o,v(cx,cy,0));
   float t=0;S q;int ok=0;for(int k=0;k<110;k++){q=scene(add(o,mul(d,t)));if(q.d<.0015f){ok=1;break;}t+=q.d*.75f;if(t>8)break;}
   if(!ok)continue;hit++;
   V p=add(o,mul(d,t)),n=grad(p);q=scene(p);
   V view=mul(d,-1);
   #define W2(x,y,z) roty(rotx(v(x,y,z),-pitch),yaw)
   V key=norm(W2(-.55f,.85f,.62f)),rim=norm(W2(.85f,.25f,-.55f)),fil=norm(W2(.5f,-.35f,.7f));
   float ao=0,w=1;for(int k=1;k<=5;k++){float h=.035f*k;ao+=(h-scene(add(p,mul(n,h))).d)*w;w*=.72f;}ao=cl(1-2.6f*ao,0,1);
   float sh=1;for(float u=.04f;u<1.6f;){float h=scene(add(p,add(mul(n,.02f),mul(key,u)))).d;if(h<.003f){sh=0;break;}sh=fminf(sh,9*h/u);u+=cl(h,.02f,.12f);}
   float nl=dot(n,key),df=cl(nl*.85f+.15f,0,1)*(.25f+.75f*sh);
   float rl=powf(cl(1+dot(n,d),0,1),2.2f)*cl(dot(n,rim)+.35f,0,1);
   float sp=powf(cl(dot(n,norm(add(key,view))),0,1),12+90*q.g)*q.g*(.3f+.7f*sh);
   V warm=v(1.18f,1.08f,.92f),cold=v(.34f,.27f,.52f);
   V lit=add(mul(warm,df),mul(cold,ao*.62f));lit=add(lit,mul(v(.20f,.16f,.30f),cl(dot(n,fil),0,1)*ao*.6f));
   V c=v(q.c.x*lit.x,q.c.y*lit.y,q.c.z*lit.z);c=mul(c,.45f+.55f*ao);
   c=add(c,mul(v(.55f,.85f,1.f),rl*.55f));c=add(c,mul(v(1,.98f,.9f),sp*1.1f));acc=add(acc,c);}
  if(hit>=2){unsigned char*o=im+4*(j*W+i);float k=255.f/hit;o[0]=cl(powf(acc.x/hit,.88f)*255,0,255);o[1]=cl(powf(acc.y/hit,.88f)*255,0,255);o[2]=cl(powf(acc.z/hit,.88f)*255,0,255);o[3]=255;(void)k;}}
 FILE*f=fopen(out,"wb");fwrite(im,4,W*H,f);fclose(f);free(im);}
