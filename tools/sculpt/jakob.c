#include "core.h"
// Jakob: a copper worm in a hammered tin suit with garden gloves, rubber boots and an acorn cap.
// Lengths are sprite pixels before the final shrinking; U turns them into model units.
#define U_ 40.f
#define YAW .70f
static V P(float x,float y,float z){return v(x/U_,y/U_,z/U_);}
// Point given by its place on screen and its depth.
static V at(float sx,float y,float z){return P((sx+z*sinf(YAW))/cosf(YAW),y,z);}
static V TIN={.13f,.50f,.55f},TINL={.30f,.72f,.72f},COP={.86f,.42f,.28f},COPD={.62f,.22f,.18f},GRN={.27f,.50f,.20f},LEA={.88f,.36f,.10f},CUF={.95f,.72f,.34f},YEL={.98f,.72f,.08f},BRA={.92f,.62f,.16f},BRN={.40f,.22f,.10f},BON={.95f,.90f,.74f};
static struct{int mode;float bob,l[2][3],tilt,sq,hx,hy,b[3],hasf,f[3],ang,mouth,lx,ly,blink,leaf,aim;}A;

static S glove(S s,V p,V w,V d,V up,float grip,float z){
 V sd=v(up.y*d.z-up.z*d.y,up.z*d.x-up.x*d.z,up.x*d.y-up.y*d.x);
 #define O(a,b,c) add(w,add(add(mul(d,(a)*z/U_),mul(up,(b)*z/U_)),mul(sd,(c)*z/U_)))
 S g=M(bone(p,O(-4,0,0),O(0,0,0),5.6f*z/U_,5.2f*z/U_),CUF,.2f);
 g.d=smax(g.d,-dot(sub(p,O(-5.5f,0,0)),d),.02f);
 g=U(g,M(smax(fabsf(bone(p,O(-9,0,0),O(1,0,0),6.0f*z/U_,6.0f*z/U_))-.03f,fabsf(dot(sub(p,O(-5.5f,0,0)),d))-.035f,.02f),CUF,.2f));
 S h=M(sph(p,O(3.5f,0,0),5.6f*z/U_),LEA,.25f);
 h=B(h,sph(p,O(5.5f,1.2f,0),4.8f*z/U_),LEA,.25f,.05f);
 for(int i=-1;i<=1;i++){V a=O(7,.5f,i*3.7f),b=O(11.5f-grip*1.5f,.8f,i*4.4f),c=O(15-grip*6,-.5f-grip*5.5f,i*4.6f);
  h=B(h,bone(p,a,b,2.5f*z/U_,2.35f*z/U_),LEA,.25f,.018f);h=B(h,sph(p,b,2.7f*z/U_),mixv(LEA,CUF,.35f),.3f,.012f);h=B(h,bone(p,b,c,2.3f*z/U_,1.9f*z/U_),LEA,.25f,.010f);}
 h=B(h,bone(p,O(2,3.5f,3),O(6.5f,8-grip*2,4),2.7f*z/U_,2.2f*z/U_),LEA,.25f,.03f);
 return U(s,U(g,h));}

static S sleeve(S s,V p,V a,V b,V c,float big){
 // Green knitted sleeve over real muscles: biceps, narrow elbow, swelling forearm.
 V m1=mixv(a,b,.45f),m2=mixv(b,c,.35f);
 S r=M(bone(p,a,b,4.4f/U_,3.4f/U_),GRN,.05f);
 r=B(r,sph(p,m1,4.9f*big/U_),GRN,.05f,.06f);
 r=B(r,bone(p,b,c,3.5f/U_,4.0f/U_),GRN,.05f,.03f);
 r=B(r,sph(p,m2,5.2f*big/U_),GRN,.05f,.07f);
 r.d+=.006f*sinf(len(sub(p,a))*95);
 return B(s,r.d,r.c,r.g,.02f);}

