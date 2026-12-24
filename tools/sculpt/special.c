#include "parts.h"
// Vehicles, companions, obstacles and pickups. Cells are 96x96, y=0 lies on row 90.
static int KIND;static float T;
static V WHI={.94f,.94f,.96f},RD={.80f,.12f,.12f},BR={.46f,.22f,.10f},DOUGH={.90f,.82f,.62f},LIME={.36f,.62f,.14f};
static S wheelleg(S s,V p,V a,V b,V c,float r,V col){s=B(s,bone(p,a,b,r/U_,r*.8f/U_),col,.5f,.04f);return B(s,bone(p,b,c,r*.8f/U_,r*.9f/U_),col,.5f,.03f);}

static S tubsub(V p){
 V c=rusty(p,WHI,.70f);S s=M(ell(p,P(0,34,0),P(40,24,21)),c,1.6f);s.d=smax(s.d,p.y-40/U_,.03f);s.d=smax(s.d,-smax(ell(p,P(0,42,0),P(35,22,16)),-(p.y-30/U_),.03f),.02f);
 {V q=v(p.x/1.86f,p.y,p.z);float t=len(v(len(v(q.x,0,q.z))-20.5f/U_,q.y-41/U_,0))-2.8f/U_;s=U(s,M(t*.8f,WHI,1.7f));}
 for(int i=0;i<3;i++){V m=P(-16+i*14,27,20.5f-fabsf(i-1.f)*.9f);s=U(s,M(torus(p,m,v(0,0,1),5/U_,1.5f/U_),BRA,1.6f));s=U(s,M(sph(p,add(m,P(0,0,-3)),5/U_),v(.25f,.60f,.85f),2.f));}
 for(int k=-1;k<=1;k+=2){V h=P(k*20,12,12);s=B(s,bone(p,h,add(h,P(k*3,-7,2)),4/U_,2.6f/U_),BRA,1.5f,.04f);for(int j=-1;j<=1;j++)s=tooth(s,p,add(h,P(k*3+j*2.4f,-8,3)),norm(v(j*.4f,-1,.2f)),4,1.5f);}
 // foam, glass-eyed bow with teeth, propeller, periscope
 for(int i=0;i<11;i++){float a=i*.9f;s=U(s,M(sph(p,P(cosf(a)*(20+i%3*6),43+(i%4),sinf(a)*11),(5+i%3*1.6f)/U_),v(.92f,.97f,1.f),1.2f));}
 s=eye(s,p,P(32,33,11),5.6f,v(1,-.1f,.5f),v(.15f,.45f,.85f),WHI,.40f,0);s=eye(s,p,P(35,33,-8),4.8f,v(1,-.1f,.0f),v(.15f,.45f,.85f),WHI,.40f,0);s=cavity(s,ell(p,P(38,22,2),P(10,3.4f,11)),v(.24f,.03f,.06f));s=teethrow(s,p,P(36,22.5f,3),9,3,3,6,4.6f,1.7f,4);
 s=U(s,M(bone(p,P(-38,30,0),P(-46,30,0),2/U_,3/U_),BRA,1.6f));for(int i=0;i<3;i++){float a=T*2+i*2.094f;V d=v(0,cosf(a),sinf(a));V b=add(P(-46,30,0),mul(d,8/U_));V w=sub(p,b);float al=dot(w,d),tw=dot(w,norm(add(v(1,0,0),cross(d,v(1,0,0)))));s=U(s,M(smax((sqrtf(al*al/(9.f*9)+w.x*w.x/(5.f*5)+0*tw)*U_-1)*5/U_,fabsf(dot(w,norm(add(v(.8f,0,0),mul(cross(d,v(1,0,0)),1)))))-1.2f/U_,.02f)*.6f,BRA,1.6f));}
 s=U(s,M(bone(p,P(-14,40,0),P(-14,74,0),2.8f/U_,2.8f/U_),v(.95f,.72f,.12f),1.4f));s=U(s,M(bone(p,P(-14,74,0),P(-4,75,0),3.4f/U_,4.6f/U_),v(.95f,.72f,.12f),1.4f));s=U(s,M(disc(p,P(.6f,75,0),v(1,0,0),3.8f/U_,.8f/U_),v(.4f,.8f,1.f),2.f));
 // Jakob inside: goggles and acorn cap
 V h=P(10,50,0),K={.86f,.42f,.28f};s=U(s,M(ell(p,h,P(9,10,9)),K,.4f));s=B(s,ell(p,add(h,P(6,-3,0)),P(6,4.6f,6)),K,.4f,.05f);for(int i=-1;i<=1;i+=2){V e=add(h,P(6.6f,2,i*4.6f));s=eye(s,p,e,4.6f,v(1,0,.2f),v(.2f,.42f,.75f),K,.30f,0);s=U(s,M(torus(p,add(e,P(2,0,0)),norm(v(1,0,i*.3f)),4.8f/U_,1.2f/U_),BRA,1.4f));}
 {V w=sub(p,add(h,P(-1,8,0)));float d=smax(ell(w,P(0,0,0),P(11,11,10.5f)),-w.y,.02f);float an=atan2f(w.z,w.x);d-=.02f*fabsf(sinf(w.y*52))*(.5f+.5f*fabsf(sinf(an*5)));s=U(s,M(d,mixv(v(.36f,.20f,.09f),v(.62f,.38f,.17f),fabsf(sinf(w.y*52))),.3f));s=U(s,M(len(v(len(v(w.x,0,w.z))-10.6f/U_,w.y,0))-2/U_,v(.74f,.48f,.20f),.4f));for(int i=-1;i<=1;i+=2)s=U(s,M(ell(w,P(i*8,16,-i*5),P(8,1.4f,4)),v(.45f,.80f,.15f),.6f));s=U(s,M(bone(w,P(0,10,0),P(0,15.5f,0),1.6f/U_,1.2f/U_),v(.30f,.40f,.12f),.3f));}
 return s;}
