#include "core.h"
// Schnodder-Sepp: hunched snot goblin, looks towards +x.
static float T=0; // animation phase
static const float SKIN=.22f;
static V SK={.42f,.66f,.13f},BE={.74f,.80f,.34f},DK={.20f,.36f,.10f},RD={.55f,.22f,.16f};
static S limb(S s,V p,V a,V b,V c,float r0,float r1,float r2,V col){
 s=B(s,bone(p,a,b,r0,r1),col,SKIN,.10f);
 s=B(s,bone(p,b,c,r1*1.02f,r2),col,SKIN,.05f);
 return B(s,sph(p,b,r1*1.18f),mixv(col,BE,.25f),SKIN,.05f);} // knobbly joint
static S fingers(S s,V p,V w,V d,V up,float side,float curl,float size){
 // Palm with three fat fingers and a thumb, knuckles and dark nails.
 V sd=norm(v(up.y*d.z-up.z*d.y,up.z*d.x-up.x*d.z,up.x*d.y-up.y*d.x));
 V palm=add(w,mul(d,.10f*size));
 s=B(s,sph(p,palm,.105f*size),SK,SKIN,.05f);
 for(int i=-1;i<=1;i++){
  V a=add(palm,add(mul(d,.07f*size),mul(sd,i*.075f*size)));
  V b=add(a,add(mul(d,.13f*size),mul(sd,i*.03f*size)));
  V c=add(b,add(mul(d,.09f*size*(1-curl)),mul(up,-.11f*size*curl)));
  s=B(s,bone(p,a,b,.045f*size,.040f*size),SK,SKIN,.018f);
  s=B(s,sph(p,b,.050f*size),mixv(SK,BE,.3f),SKIN,.015f);
  s=B(s,bone(p,b,c,.040f*size,.030f*size),SK,SKIN,.012f);
  V tip=add(c,mul(norm(sub(c,b)),.05f*size));
  s=U(s,M(bone(p,c,tip,.026f*size,.006f),v(.18f,.15f,.12f),.6f));}
 V ta=add(palm,mul(up,.05f*size)),tb=add(ta,add(mul(up,.10f*size),mul(d,.05f*size)));
 return B(s,bone(p,ta,tb,.045f*size,.034f*size),SK,SKIN,.03f);}