static S head(S s,V p,V o,float z){
 // p in model space, o = middle of the head, z = size
 V q=mul(rotz(sub(p,o),A.ang),1/z);  // head turned by ang (screen clockwise)
 float k=z;
 #define H(e) ((e)*k)
 float seg=.010f*sinf((q.x*.25f+q.y)*64);
 float open=A.mouth*4.8f;
 S r=M(ell(q,P(0,1,0),P(8.2f,9.2f,7.6f)),COP,.35f);
 r=B(r,ell(q,P(5.5f,-2.2f,0),P(6.6f,4.2f,6.2f)),COP,.35f,.07f);       // muzzle
 for(int i=-1;i<=1;i+=2)r=B(r,ell(q,P(5.2f,-1.5f,i*4.8f),P(3.6f,2.8f,2.4f)),v(.95f,.55f,.38f),.4f,.05f); // cheeks
 r=B(r,bone(q,P(9.5f,.2f,0),P(12.6f,-.6f,0),3.0f/U_,2.6f/U_),mixv(COP,COPD,.35f),.6f,.05f);   // nub of a nose
 // jaw drops with the mouth
 S j=M(ell(q,P(5.0f,-6.6f-open*.55f,0),P(6.2f,2.7f,5.4f)),COP,.35f);
 j=B(j,ell(q,P(9.0f,-5.7f-open*.6f,0),P(2.6f,1.5f,4.4f)),v(.95f,.52f,.40f),.7f,.03f);
 j=B(j,bone(q,P(-2,-4,0),P(3,-7-open*.4f,0),4.6f/U_,3.2f/U_),COP,.35f,.06f);
 r=B(r,j.d,j.c,j.g,.03f);
 if(r.c.x>.7f||1)r.d+=seg*.55f;
 float cav=ell(q,P(8.2f,-4.4f-open*.35f,0),P(6.0f,.75f+open*.42f,4.6f));
 if(-cav>r.d-.015f)r=M(smax(r.d,-cav,.01f),v(.26f,.03f,.08f),.4f);
 if(open>1.2f)r=U(r,M(ell(q,P(8.4f,-5.6f-open*.5f,.4f),P(4.6f,1.2f,2.8f)),v(.88f,.28f,.34f),.9f));
 // two teeth with a famous gap
 r=U(r,M(smax(fabsf(q.x*U_-10.2f)-.9f,smax(fabsf(q.y*U_+4.3f)-1.9f,fabsf(q.z*U_-2.1f)-1.25f,.4f),.4f)/U_,BON,.8f));
 r=U(r,M(smax(fabsf(q.x*U_-10.4f)-.9f,smax(fabsf(q.y*U_+3.9f)-1.5f,fabsf(q.z*U_+1.5f)-1.1f,.4f),.4f)/U_,BON,.8f));
 // goggles: leather strap, brass rims, eyes with heavy lids behind the glass
 {float st=fabsf(ell(q,P(0,2.6f,0),P(8.6f,9.6f,8.1f)))-.012f;st=smax(st,fabsf(q.y*U_-2.8f)/U_-1.4f/U_,.01f);r=U(r,M(st,v(.17f,.10f,.09f),.1f));}
 for(int i=-1;i<=1;i+=2){V e=P(6.6f,3.1f,i*4.5f);V n=norm(v(.90f,.02f,i*.34f));V w=sub(q,e);float h=dot(w,n),rd=sqrtf(fmaxf(dot(w,w)-h*h,0));float R=(i>0?5.3f:4.7f)/U_;
  float ring=len(v(rd-R,h-.02f,0))-1.25f/U_;r=B(r,bone(q,add(e,mul(n,-.10f)),add(e,mul(n,-.14f)),R*.9f,R),v(.17f,.10f,.09f),.1f,.02f);
  float ball=len(add(w,mul(n,.045f)))-R*1.02f;ball=smax(ball,rd-R,.01f);
  V up=norm(v(0,1,0)),sd=norm(v(-n.z,0,n.x));float a=dot(w,sd)*(1)+0,b=dot(w,up);
  float px=(a+A.lx*.36f*R*1.0f)/R,py=(b-(-A.ly)*.42f*R)/R;float dd=sqrtf(px*px+py*py);
  V c=dd<.26f?v(.03f,.02f,.04f):dd<.50f?v(.20f,.42f,.75f):v(.96f,.96f,.93f);
  if(dd>.05f&&sqrtf((px+.17f)*(px+.17f)+(py-.2f)*(py-.2f))<.13f)c=v(1.4f,1.4f,1.4f);
  float lid=A.blink>0?-2:.50f+(i>0?0:.12f);if(b/R>lid-.18f*a/R*i)c=v(.90f,.50f,.34f);
  if(A.blink>0&&fabsf(b/R+.1f)<.12f)c=v(.25f,.08f,.08f);
  r=U(r,M(ball,c,.9f));r=U(r,M(ring,BRA,1.1f));}
 r=U(r,M(bone(q,P(9.6f,3.0f,-1),P(9.6f,3.0f,1),.9f/U_,.9f/U_),BRA,1.f));
 for(int i=-1;i<=1;i+=2)r=B(r,bone(q,P(9.6f,7.6f,i*1.4f),P(8.0f,8.8f-(i<0)*.4f,i*6.2f),1.3f/U_,.9f/U_),COPD,.3f,.015f); // brows
 // acorn cap with scales, brim, stem and the two rotor leaves
 {V w=rotz(sub(q,P(-1,7.5f,0)),-.10f);float c=ell(w,P(0,0,0),P(10.2f,10.8f,9.8f));c=smax(c,-(w.y-.005f),.03f);
  float an=atan2f(w.z,w.x),ro=w.y*U_/2.3f;float sc=sinf(an*9+(((int)floorf(ro))&1)*3.1416f)*.5f+.5f;float fr=ro-floorf(ro);c-=.020f*(1-fr)*(.35f+.65f*sc);
  V col=mixv(v(.33f,.18f,.08f),v(.62f,.38f,.17f),(1-fr)*(.3f+.7f*sc));r=U(r,M(c,col,.25f));
  float bt=len(v(len(v(w.x/1.03f,0,w.z))-9.7f/U_,(w.y-.4f/U_),0))-1.75f/U_;bt-=.006f*sinf(an*24);r=U(r,M(bt,v(.74f,.48f,.20f),.3f));
  V t0=P(0,10,0),t1=P(-.6f,14.2f,0);r=U(r,M(bone(w,t0,t1,1.7f/U_,1.1f/U_),v(.30f,.40f,.12f),.2f));
  for(int i=-1;i<=1;i+=2){float a=A.leaf;V d=v(cosf(a-.65f)*i,.22f,sinf(a-.65f)*i);V cc=add(t1,mul(d,8.2f/U_));V l=sub(w,cc);float al=dot(l,d);V sd=norm(v(-d.z,0,d.x));float ac=dot(l,sd),nn=l.y-d.y*al+.5f*ac*ac*8+al*al*1.2f;
   float ed=sqrtf(al*al/(8.4f*8.4f)+ac*ac/(4.4f*4.4f))*U_;float lf=smax((ed-1)*3.2f/U_,fabsf(nn)-.55f/U_,.012f)*.75f;float ve=fabsf(ac)*U_<.45f||fabsf(sinf((al*2+fabsf(ac)*1.6f)*U_*.8f))<.18f?1:0;
   r=U(r,M(lf,mixv(i>0?v(.50f,.84f,.14f):v(.34f,.68f,.14f),v(.80f,.96f,.42f),ve*.7f),.35f));}}
 r.d*=k;return U(s,r);}