static S bubbler(V p){
 float a=atan2f(p.z,p.x),y=p.y*U_;V c=v(.10f,.46f,.50f);S s=M((len(v(p.x,0,p.z))*U_-(24-y*.12f+2*sinf(y*.35f)))/U_*.8f,c,.9f);s.d=smax(s.d,fabsf(p.y-22/U_)-22/U_,.08f);s.d+=(ridge(p,3)-.5f)*.06f+.03f*(noi(mul(p,5))-.5f)+.0f*a;
 s=U(s,M(torus(p,P(0,44,0),v(0,1,0),19/U_,4/U_),mixv(c,v(.85f,.45f,.40f),.5f),1.f));s=eye(s,p,P(19,31,8),7,v(1,.1f,.2f),v(.95f,.6f,.1f),c,.38f,0);s=eye(s,p,P(19,30,-8),6,v(1,.1f,.1f),v(.95f,.6f,.1f),c,.38f,0);s=cavity(s,ell(p,P(24,15,0),P(10,6,14)),v(.22f,.03f,.08f));s=teethrow(s,p,P(23,15,0),12,5,5,6,5,2,4);
 for(int i=0;i<7;i++){float r=3.4f+(i*5%4)*2.0f;V b=P(-8+(i*7%5)*4,50+i*5.2f,-6+(i*3%4)*4);S k=M(sph(p,b,r/U_),v(.62f,.88f,1.f),2.4f);V hl=norm(sub(p,b));if(hl.y>.55f&&hl.x>.1f)k.c=v(1.2f,1.3f,1.4f);s=U(s,k);}
 for(int i=0;i<8;i++){float an=i*.785f;s=B(s,sph(p,P(cosf(an)*24,2,sinf(an)*24),(5+i%3)/U_),v(.30f,.40f,.34f),.3f,.05f);}
 return s;}
static S vacuum(V p){
 V c=rusty(p,RD,.66f);S s=M(ell(p,P(-8,24,0),P(28,19,19)),c,1.7f);s=B(s,box(p,P(-10,18,0),P(24,11,18),.12f),c,1.7f,.08f);s.d+=.012f*expf(-powf((p.y*U_-24)/1.2f,2));if(fabsf(p.y*U_-24)<1.6f)s.c=BRA;
 for(int i=0;i<5;i++)s=U(s,M(box(p,P(-32+0*i,18+i*4,0),P(3.4f,.9f,10),.01f),INKC,.3f));
 // hose neck with a nozzle head full of teeth
 V l=P(14,28,0);for(int k=1;k<=8;k++){float t=k/8.f;V e=P(14+18*t,28+18*sinf(t*2.7f)-10*t*t,0);S h=M(bone(p,l,e,6/U_,6/U_)+.016f*sinf(t*0+len(sub(p,l))*U_*1.9f),v(.22f,.23f,.30f),.7f);s=B(s,h.d,h.c,h.g,.02f);l=e;}
 V N=P(35,18,0);S n=M(box(p,N,P(9,7,17),.10f),v(.62f,.66f,.74f),1.6f);n=cavity(n,box(p,add(N,P(5,-5,0)),P(12,4.6f,14.5f),.04f),v(.20f,.03f,.05f));n=teethrow(n,p,add(N,P(7,-1,0)),14,0,-0,9,7,2,3);s=U(s,n);
 s=eye(s,p,add(N,P(3,8,7.5f)),6,v(1,-.05f,.2f),v(.95f,.65f,.1f),RD,.38f,0);s=eye(s,p,add(N,P(3,8,-6.5f)),5.2f,v(1,-.05f,.1f),v(.95f,.65f,.1f),RD,.38f,0);
 for(int i=-1;i<=1;i+=2)for(int k=0;k<2;k++){V w=P(k?10:-24,8,i*17);float r=len(v(p.x-w.x,p.y-w.y,0));s=U(s,M(len(v(r-6/U_,p.z-w.z,0))-2.6f/U_+.008f*(sinf(atan2f(p.y-w.y,p.x-w.x)*12-T*6)>0),v(.13f,.12f,.16f),.5f));s=U(s,M(smax(r-4.6f/U_,fabsf(p.z-w.z)-1.6f/U_,.01f)+(fabsf(sinf(atan2f(p.y-w.y,p.x-w.x)*1.5f-T*.75f))<.3f?.02f:0),BRA,1.5f));}
 s=U(s,M(torus(p,P(-10,40,0),v(0,0,1),10/U_,2.4f/U_),v(.16f,.15f,.20f),.8f));for(int i=0;i<4;i++)s=B(s,sph(p,P(-34-i*5,30+sinf(T+i)*2+i*2,(i%2)*4-2),(4.5f-i*.7f)/U_),v(.62f,.60f,.64f),.1f,.05f);
 return s;}