S scene(V p){
 float br=sinf(T)*.02f,sw=sinf(T);
 float bump=(noi(mul(p,9))-.5f)*.018f+(noi(mul(p,22))-.5f)*.007f;
 // torso: pelvis, sagging belly, ribs, hump
 S s=M(ell(p,v(-.02f,.80f,0),v(.27f,.24f,.29f)),SK,SKIN);
 s=B(s,ell(p,v(.13f,.98f+br,0),v(.36f,.34f+br,.37f)),BE,SKIN,.12f);
 s=B(s,ell(p,v(-.04f,1.30f,0),v(.33f,.30f,.38f)),SK,SKIN,.10f);
 s=B(s,ell(p,v(-.27f,1.42f,0),v(.23f,.27f,.30f)),DK,SKIN,.12f);
 // belly folds and navel
 float fold=.022f*expf(-powf((p.y-.86f+.10f*p.x)/.028f,2))+.018f*expf(-powf((p.y-1.12f+.12f*p.x)/.025f,2));
 if(p.x>0)s.d+=fold;
 s.d=smax(s.d,-sph(p,v(.49f,.98f,.03f),.035f),.03f);
 // spine warts along the back
 for(int i=0;i<5;i++){float a=1.0f+i*.30f;V c=v(-.27f-cosf(a-1.6f)*.22f,1.42f+sinf(a*1.0f+3.9f)*-.27f,.05f*(i%2?1:-1));s=B(s,sph(p,c,.055f-.005f*i),RD,.8f,.03f);}
 // neck and skull
 s=B(s,bone(p,v(-.02f,1.46f,0),v(.33f,1.66f,0),.20f,.16f),SK,SKIN,.09f);
 for(int k=-1;k<=1;k+=2)s=B(s,bone(p,v(.12f,1.36f,k*.09f),v(.42f,1.60f,k*.12f),.03f,.03f),SK,SKIN,.04f); // tendons
 s=B(s,ell(p,v(.42f,1.84f,0),v(.27f,.24f,.23f)),SK,SKIN,.07f);
 // cheekbones, upper jaw, jutting lower jaw
 for(int k=-1;k<=1;k+=2)s=B(s,ell(p,v(.56f,1.72f,k*.17f),v(.12f,.075f,.07f)),BE,SKIN,.05f);
 s=B(s,ell(p,v(.64f,1.68f,0),v(.17f,.085f,.17f)),SK,SKIN,.06f);
 float jaw=.05f+.03f*sinf(T*2);
 V jc=v(.62f,1.51f-jaw,0);
 S j=M(ell(p,jc,v(.24f,.095f,.20f)),SK,SKIN);
 j=B(j,ell(p,add(jc,v(.19f,.05f,0)),v(.09f,.055f,.16f)),BE,.8f,.04f); // lower lip
 j=B(j,bone(p,v(.38f,1.62f,.15f),add(jc,v(-.02f,0,.13f)),.08f,.06f),SK,SKIN,.06f);
 j=B(j,bone(p,v(.38f,1.62f,-.15f),add(jc,v(-.02f,0,-.13f)),.08f,.06f),SK,SKIN,.06f);
 s=B(s,j.d,j.c,j.g,.035f);
 // mouth cavity
 float cav=ell(p,v(.66f,1.60f-jaw*.5f,0),v(.22f,.035f+jaw*.55f,.155f));
 if(-cav>s.d-.02f){S in=M(smax(s.d,-cav,.015f),v(.22f,.03f,.07f),.5f);s=in.d>s.d?in:s;}
 // tongue and crooked teeth
 s=U(s,M(ell(p,v(.68f,1.545f-jaw,.0f),v(.16f,.035f,.085f)),v(.80f,.25f,.30f),.9f));
 static const float tz[5]={-.13f,-.07f,.01f,.08f,.135f},th[5]={.10f,.05f,.075f,.045f,.12f};
 for(int i=0;i<5;i++){float x=.80f-fabsf(tz[i])*.55f;V a=v(x,1.545f-jaw,tz[i]);s=U(s,M(bone(p,a,add(a,v(.012f,th[i],tz[i]*.12f)),.026f,.008f),v(.86f,.76f,.44f),.7f));}
 for(int i=0;i<3;i++){float z=-.09f+i*.085f;V a=v(.79f-fabsf(z)*.5f,1.655f,z);s=U(s,M(bone(p,a,add(a,v(0,-.05f-.02f*(i==2),0)),.022f,.008f),v(.86f,.76f,.44f),.7f));}
 // long crooked nose with nostrils
 V n0=v(.62f,1.86f,0),n1=v(.86f,1.83f,.0f),n2=v(.97f,1.70f+.01f*sw,0);
 s=B(s,bone(p,n0,n1,.065f,.075f),SK,SKIN,.05f);s=B(s,bone(p,n1,n2,.070f,.085f),mixv(SK,RD,.35f),.8f,.03f);
 for(int k=-1;k<=1;k+=2){s=B(s,sph(p,add(n2,v(-.045f,.0f,k*.065f)),.048f),mixv(SK,RD,.35f),.8f,.02f);s.d=smax(s.d,-sph(p,add(n2,v(-.02f,-.055f,k*.055f)),.026f),.015f);}
 s=B(s,sph(p,v(.88f,1.905f,.03f),.030f),RD,.8f,.015f);
 // eyes deep under a heavy brow
 for(int k=-1;k<=1;k+=2){float z=k*.125f;V e=v(.615f,1.875f,z);
  s.d=smax(s.d,-sph(p,add(e,v(.055f,0,k*.012f)),.088f),.03f);
  V look=norm(v(.92f,-.12f,.22f)),q=sub(p,e);float ang=dot(norm(q),look);
  V col=ang>.965f?v(.03f,.02f,.03f):ang>.87f?v(.85f,.42f,.06f):v(.90f,.84f,.62f);
  s=U(s,M(sph(p,e,.078f),col,1.f));
  // lids: a skin cap above, a bag below
  float lid=smax(sph(p,e,.093f),-(q.y-.018f-(k>0?.012f:.03f)+.25f*q.x),.012f);s=B(s,lid,DK,.4f,.008f);
  s=B(s,bone(p,add(e,v(.05f,-.095f,-.05f)),add(e,v(.05f,-.095f,.05f)),.026f,.026f),mixv(SK,RD,.4f),SKIN,.03f);
  s=B(s,bone(p,v(.70f,1.935f,k*.03f),v(.60f,1.995f+(k>0?.02f:0),k*.22f),.050f,.038f),DK,SKIN,.035f);}
 // ragged ears
 for(int k=-1;k<=1;k+=2){V a=v(.36f,1.82f,k*.20f),b=v(.12f,1.98f+.02f*sw,k*.46f);V q=p;float d=bone(q,a,b,.085f,.018f);
  d=smax(d,-bone(p,add(a,v(.07f,.02f,k*.03f)),add(b,v(.05f,.0f,0)),.055f,.01f),.02f);s=B(s,d,mixv(SK,RD,.25f),SKIN,.03f);
  s.d=smax(s.d,-sph(p,add(mixv(a,b,.62f),v(-.02f,.075f,0)),.035f),.01f);}
 // arms: near one reaches forward, far one is thrown up
 V sh=v(-.02f,1.38f,.36f);s=B(s,sph(p,sh,.15f),SK,SKIN,.08f);
 V el=v(.02f+.05f*sw,1.02f,.60f),wr=v(.38f,.92f+.06f*sw,.66f);s=limb(s,p,sh,el,wr,.115f,.075f,.095f,SK);
 s=fingers(s,p,wr,norm(v(.93f,-.05f+.2f*sw,.1f)),v(0,1,0),1,.55f,1.25f);
 V sf=v(.0f,1.40f,-.36f);s=B(s,sph(p,sf,.14f),SK,SKIN,.08f);
 V ef=v(.18f,1.62f,-.66f),wf=v(.40f,1.98f-.05f*sw,-.66f);s=limb(s,p,sf,ef,wf,.11f,.07f,.09f,SK);
 s=fingers(s,p,wf,norm(v(.35f,.92f,0)),norm(v(.92f,-.35f,0)),-1,.35f,1.2f);
 // short bandy legs with real feet
 for(int k=-1;k<=1;k+=2){float q=sinf(T+(k>0?0:2.4f));V h=v(0,.76f,k*.17f),kn=v(.17f+.13f*q,.49f+.04f*q,k*.29f),an=v(-.05f+.24f*q,.20f+.06f*q,k*.24f);
  s=limb(s,p,h,kn,an,.15f,.085f,.065f,SK);
  s=B(s,bone(p,add(an,v(-.05f,-.07f,0)),add(an,v(.20f,-.09f,.02f*k)),.075f,.065f),SK,SKIN,.04f);
  for(int i=-1;i<=1;i++){V a=add(an,v(.21f,-.105f,i*.065f)),b=add(a,v(.09f,-.005f,i*.02f));s=B(s,bone(p,a,b,.045f,.036f),mixv(SK,BE,.3f),SKIN,.015f);
   s=U(s,M(bone(p,add(b,v(.02f,.01f,0)),add(b,v(.055f,.0f,0)),.024f,.008f),v(.18f,.15f,.12f),.6f));}}
 s.d+=bump;
 // blotches
 float bl=noi(add(mul(p,5),v(7,3,1)));if(s.g==SKIN&&bl>.62f)s.c=mixv(s.c,DK,cl((bl-.62f)*5,0,.7f));
 // slime strings: nose, chin, elbow
 float dr=.10f+.05f*sinf(T+1);
 V slime=v(.72f,.95f,.30f);
 S g=M(bone(p,add(n2,v(-.01f,-.06f,.05f)),add(n2,v(.0f,-.16f-dr,.05f)),.020f,.011f),slime,1.4f);
 g=B(g,sph(p,add(n2,v(.0f,-.18f-dr,.05f)),.032f),slime,1.4f,.02f);
 g=B(g,bone(p,v(.80f,1.50f-jaw,.07f),v(.80f,1.32f-jaw-dr*.6f,.07f),.024f,.012f),slime,1.4f,.02f);
 g=B(g,sph(p,v(.80f,1.30f-jaw-dr*.6f,.07f),.030f),slime,1.4f,.02f);
 g=B(g,bone(p,add(el,v(0,-.05f,0)),add(el,v(0,-.20f-dr,0)),.026f,.012f),slime,1.4f,.02f);
 s=B(s,g.d,g.c,g.g,.012f);
 // rag tied around the hips
 {V q=p;float w=.018f*sinf(atan2f(q.z,q.x)*9);float ring=fabsf(ell(q,v(.0f,.78f,0),v(.33f,.13f,.35f)))-.022f+w;ring=smax(ring,fabsf(q.y-.76f)-.07f,.03f);s=U(s,M(ring,v(.72f,.62f,.52f),.1f));
  V f=sub(p,v(.27f,.60f,.05f));f=rotz(f,.12f);float fl=smax(fabsf(f.x+.02f*sinf(f.z*30))-.018f,smax(fabsf(f.y)-.15f+.04f*sinf(f.z*22),fabsf(f.z)-.15f+.2f*(f.y>0?0:-f.y*.4f),.02f),.02f);
  int dot=((int)floorf((f.y+1)*11)+(int)floorf((f.z+1)*11))%3==0;s=U(s,M(fl,dot?v(.62f,.20f,.22f):v(.74f,.65f,.54f),.1f));}
 // dented funnel as a hat
 {V q=rotz(sub(p,v(.33f,2.045f,0)),-.20f);float h=q.y;float r=len(v(q.x,0,q.z));float R=h<.02f?.27f:.21f-.52f*h; if(h>.30f)R=.055f-.05f*(h-.30f);
  float d=smax((r-R)*.75f,smax(-h-.01f,h-.46f,.01f),.02f);d+=.012f*noi(mul(p,7));
  float rust=noi(mul(p,11));V m=rust>.55f?v(.58f,.27f,.12f):v(.62f,.64f,.70f);if(h<.035f)m=mul(m,.8f);s=U(s,M(d,m,rust>.55f?.15f:.9f));}
 return s;}
int main(int c,char**a){T=atof(a[2]);render(a[1],atoi(a[3]),atoi(a[3]),.22f,1.18f,atoi(a[3])/2.75f,.66f,.05f);return 0;}