static S body(S s,V p){
 float base=24+A.bob;
 // legs first: they stand on the ground and do not lean with the body
 for(int i=0;i<2;i++){float z=i?-7:7;V ft=at(A.l[i][0]*1.35f,A.l[i][1]*1.3f,z*1.15f);float a=-A.l[i][2];
  V hip=at(i?4:-4,base+1,z*.8f);
  V top=add(ft,rotz(P(0,11.5f,0),a));V kn=add(mixv(hip,top,.5f),rotz(P(3.6f,0,0),a*.4f));
  S l=M(bone(p,hip,kn,5.0f/U_,4.0f/U_),GRN,.05f);l=B(l,sph(p,kn,4.3f/U_),mixv(GRN,CUF,.12f),.05f,.03f);l=B(l,bone(p,kn,top,3.9f/U_,3.9f/U_),GRN,.05f,.03f);
  l.d+=.006f*sinf(p.y*95);s=U(s,l);
  V q=rotz(sub(p,ft),-a);q=mul(q,1/1.18f);
  S b=M(bone(q,P(0,4,0),P(-.4f,11,0),4.4f/U_,4.9f/U_),YEL,.9f);
  b=B(b,ell(q,P(5.0f,3.4f,0),P(7.8f,4.2f,4.7f)),YEL,.9f,.07f);b=B(b,ell(q,P(9.0f,3.4f,0),P(4.6f,3.9f,4.9f)),YEL,.9f,.03f);
  b.d+=.012f*expf(-powf((q.y*U_-6.6f-q.x*4)/.8f,2))+.010f*expf(-powf((q.y*U_-8.8f-q.x*3)/.8f,2)); // creases
  b=U(b,M(len(v(len(v(q.x+.4f/U_,0,q.z))-4.8f/U_,q.y-11.6f/U_,0))-1.2f/U_,v(1.f,.84f,.30f),.9f));
  b.d=smax(b.d,-(q.y),.01f);
  float so=smax(ell(q,P(4.4f,1.2f,0),P(9.8f,3.2f,5.6f)),fabsf(q.y-.75f/U_)-.85f/U_,.012f);so+=.008f*(sinf(q.x*130)>0);b=U(b,M(so,v(.36f,.17f,.08f),.2f));
  b.d*=1.18f;s=U(s,b);}
 // torso, leaning and squashed
 V q=rotz(sub(p,P(0,base,0)),A.tilt);q.y/=A.sq;
 S t=M(ell(q,P(0,24,0),P(10.5f,11.5f,17.0f)),TIN,.9f);
 t=B(t,ell(q,P(0,9,0),P(8.2f,12,10.5f)),TIN,.9f,.09f);
 t=B(t,ell(q,P(-4,25,0),P(8,9,13)),TIN,.9f,.08f);                 // back
 for(int i=-1;i<=1;i+=2){
  t=B(t,ell(q,P(7.2f,26,i*6.6f),P(5.6f,6.0f,7.2f)),TINL,1.f,.022f);  // chest plates
  t=B(t,sph(q,P(0,30.0f,i*15.5f),6.0f/U_),TINL,1.f,.05f);
  for(int r=0;r<3;r++)t=B(t,ell(q,P(8.2f-r*.35f,17.2f-r*5.3f,i*(3.7f-r*.25f)),P(2.7f,2.9f,3.8f-r*.25f)),TIN,1.f,.010f);
  for(int r=0;r<3;r++)t=B(t,ell(q,P(4.2f,16-r*4.4f,i*(9.4f-r*.9f)),P(3.0f,1.7f,2.4f)),TIN,1.f,.016f);  // ribs
 }
 float dent=noi(mul(q,6)),fine=noi(mul(q,15));t.d+=(dent-.5f)*.022f;
 float ru=noi(add(mul(q,5.2f),v(3,9,4)));if(ru>.66f){float k=cl((ru-.66f)*9,0,1);t.c=mixv(t.c,mixv(v(.62f,.26f,.10f),v(.36f,.13f,.08f),fine),k);t.g=.9f-.75f*k;}
 // riveted patch
 {V w=sub(q,P(10.6f,29.5f,8.6f));float pa=smax(fabsf(w.y+w.z*.2f)-2.4f/U_,smax(fabsf(w.z-w.y*.2f)-2.6f/U_,fabsf(w.x+w.z*.4f)-1.1f/U_,.01f),.01f);t=U(t,M(pa,v(.72f,.70f,.66f),1.f));}
 // collar and belt
 t=U(t,M(len(v(len(v(q.x*1.12f,0,q.z))-8.4f/U_,q.y-34.6f/U_,0))-2.0f/U_,BRA,1.1f));
 t=U(t,M(ell(q,P(0,34.4f,0),P(7.6f,1.6f,8.4f)),v(.10f,.05f,.09f),0));
 {float be=smax(len(v(q.x*1.16f,0,q.z))-10.9f/U_,fabsf(q.y-1.2f/U_)-2.5f/U_,.018f);t=U(t,M(be,v(.44f,.21f,.10f),.35f));
  V w=sub(q,P(9.6f,1.2f,0));float bu=smax(smax(fabsf(w.y),fabsf(w.z)*.8f,.02f)-2.9f/U_,fabsf(w.x)-1.1f/U_,.01f);float ho=smax(fabsf(w.y),fabsf(w.z)*.8f,.02f)-1.5f/U_;t=U(t,M(smax(bu,-ho,.008f),BRA,1.2f));}
 // arms in the leaning space; their gloves are placed on screen
 // The free arm hangs behind the back, the gun arm is drawn over the body by the game.
 V sh=P(-3,29.0f,-9);V hd=at(-17+A.b[0],25-A.b[1],-12);
 V mid=mixv(sh,hd,.5f);V el=add(mid,P(-4.5f,-2.5f,-1));
 t=sleeve(t,q,sh,el,hd,1.08f);V d=v(cosf(A.b[2])/1.0f,-sinf(A.b[2]),.10f);d=norm(d);
 t=glove(t,q,add(hd,mul(d,2/U_)),d,norm(v(-d.y,d.x,0)),.35f,1.02f);
 if(A.hasf>0){V s2=P(1,29.5f,-15.5f),h2=at(14+A.f[0],27-A.f[1],-14);V e2=add(mixv(s2,h2,.5f),P(4,-2,-2));t=sleeve(t,q,s2,e2,h2,1.05f);V d2=norm(v(cosf(A.f[2]),-sinf(A.f[2]),0));t=glove(t,q,h2,d2,norm(v(-d2.y,d2.x,0)),.1f,1.0f);}
 t.d*=fminf(1,A.sq);s=U(s,t);
 if(A.mode==0){float top=base+34*A.sq;V n0=at(sinf(A.tilt)*34,top-1,0),hc=at(A.hx*1.3f+1,base+48*A.sq-A.hy,0);
  V be=add(mixv(n0,hc,.5f),P(-4,-1,0));S n=M(9,COP,.4f);V last=n0;for(int i=1;i<=6;i++){float t_=i/6.f;V c=add(add(mul(n0,(1-t_)*(1-t_)),mul(be,2*t_*(1-t_))),mul(hc,t_*t_));float dd=bone(p,last,c,6.4f/U_,6.4f/U_);n=B(n,dd,COP,.4f,.02f);last=c;}
  s=U(s,n);s=head(s,p,hc,1.30f);}
 return s;}