static S pothouse(V p){
 float r=len(v(p.x,0,p.z))*U_,y=p.y*U_,a=atan2f(p.z,p.x);V c=rusty(p,v(.82f,.40f,.20f),.68f);S s=M(smax(r-(36+3*sinf(y*.07f)),fabsf(y-20)-21,3)/U_*.85f,c,1.5f);s.d+=(noi(mul(p,3))-.5f)*.06f;s=U(s,M(torus(p,P(0,41,0),v(0,1,0),38/U_,3.2f/U_),c,1.6f));for(int i=-1;i<=1;i+=2)s=U(s,M(torus(p,P(0,30,i*41),v(1,0,0),7/U_,2.6f/U_),v(.2f,.18f,.2f),.9f));
 V ld=v(.66f,.70f,.78f);S l=M(ell(p,P(0,46,0),P(41,20,41)),rusty(p,ld,.72f),1.8f);l.d=smax(l.d,-(p.y-46/U_),.03f);l=U(l,M(sph(p,P(0,70,0),6/U_),RD,1.7f));l=U(l,M(bone(p,P(0,63,0),P(0,70,0),3/U_,3/U_),BRA,1.5f));s=U(s,l);
 s=cavity(s,ell(p,P(36,12,0),P(14,17,14)),v(.18f,.03f,.05f));for(int i=0;i<6;i++){float t=(i+.5f)/3-1;s=tooth(s,p,P(36-3*t*t,12+16*sqrtf(1-t*t),t*13),v(0,-1,0),7+(i%2)*3,2.4f);}s=U(s,M(ell(p,P(36,2,0),P(16,3,8)),v(.84f,.22f,.30f),1.4f));
 s=eye(s,p,P(34,35,17),6.4f,v(1,-.2f,.3f),v(.9f,.6f,.1f),c,.42f,0);s=eye(s,p,P(35,35,-15),5.6f,v(1,-.2f,.0f),v(.9f,.6f,.1f),c,.42f,0);
 for(int i=0;i<5;i++){V b=add(P(-10+i*5,64,-8+i*4),P(sinf(i*2.f)*3,8+i*4.f,0));s=U(s,M(sph(p,b,(5-i*.6f)/U_),v(.92f,.92f,.96f),.1f));}(void)a;
 return s;}
