#version 300 es
precision highp float;
uniform vec4 u[5];
out vec4 pixel;
const float PI=3.14159265;
float bevel;
bool pie;
float joinRound(float a,float b,float r) {
    vec2 v=vec2(a,b)+r;
    return length(max(v,0.))+min(max(v.x,v.y),0.)-r;
}
// Signed distances to a rounded prism or an extruded annular sector.
float field(vec3 q) {
    if(!pie) {
        float a=u[1].z;
        float s=sin(a), c=cos(a);
        vec2 p=mat2(c,s,-s,c)*q.xz;
        float halfSide=.5*u[0].z/(s+c);
        float edge=joinRound(abs(p.x)-halfSide,abs(p.y)-halfSide,
                             max(bevel,halfSide*u[4].x));
        return joinRound(edge,abs(q.y)-(.5*u[0].w-u[1].y),bevel);
    }
    float r=u[1].y,inner=u[1].z;
    float radius=length(q.xy);
    float edge=radius-r;
    if(inner>0.) edge=max(edge,inner-radius);
    float a=u[2].x,b=u[2].y;
    if(b-a<6.2831){
        float left=dot(q.xy,vec2(sin(a),-cos(a)));
        float right=dot(q.xy,vec2(-sin(b),cos(b)));
        float cut=b-a>PI?min(left,right):max(left,right);
        float corner=min((r-inner)*.46,r*(b-a)*.2)*u[4].x;
        edge=joinRound(edge,cut,max(bevel,corner));
    }
    return joinRound(edge,abs(q.z)-.5*u[1].w,bevel);
}
void main(){
    vec2 size=u[0].zw;
    vec2 p=(gl_FragCoord.xy/u[0].xy-.5)*size;
    pie=u[1].x>.5;
    vec3 origin,ray;
    if(pie){
        origin=vec3(p+.5*u[2].zw,.5*u[1].w);
        ray=vec3(-u[2].zw,-u[1].w);
        bevel=min(u[1].w*.21,min(.032*u[1].y,.07*u[1].y*(u[2].y-u[2].x)));
    }else{
        origin=vec3(p.x,p.y-u[1].y,.5*size.x);
        ray=vec3(0.,2.*u[1].y,-size.x);
        bevel=.045*min(size.x,size.y-2.*u[1].y);
    }
    float px=max(size.x/u[0].x,size.y/u[0].y);
    float limit=length(ray);
    ray/=limit;
    float travel=0.;
    vec3 q=origin;
    float dist=0.;
    for(int i=0;i<42;i++){
        q=origin+ray*travel;
        dist=field(q);
        if(dist<px*.12 || travel>limit)break;
        travel+=dist;
    }
    if(travel>limit || dist>px*.4){pixel=vec4(0.);return;}
    vec3 e=vec3(max(.003,px*.55),0.,0.);
    vec3 n=normalize(vec3(field(q+e.xyy)-field(q-e.xyy),
                          field(q+e.yxy)-field(q-e.yxy),
                          field(q+e.yyx)-field(q-e.yyx)));
    vec3 view=-ray;
    vec3 light=normalize(vec3(-.55,-.78,.74));
    vec3 halfVector=normalize(view+light);
    float nl=max(dot(n,light),0.),nv=clamp(dot(n,view),0.,1.);
    float nh=max(dot(n,halfVector),0.);
    // Dielectric Schlick edge light and a GGX lobe under a broad key light.
    float rough=u[4].y;
    float a2=pow(rough,4.);
    float d=a2/(PI*pow(nh*nh*(a2-1.)+1.,2.)+.0001);
    float f=.04+.96*pow(1.-nv,5.);
    float hemi=.54+.15*(pie?n.z:-n.y);
    float diffuse=hemi+nl*.48*u[3].w;
    float spec=min(.46,d*.045*nl)*u[3].w;
    float gradient=pie?0.5-0.42*q.y/u[1].y:0.5-q.y/size.y;
    diffuse*=.81+.38*gradient;
    float rim=pie?abs(length(q.xy)-u[1].y)/u[1].y:abs(q.x)/size.x;
    float scatter=pie?exp(-rim*18.):smoothstep(.34,.5,rim)+.42*exp(-abs(q.x/size.x-.1)*19.);
    vec3 tint=pow(u[3].rgb,vec3(2.2))*diffuse;
    tint+=vec3(spec+.44*f*u[3].w+.065*scatter*u[3].w+.018*rough);
    vec3 srgb=pow(clamp(tint,0.,1.),vec3(1./2.2));
    // Readback uses Cairo's little-endian ARGB32 layout. Alpha is applied once by the caller.
    pixel=vec4(srgb.bgr,1.);
}