static S gun(V p){
 // Seen from the side: sleeve, glove and the blaster, aiming at angle `aim` (screen clockwise).
 float c=cosf(A.aim),sn=-sinf(A.aim);V d=v(c,sn,0),up=norm(v(-sn,c,0));
 V sh=P(0,0,-3),w=add(add(sh,mul(d,14/U_)),P(2,-4-6*fabsf(c),4)),el=add(sh,P(-3-c*2,-9+3*sn,1));
 S s=M(sph(p,sh,5.6f/U_),GRN,.05f);s=sleeve(s,p,sh,el,w,1.12f);
 s=glove(s,p,w,d,mul(up,1),1.f,.98f);
 V o=add(w,add(mul(d,5/U_),mul(up,4.2f/U_)));V q=sub(p,o);q=v(dot(q,d),dot(q,up),q.z);
 S g=M(bone(q,P(-9,0,0),P(9,.4f,0),3.9f/U_,3.2f/U_),v(.82f,.16f,.14f),1.1f);
 g.d-=.010f*(sinf(q.x*62)>.6f);
 g=U(g,M(sph(q,P(-1,5.2f,0),4.4f/U_),v(.30f,1.0f,.62f),1.6f));g=U(g,M(len(v(len(v(q.x+1/U_,0,q.z))-4.0f/U_,q.y-3.4f/U_,0))-1.1f/U_,BRA,1.1f));
 g=U(g,M(bone(q,P(9,.4f,0),P(16,.4f,0),1.9f/U_,1.9f/U_),v(.62f,.66f,.74f),1.2f));
 {float x=(q.x*U_-15)/8;float r=2.0f+5.4f*x*x*(x>0);float ho=smax(fabsf(len(v(0,q.y-.4f/U_,q.z))-r/U_)-.9f/U_,fabsf(q.x-19/U_)-4.2f/U_,.012f)*.7f;g=U(g,M(ho,YEL,1.1f));}
 g=U(g,M(sph(q,P(19.5f,.4f,0),2.6f/U_),v(.45f,1.2f,.75f),1.5f));
 g=U(g,M(bone(q,P(-8,-1,0),P(-11,-5,0),2.2f/U_,1.6f/U_),v(.30f,.32f,.40f),.8f));
 return U(s,g);}