static S dumpling(V p){
 float b=2.4f*fabsf(sinf(T)),pant=sinf(T*2);V q=sub(p,P(0,b,0));V c=mixv(DOUGH,v(.74f,.60f,.38f),cl((noi(mul(q,5))-.55f)*4,0,.8f));
 S s=M(ell(q,P(-4,24,0),P(24,15,16)),c,.5f);s=B(s,ell(q,P(13,33,0),P(15,14,14)),c,.5f,.12f);s=B(s,ell(q,P(26,29,0),P(9,7,9)),c,.5f,.08f);s.d+=(noi(mul(q,4))-.5f)*.07f;for(int i=0;i<12;i++){V n=P(cosf(i*2.4f)*20-4,24+sinf(i*1.7f)*12,13*sinf(i*3.1f)+4);if(sph(q,n,2.2f/U_)<s.d)s.c=v(.34f,.56f,.16f);}
 for(int i=-1;i<=1;i+=2){V a=P(8,42,i*11),m=P(4,38,i*18),e=P(3,26+2*pant,i*20);s=B(s,bone(q,a,m,5/U_,6/U_),mul(c,.88f),.5f,.05f);s=B(s,bone(q,m,e,6/U_,4/U_),mul(c,.8f),.5f,.05f);s=eye(s,q,P(23,38,i*7),i>0?6.2f:5.4f,v(1,.05f,.2f),v(.38f,.22f,.10f),c,.24f,0);}
 s=U(s,M(ell(q,P(35,32,0),P(3.4f,2.8f,3.8f)),v(.12f,.08f,.10f),2.f));s=cavity(s,ell(q,P(30,24,0),P(9,2.6f+pant*.6f,7)),v(.30f,.05f,.09f));S t=M(bone(q,P(26,22,2),P(35,18+pant,4),4/U_,3.6f/U_),v(.90f,.36f,.42f),1.7f);t=B(t,bone(q,P(35,18+pant,4),P(37,11+pant,5),3.6f/U_,3/U_),v(.90f,.36f,.42f),1.7f,.04f);s=B(s,t.d,t.c,t.g,.01f);s=tooth(s,q,P(33,26,5),v(0,-1,0),4,1.6f);s=tooth(s,q,P(33.6f,26,-3),v(0,-1,0),4,1.6f);
 {V a=P(-24,28,0),e=P(-34,38+3*sinf(T*3),4*sinf(T*3));s=B(s,bone(q,a,e,4/U_,2.4f/U_),c,.5f,.05f);s=B(s,sph(q,e,4.6f/U_),c,.5f,.03f);}
 s=U(s,M(torus(q,P(8,24,0),norm(v(1,.35f,0)),12.5f/U_,2/U_),RD,1.f));s=U(s,M(disc(q,P(20,15,0),norm(v(1,.2f,0)),3.4f/U_,.9f/U_),BRA,1.8f));
 for(int i=0;i<4;i++){float ph=T+(i%2)*3.14f+(i/2)*1.57f;V h=P(i<2?8:-16,14+b,i%2?-9:9),f=P((i<2?9:-15)-cosf(ph)*7,2.6f+fmaxf(0,sinf(ph))*6,i%2?-10:10);s=B(s,bone(p,h,f,6/U_,4/U_),c,.5f,.05f);s=B(s,ell(p,add(f,P(2,0,0)),P(5.4f,3,4.4f)),c,.5f,.03f);}
 return s;}
static S beast(V p){
 float w=sinf(T);V q=sub(p,P(0,1.5f*fabsf(w),0));V c=mixv(v(.72f,.12f,.10f),v(.40f,.05f,.08f),noi(mul(q,4)));S s=M(ell(q,P(-4,42,0),P(30,29,27)),c,.6f);s=B(s,ell(q,P(10,52,0),P(23,20,24)),c,.6f,.15f);s.d+=(ridge(q,2.6f)-.5f)*.05f;
 for(int i=0;i<16;i++){float y=.95f-i*.10f,a=i*2.4f,r=sqrtf(fmaxf(0,1-y*y));V n=v(cosf(a)*r,y,sinf(a)*r);if(n.x>.45f&&y<.8f)continue;V b=add(P(-3,44,0),P(n.x*28,n.y*27,n.z*26));s=B(s,bone(q,b,add(b,mul(n,(13+3*sinf(T+i))/U_)),4.4f/U_,.6f/U_),v(.95f,.55f,.18f),.9f,.05f);}
 for(int i=-1;i<=1;i+=2){V e=P(27,61,i*11);s=B(s,sph(q,e,9/U_),c,.6f,.06f);s=eye(s,q,add(e,P(3,0,0)),i>0?8:7,v(1,-.15f,.15f),v(1.f,.75f,.05f),c,.34f,0);s=B(s,bone(q,P(38,66,i*3),P(30,74,i*21),4/U_,2/U_),v(.26f,.03f,.05f),.5f,.04f);V sh=P(2,40,i*26),el=P(8,28+4*w*i,i*36),hd=P(26,26+7*w*i,i*33);s=wheelleg(s,q,sh,el,hd,7,c);for(int k=-1;k<=1;k++)s=tooth(s,q,add(hd,P(3,k*3,0)),norm(v(1,-.2f+k*.3f,0)),8,2.2f);
  V h=P(-2,20,i*13),kn=P(4-6*cosf(T+(i>0?0:3.14f)),12,i*16),f=P(-2-10*cosf(T+(i>0?0:3.14f)),3+fmaxf(0,sinf(T+(i>0?0:3.14f)))*7,i*15);s=wheelleg(s,p,h,kn,f,8,c);for(int k=-1;k<=1;k++)s=tooth(s,p,add(f,P(5,0,k*4)),norm(v(1,-.25f,0)),7,2.4f);}
 float j=9+4*w;s=cavity(s,ell(q,P(30,39,0),P(20,j,21)),v(.24f,.02f,.05f));s=teethrow(s,q,P(30,39,0),18,j-1,j-1,8,11,3,8);{S t=M(bone(q,P(18,32,0),P(38,27-j*.6f,3),6/U_,5/U_),v(.90f,.30f,.36f),1.6f);t=B(t,bone(q,P(38,27-j*.6f,3),P(43,14-j*.4f,5),5/U_,2.6f/U_),v(.90f,.30f,.36f),1.6f,.05f);s=U(s,t);}
 return s;}
static S kevin(V p){
 float h=2.5f*sinf(T);V q=rotz(sub(p,P(0,h,0)),.05f*sinf(T));V c=mixv(v(.94f,.46f,.62f),v(.98f,.72f,.80f),noi(mul(q,3)));S s=M(box(q,P(0,36,0),P(29,20,17),.22f),c,2.f);s.d+=(noi(mul(q,2.4f))-.5f)*.08f;s.d+=.03f*(fabsf(q.y*U_-54)<3&&fabsf(q.x*U_)<20&&sinf(q.x*46)>.2f);
 for(int i=-1;i<=1;i+=2){s=eye(s,q,P(26,43,i*7.4f),i>0?7:6,v(1,-.12f,.15f),v(.85f,.10f,.10f),c,.40f,0);s=B(s,bone(q,P(33,46,i*2),P(28,54,i*14),3/U_,1.8f/U_),v(.62f,.16f,.32f),.8f,.03f);V a=P(4,34,i*16),e=P(12,28,i*25),f=P(24,32+5*sinf(T+i),i*24);s=B(s,bone(q,a,e,4.6f/U_,3.8f/U_),c,1.8f,.05f);s=B(s,bone(q,e,f,3.8f/U_,4.4f/U_),c,1.8f,.04f);s=B(s,sph(q,f,6.4f/U_),c,1.8f,.03f);for(int k=-1;k<=1;k++)s=B(s,bone(q,add(f,P(3,2,k*3)),add(f,P(8,1,k*3.4f)),2.4f/U_,2/U_),c,1.8f,.02f);}
 s=cavity(s,ell(q,P(30,27,0),P(9,5+1.6f*sinf(T),11)),v(.26f,.03f,.10f));s=teethrow(s,q,P(29,27,0),9,4.4f,4.4f,6,4.6f,1.8f,2);
 for(int i=0;i<14;i++){float a=i*2.4f;V b=P(cosf(a)*(18+i%3*7),15+(i%4)*3+2*sinf(T*2+i),sinf(a)*15);s=U(s,M(sph(p,b,(4.5f+i%3*2)/U_),v(.86f,.95f,1.f),2.f));}
 return s;}
static S toaster(V p){
 float k=sinf(T);V c=rusty(p,v(.70f,.74f,.82f),.70f);S s=M(box(p,P(0,34,0),P(24,19,30),.24f),c,2.2f);s.d+=(noi(mul(p,2.6f))-.5f)*.05f;s=U(s,M(box(p,P(0,15,0),P(25,3,31),.05f),v(.14f,.12f,.16f),.7f));
 for(int i=-1;i<=1;i+=2){s.d=smax(s.d,-box(p,P(i*9-1,54,0),P(4.6f,12,23),.02f),.015f);V b=P(i*9-1,57+5*k*i,0);float br=noi(mul(p,8));S t=M(box(p,b,P(3.4f,13,20),.06f),mixv(v(.86f,.58f,.24f),v(.42f,.20f,.07f),cl(br*1.4f-.3f,0,1)),.1f);t.d+=.02f*(noi(mul(p,15))-.5f);s=U(s,t);}
 for(int i=-1;i<=1;i+=2){s=B(s,sph(p,P(20,42,i*11),9/U_),c,2.f,.06f);s=eye(s,p,P(24,42,i*11),i>0?8:7,v(1,-.18f,.15f),v(.95f,.12f,.05f),v(.52f,.56f,.64f),.40f,0);s=B(s,bone(p,P(33,46,i*3),P(27,54,i*20),3.4f/U_,2/U_),v(.14f,.10f,.14f),.9f,.03f);
  V j=P(-4,20,i*36);s=U(s,M(bone(p,add(j,P(0,8,0)),add(j,P(0,-6,0)),5.6f/U_,7/U_),v(.30f,.32f,.40f),1.4f));s=U(s,M(torus(p,add(j,P(0,-9,0)),v(0,1,0),6/U_,1.6f/U_),BRA,1.6f));float L=12+4*k*i;for(int f=0;f<3;f++){V cc=f==0?v(1.6f,.36f,.05f):f==1?v(1.9f,1.1f,.15f):v(2.f,1.9f,1.3f);s=U(s,M(bone(p,add(j,P(f*1.6f,-11,0)),add(j,P(f*1.6f,-11-L*(1-f*.28f),0)),(5.4f-f*1.4f)/U_,.7f/U_),cc,0));}}
 s=cavity(s,ell(p,P(25,26,0),P(10,6+k,20)),v(.26f,.02f,.05f));s=teethrow(s,p,P(24,26,0),17,5.4f,5.4f,8,6,2.2f,2);s=U(s,M(box(p,P(2,34,31.5f),P(2,8,1.2f),.01f),INKC,.4f));s=U(s,M(box(p,P(2,36+3*k,34),P(4,2.4f,3),.03f),RD,1.6f));
 return s;}