static S barrow(V p){
 // Rusty wheelbarrow with a jet under it; `lx` of the pose is reused as the flicker of the flame.
 float fl=A.bob;V hc=P(-2,24+.8f*sinf(fl),0);
 V q=sub(p,P(0,-4,0));float ty=cl((q.y*U_+9)/18,0,1);float hx=(13+10*ty)/U_,hz=(8+6*ty)/U_;
 float bx=smax(smax(fabsf(q.x+1/U_)-hx,fabsf(q.z)-hz,.03f),fabsf(q.y)-9/U_,.03f);float in=smax(smax(fabsf(q.x+1/U_)-hx+.05f,fabsf(q.z)-hz+.05f,.02f),-(q.y+.12f),.02f);
 float ru=noi(add(mul(p,6),v(4,1,7)));V red=mixv(v(.80f,.13f,.14f),v(.52f,.24f,.12f),cl((ru-.5f)*6,0,1));
 S s=M(smax(bx,-in,.012f)+(noi(mul(p,7))-.5f)*.02f,red,ru>.55f?.2f:1.f);
 for(int i=-1;i<=1;i+=2){s=U(s,M(bone(p,P(-22,5,i*13),P(24,5,i*13),1.8f/U_,1.8f/U_),v(.72f,.76f,.82f),1.2f));s=U(s,M(bone(p,P(-22,5,i*13),P(-34,10,i*13),1.8f/U_,1.6f/U_),v(.72f,.76f,.82f),1.2f));s=U(s,M(bone(p,P(-32,9.3f,i*13),P(-37,11,i*13),2.6f/U_,2.6f/U_),v(.16f,.15f,.18f),.3f));s=U(s,M(bone(p,P(20,-10,i*4),P(23,-19,i*4),1.4f/U_,1.4f/U_),v(.55f,.58f,.66f),1.f));}
 {V w=sub(p,P(23,-19,0));float ro=len(v(w.x,w.y,0));float t=len(v(ro-6.2f/U_,w.z,0))-3.0f/U_;t+=.008f*(sinf(atan2f(w.y,w.x)*14+fl)>.3f);s=U(s,M(t,v(.17f,.16f,.20f),.3f));s=U(s,M(smax(ro-4.4f/U_,fabsf(w.z)-1.3f/U_,.01f),YEL,1.f));}
 // jet and flame
 s=U(s,M(smax(fabsf(len(v(p.x+4/U_,0,p.z))-(6.0f-(p.y*U_+14)*.35f)/U_)-1.0f/U_,fabsf(p.y+16.5f/U_)-4.2f/U_,.01f)*.8f,v(.45f,.48f,.56f),1.2f));
 float L=15+4*sinf(fl*2+1);for(int i=0;i<3;i++){float k=1-i*.28f;float w=sinf(fl*3+i*2)*1.5f;V c=i==0?v(1.5f,.34f,.05f):i==1?v(1.9f,1.05f,.12f):v(2.f,1.9f,1.2f);s=U(s,M(bone(p,P(-4,-19,i*2.2f),P(-4+w,-19-L*k,i*2.2f),6.2f*k/U_,.8f/U_)+.02f*(noi(add(mul(p,9),v(0,fl,0)))-.5f),c,0));}
 V last=P(-4,0,0);for(int i=1;i<=5;i++){V c=mixv(P(-4,0,0),hc,i/5.f);s=B(s,bone(p,last,c,6/U_,6/U_),COP,.4f,.02f);last=c;}
 for(int i=-1;i<=1;i+=2){V w=P(9,5,i*13);s=glove(s,p,add(w,P(-6,1.5f,0)),v(1,0,0),v(0,1,0),.9f,.95f);}
 return head(s,p,hc,1.15f);}