static S rock(V p){
 // A burnt meatball: lumpy, cracked, glowing inside.
 V q=rotz(sub(p,P(0,42,0)),.16f*sinf(T));float n=noi(mul(q,2.2f)),cr=ridge(add(q,v(2,3,1)),2.8f);V c=mixv(v(.52f,.24f,.14f),v(.26f,.11f,.09f),noi(mul(q,6)));S s=M(sph(q,v(0,0,0),33/U_),c,.5f);for(int i=0;i<9;i++){float y=1-(i+.5f)/4.5f,a=i*2.4f,r=sqrtf(1-y*y);s=B(s,sph(q,P(cosf(a)*r*24,y*24,sinf(a)*r*24),(15+i%3*3)/U_),c,.5f,.12f);}s.d+=(n-.5f)*.22f+(noi(mul(q,9))-.5f)*.04f;
 float k=cl((cr-.93f)*18,0,1);s.d+=.07f*k;s.c=mixv(s.c,v(1.8f,.55f,.08f),k);for(int i=0;i<8;i++){float a=i*2.f,y=sinf(i*1.7f)*.8f,r=sqrtf(1-y*y);V b=P(cosf(a)*r*34,y*34,sinf(a)*r*34);s=B(s,ell(q,b,P(5,2.6f,4)),v(.34f,.55f,.14f),.5f,.02f);}
 V B2=mul(c,.8f);s=B(s,bone(q,P(37,13,-3),P(32,18,17),7/U_,5/U_),B2,.5f,.08f);s=B(s,bone(q,P(37,12,3),P(33,17,-16),7/U_,5/U_),B2,.5f,.08f);s=eye(s,q,P(33,6,10),8,v(1,-.05f,.12f),v(1.f,.7f,.05f),B2,.40f,0);s=eye(s,q,P(34,6,-9),6.6f,v(1,-.05f,.12f),v(1.f,.7f,.05f),B2,.40f,0);
 s=B(s,ell(q,P(30,-15,0),P(10,11,20)),c,.5f,.08f);s=cavity(s,ell(q,P(37,-14,0),P(14,7.5f+sinf(T),17)),v(.30f,.05f,.03f));s=teethrow(s,q,P(36,-14,0),15,6.6f,6.6f,7,8,2.8f,4);
 return s;}
static S donut(V p){
 V q=sub(p,P(0,42,0));V X=v(0,0,1);float a=atan2f(q.y,q.x);float d=torus(q,v(0,0,0),X,33/U_,8/U_);S s=M(d,v(.86f,.56f,.22f),.6f);float ro=len(v(q.x,q.y,0))*U_;float ic=d-1.4f/U_+.0f;float edge=q.z*U_+3+2.6f*sinf(a*7)+1.4f*sinf(a*13);ic=smax(ic,-edge/U_,.03f);s=U(s,M(ic,v(.98f,.40f,.62f),2.2f));(void)ro;
 for(int i=0;i<26;i++){float b=i*.2417f+T*.25f,r=33+4*sinf(i*2.3f);V c=P(cosf(b)*r,sinf(b)*r,8.6f-fabsf(r-33)*.35f);V t=v(cosf(i*1.9f),sinf(i*1.9f),0);static const float K[4][3]={{1,.9f,.2f},{.3f,.8f,1},{.6f,1,.3f},{1,1,1}};s=U(s,M(bone(q,sub(c,mul(t,1.8f/U_)),add(c,mul(t,1.8f/U_)),1.1f/U_,1.1f/U_),v(K[i%4][0],K[i%4][1],K[i%4][2]),1.4f));}
 return s;}
static S drain(V p){
 // Slime monster in the abyss; T opens its mouth.
 V c=mixv(LIME,v(.16f,.34f,.10f),noi(mul(p,3)));S s=M(ell(p,P(0,10,0),P(36,44,46)),c,1.4f);s=B(s,ell(p,P(16,30,0),P(26,18,40)),c,1.4f,.2f);for(int i=0;i<18;i++){float a=i*2.4f,y=.2f+.7f*fabsf(sinf(i*1.3f)),r=sqrtf(1-y*y);s=B(s,sph(p,P(cosf(a)*r*36,10+y*44,sinf(a)*r*46),(3+i%3*1.6f)/U_),v(.55f,.72f,.22f),1.2f,.05f);}s.d+=(ridge(p,2.2f)-.5f)*.04f;
 for(int i=-1;i<=1;i+=2){V e=P(20,52,i*23);s=B(s,sph(p,e,14/U_),c,1.4f,.12f);s=eye(s,p,add(e,P(5,2,0)),i>0?12:10.5f,v(1,-.05f,-i*.15f),v(.95f,.20f,.05f),c,.34f,0);s=B(s,bone(p,P(36,58,i*12),P(27,68,i*34),4.6f/U_,2.6f/U_),v(.14f,.24f,.07f),.8f,.06f);s=B(s,ell(p,P(43,40,i*5),P(4,3,3)),v(.14f,.22f,.06f),1.f,.05f);}
 float j=13+7*T;s=B(s,ell(p,P(32,18,0),P(16,j+7,43)),mixv(c,v(.62f,.70f,.30f),.5f),1.4f,.1f);s=cavity(s,ell(p,P(42,19,0),P(30,j,39)),v(.26f,.03f,.08f));s=teethrow(s,p,P(42,19,0),35,j-1,j-2,11,14,4,12);S t=M(ell(p,P(32,9-6*T,0),P(22,6,20)),v(.86f,.26f,.34f),1.8f);t.d+=.03f*expf(-powf(p.z*9,2));s=U(s,t);
 for(int i=0;i<7;i++){float z=-34+i*11;V b=P(42-z*z*.012f,19+(j-2)*sqrtf(1-z*z/1521),z);float L=8+(i*5%4)*4;s=U(s,M(bone(p,b,add(b,P(0,-L,0)),1.8f/U_,1.1f/U_),v(.70f,.95f,.30f),2.f));s=U(s,M(sph(p,add(b,P(0,-L,0)),2.4f/U_),v(.70f,.95f,.30f),2.f));}
 return s;}
static S sandwich(V p){
 V q=sub(p,P(0,40,0));V BU=mixv(v(.88f,.56f,.20f),v(.96f,.76f,.40f),noi(mul(q,4)));S s=M(ell(q,P(0,-14,0),P(29,9,29)),BU,.7f);S sal=M(fabsf(q.y+6/U_-.05f*sinf(atan2f(q.z,q.x)*9+T))-1.4f/U_,v(.42f,.78f,.20f),.8f);sal.d=smax(sal.d,len(v(q.x,0,q.z))-33/U_,.02f)*.6f;s=U(s,sal);s=U(s,M(ell(q,P(0,-2,0),P(30,4.6f,30)),v(.42f,.18f,.10f),1.f));
 {V k=roty(q,.5f);float dr=3*sinf(k.x*9)*sinf(k.z*8);S ch=M(box(k,P(0,2.6f-fmaxf(0,(len(v(k.x,0,k.z))*U_-28))*.9f+dr*.2f,0),P(28,1.6f,28),.03f)*.7f,v(1.f,.76f,.10f),1.5f);s=U(s,ch);}
 S top=M(ell(q,P(0,5,0),P(31,19,31)),BU,1.2f);top.d=smax(top.d,-(q.y-5/U_),.05f);s=U(s,top);for(int i=0;i<26;i++){float y=.30f+.62f*((i*7)%13)/13.f,a=i*2.4f,r=sqrtf(1-y*y);V b=P(cosf(a)*r*31,5+y*19,sinf(a)*r*31);s=U(s,M(ell(q,b,P(2,1.2f,1.3f)),v(.98f,.92f,.72f),.8f));}
 for(int i=-1;i<=1;i+=2)s=eye(s,q,P(25,13,i*8),5,v(1,.1f,.1f),v(.45f,.25f,.08f),v(.90f,.60f,.24f),.30f,0);
 V X=P(0,38,0);s=U(s,M(torus(q,X,norm(v(.25f,1,0)),17/U_,2/U_),v(1.7f,1.3f,.3f),2.f));for(int i=0;i<12;i++){float a=i*.5236f+T*.13f;V d=v(sinf(.5f)*0+cosf(a)*.64f,sinf(a),-cosf(a)*.77f);V b=mul(d,44/U_);b=add(b,P(-20,0,0));s=U(s,M(bone(q,b,add(b,mul(d,(6+(i%2)*5)/U_)),2.4f/U_,.6f/U_),v(1.7f,1.2f,.25f),0));}
 return s;}
static S safe(V p){
 V c=rusty(p,v(.36f,.38f,.46f),.68f);S s=M(box(p,P(0,37,0),P(27,35,30),.07f),c,1.6f);s=U(s,M(box(p,P(26,37,0),P(4,29,25),.05f),mixv(c,v(.60f,.62f,.70f),.4f),1.7f));for(int i=0;i<12;i++){float t=i%6/5.f*2-1;V b=i<6?P(30,64-(i/6)*0,t*21):P(30,10,t*21);s=U(s,M(sph(p,b,1.7f/U_),BRA,1.6f));}for(int k=-1;k<=1;k+=2)s=U(s,M(bone(p,P(27,50*0+37+k*18,-28),P(27,37+k*26,-28),3/U_,3/U_),BRA,1.5f));
 V w=P(33,24,8);s=U(s,M(torus(p,w,v(1,0,0),8/U_,1.7f/U_),BRA,1.8f));for(int i=0;i<3;i++){float a=i*1.047f;V d=v(0,cosf(a),sinf(a));s=U(s,M(bone(p,sub(w,mul(d,10/U_)),add(w,mul(d,10/U_)),1.3f/U_,1.3f/U_),BRA,1.8f));}
 s=eye(s,p,P(29,53,11),7,v(1,-.2f,.1f),v(.90f,.12f,.06f),v(.40f,.42f,.50f),.42f,0);s=eye(s,p,P(29,53,-9),6,v(1,-.2f,.1f),v(.90f,.12f,.06f),v(.40f,.42f,.50f),.42f,0);s=cavity(s,ell(p,P(33,36,-6),P(8,5,13)),v(.2f,.02f,.05f));s=teethrow(s,p,P(31.5f,36,-6),11,4.4f,4.4f,6,4.6f,1.8f,1);
 s=U(s,M(box(p,P(0,1,0),P(24,2,26),.02f),INKC,.4f));return s;}