S scene(V p){
 S s=M(9,COP,0);
 if(A.mode==5)return barrow(p);
 if(A.mode==2)return head(s,p,v(0,0,0),1.30f);
 if(A.mode==3)return gun(p);
 // Piece of the stretched neck; its soft folds repeat every eighth of the picture.
 if(A.mode==4){float f=cosf(p.y*U_*.82f*6.2832f/16);S n=M((len(v(p.x,0,p.z))-(6.7f+.18f*f)/U_)*.8f,mixv(COP,v(.93f,.52f,.36f),.30f+.16f*f),.45f);return n;}
 return body(s,p);}
// One line of numbers per picture on stdin: mode, width, height, middle of the picture, pose.
int main(int c,char**a){
 int W,H,n=0;float cx,cy;float z=atof(a[2]);
 while(scanf("%d %d %d %f %f",&A.mode,&W,&H,&cx,&cy)==5){float*f=&A.bob;int cnt=(sizeof(A)-sizeof(int))/sizeof(float);for(int i=0;i<cnt;i++)if(scanf("%f",f+i)!=1)return 1;
  char out[600];snprintf(out,600,"%s%03d",a[1],n++);float yaw=A.mode==3?.12f:A.mode==2||A.mode==5?.55f:YAW;
  // the picture's middle is given on screen, the camera wants model units
  V m=P(cx*cosf(yaw),cy,-cx*sinf(yaw));(void)m;
  render(out,W*z,H*z,cx/U_*cosf(yaw),cy/U_,U_*.82f*z,yaw,.0f);}
 return 0;}