static S orb(V p,V a,V b){
 V q=sub(p,P(0,42,0));S s=M(sph(q,v(0,0,0),25/U_),b,2.f);s.d+=(noi(add(mul(q,4),v(T,0,0)))-.5f)*.04f;for(int i=0;i<3;i++){V n=norm(v(sinf(i*2.1f+T*.5f),cosf(i*2.1f)*.9f,.5f));s=U(s,M(torus(q,v(0,0,0),n,31/U_,2.6f/U_),mixv(a,STEEL,.3f),1.9f));}for(int i=0;i<6;i++){float t=i*1.047f+T;V c=P(cosf(t)*31,sinf(t)*31*.6f,sinf(t)*20);s=U(s,M(sph(q,c,4.4f/U_),v(a.x*1.5f,a.y*1.5f,a.z*1.5f),2.f));}
 V e=v(0,0,0);V f=norm(v(.86f,.05f,.5f));V n=norm(q);float d=dot(n,f);if(s.d<.05f&&len(q)<28/U_){if(d>.80f)s.c=mul(a,.8f);if(d>.92f)s.c=v(.02f,.02f,.04f);if(dot(n,norm(add(f,v(-.25f,.35f,.1f))))>.985f)s.c=v(1.5f,1.5f,1.5f);}(void)e;return s;}
static S can(V p,V c){
 float r=len(v(p.x,0,p.z))*U_,y=p.y*U_;V k=c;float a=atan2f(p.z,p.x);S s=M(smax(r-22,fabsf(y-40)-29,2)/U_,k,2.f);s.d+=(noi(mul(p,2.6f))-.5f)*.05f;
 {float u=a-1.05f,h=y-38;float bolt=fmaxf(fabsf(u*22+(h>2?-h*.42f+1:-h*.42f-3))-3.6f,fabsf(h)-17);if(bolt<0){s.c=v(1.2f,1.15f,.7f);s.d-=.015f;}else if(bolt<1.6f)s.c=mul(c,.3f);}
 for(int i=-1;i<=1;i+=2){s=U(s,M(torus(p,P(0,40+i*29,0),v(0,1,0),21/U_,2.4f/U_),STEEL,2.f));}s=U(s,M(disc(p,P(0,68,0),v(0,1,0),20/U_,1/U_),STEEL,1.8f));s=U(s,M(torus(p,P(6,72,0),norm(v(.5f,1,0)),4.4f/U_,1.3f/U_),STEEL,2.f));
 for(int i=0;i<3;i++){V b=P(-4+i*3,72+i*3,6-i*5);s=U(s,M(sph(p,b,(5-i)/U_),mixv(c,WHI,.6f),2.f));}
 V B2=mul(c,.6f);for(int i=-1;i<=1;i+=2)s=eye(s,p,P(18,56,i*8+0),5.4f,v(1,-.05f,.3f),v(.1f,.1f,.12f),B2,.36f,0);return s;}
S scene(V p){float far_=sph(p,P(0,42,0),62/U_);if(far_>.5f)return M(far_,WHI,0);S s;
 switch(KIND){case 0:s=tubsub(p);break;case 1:s=bubbler(p);break;case 2:s=vacuum(p);break;case 3:s=pothouse(p);break;case 4:s=dumpling(p);break;case 5:s=beast(p);break;case 6:s=kevin(p);break;case 7:s=toaster(p);break;case 8:s=rock(p);break;case 9:s=donut(p);break;case 10:s=drain(p);break;case 11:s=sandwich(p);break;case 12:s=safe(p);break;case 13:s=orb(p,v(.35f,1.f,.75f),v(.10f,.28f,.55f));break;case 14:s=orb(p,v(1.f,.62f,.12f),v(.72f,.10f,.14f));break;case 15:s=can(p,v(.14f,.42f,.88f));break;default:s=can(p,v(.96f,.62f,.10f));}
 s.d*=.8f;return s;}
int main(int c,char**a){int W,H,n=0;float cx,cy,yaw,size,z=atof(a[2]);
 while(scanf("%d %f %d %d %f %f %f %f",&KIND,&T,&W,&H,&cx,&cy,&yaw,&size)==8){char out[600];snprintf(out,600,"%s%03d",a[1],n++);render(out,W*z,H*z,cx/U_*cosf(yaw),cy/U_,U_*z*size,yaw,.08f);}return 0;}
