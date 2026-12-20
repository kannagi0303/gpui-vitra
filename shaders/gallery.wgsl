// Desktop-only composition. Coordinates below are CSS/logical pixels.
// Slots 0 and 21 match the GPUI AuraLayer transport; glass has its own pipeline.
struct Desktop {
    v0: vec4f,
    v1: vec4f,
    v2: vec4f,
    v3: vec4f,
    v4: vec4f,
    v5: vec4f,
    v6: vec4f,
    v7: vec4f,
    v8: vec4f,
    v9: vec4f,
    v10: vec4f,
    v11: vec4f,
    v12: vec4f,
    v13: vec4f,
    v14: vec4f,
    v15: vec4f,
    v16: vec4f,
    v17: vec4f,
    v18: vec4f,
    v19: vec4f,
    v20: vec4f,
    v21: vec4f,
}
@group(0) @binding(2) var<uniform> u: Desktop;
@group(0) @binding(0) var previous: texture_2d<f32>;
@group(0) @binding(1) var smooth_sampler: sampler;
const PI=3.14159265;
fn rect_distance(p:vec2f,halfSize:vec2f,r:f32)->f32{
 let q=abs(p)-halfSize+r;
 return length(max(q,vec2f(0.0)))+min(0.0,max(q.x,q.y))-r;
}
fn color(rgb:u32)->vec3f{
 return vec3f(f32(rgb>>16u),f32((rgb>>8u)&255u),f32(rgb&255u))/255.0;
}
fn spectrum(t:f32)->vec3f{
 // SVG spreadMethod="reflect" starts at stop zero, including at y=0.
 let f=(1.0-abs(fract(t*0.5)*2.0-1.0))*4.0;
 if(f<1.0){return mix(u.v4.rgb,u.v5.rgb,f);}
 if(f<2.0){return mix(u.v5.rgb,u.v6.rgb,f-1.0);}
 if(f<3.0){return mix(u.v6.rgb,u.v7.rgb,f-2.0);}
 return mix(u.v7.rgb,u.v8.rgb,f-3.0);
}
fn glow(uv:vec2f,center:vec2f,stop:f32)->f32{
 return saturate(1.0-length((uv-center)/max(center,1.0-center))/(stop*1.414214));
}
fn wallpaper(pixel:vec2f,size:vec2f)->vec4f{
 let uv=pixel/size;
 let day=u.v1.x>0.5;
 var bg=color(0x070f20u);
 if(day){bg=mix(color(0xd6e9ffu),color(0xfff8f1u),saturate((uv.x*0.63+uv.y*0.37)/0.70));
 bg=mix(bg,color(0xffdae6u),saturate((uv.x*0.63+uv.y*0.37-0.7)/0.3));}
 bg=mix(bg,color(0x472974u),glow(uv,vec2f(0.80,0.05),0.56)*0.60);
 bg=mix(bg,color(0x105563u),glow(uv,vec2f(0.68,0.85),0.48)*0.60);
 let breathe=u.v1.y;
 let a=(uv-0.5)/(1.0+0.12*breathe)+0.5-vec2f(breathe*0.04,0.0);
 let power=0.4*u.v1.z;
 bg=mix(bg,color(0xffac46u),glow(a,vec2f(0.89,0.29),0.28)*power);
 bg=mix(bg,color(0xef62e3u),glow(a,vec2f(0.73,0.75),0.37)*power);
 bg=mix(bg,color(0x46edffu),glow(a,vec2f(0.34,0.23),0.34)*power);
 let scale=max(0.01,min(size.x*0.72,size.y*1.12)/800.0);
 let delta=(pixel-size*vec2f(0.57,0.46))/scale;
 let p=vec2f(dot(delta,vec2f(0.857167,0.515038)),dot(delta,vec2f(-0.515038,0.857167)))+vec2f(400.0,370.0);
 var bars=array<vec4f,5>(u.v4,u.v5,u.v6,u.v7,u.v8);
 var heights=array<f32,5>(u.v2.x,u.v2.y,u.v2.z,u.v2.w,u.v3.x);
 for(var i=0;i<5;i++){
  let h=heights[i];
  let base=vec2f(40.0+f32(i)*148.0,(740.0-h)*0.5+bars[i].w);
  let q=p-base;
  let r=vec2f(62.0,h*0.5);
  let d=rect_distance(q-r,r,62.0);
  if(d>120.0){continue;}
  let c=bars[i].rgb;
  bg=mix(bg,c,0.34*(1.0-smoothstep(-80.0,80.0,d)));
  if(d>1.5/scale){continue;}
  let f=saturate(dot(q/vec2f(124.0,h),vec2f(1.0,0.25))/1.0625);
  var tint=c;
  var alpha=0.0;
  if(f<0.025){tint=mix(vec3f(1.0),c,f/0.025);alpha=mix(0.8,0.9,f/0.025);}
  else if(f<0.19){alpha=mix(0.9,0.35,(f-0.025)/0.165);}
  else if(f<0.54){alpha=mix(0.35,0.07,(f-0.19)/0.35);}
  else if(f<0.9){alpha=mix(0.07,0.52,(f-0.54)/0.36);}
  else{tint=mix(c,vec3f(1.0),(f-0.9)*10.0);alpha=mix(0.52,0.65,(f-0.9)*10.0);}
  bg=mix(bg,tint,alpha*saturate(0.5-d*scale));
  bg=mix(bg,vec3f(1.0),0.333*saturate(1.0-abs(d)*scale));
  if(q.y<100.0 && q.x<=61.0){
   let k=vec2f(q.x-61.0,min(q.y-65.0,0.0));
   bg=mix(bg,vec3f(1.0),0.65*saturate(0.5+(1.5-abs(length(k)-56.0))*scale));
  }
 }
 return vec4f(bg,1.0);
}
fn noise(i:f32)->f32{
 // sin((seed+i)*73.135) loses most of its fractional noise in f32. Reduce
 // seed on the CPU and advance by round(fract(73.135/tau)*2^32) per vertex.
 let turns=bitcast<i32>(u32(i)*2747906173u);
 let angle=u.v2.y+f32(turns)*(2.0*PI/4294967296.0);
 return fract(sin(angle)*42581.0);
}
fn segment_distance(p:vec2f,a:vec2f,b:vec2f)->f32{
 let d=b-a;
 return length(p-a-d*saturate(dot(p-a,d)/max(dot(d,d),0.000001)));
}
fn radial_vertex(angle:f32,radius:f32,ink:bool)->vec2f{
 let phase=u.v1.z;
 var r=radius;
 if(ink){
  r*=1.0+0.08*sin(angle*7.0+phase)+0.044*sin(angle*17.0-phase)+0.03*cos(angle*29.0);
 }
 return round((u.v3.xy+vec2f(cos(angle),sin(angle))*r)*100.0)*0.01;
}
fn radial_distance(p:vec2f,size:vec2f,ink:bool)->f32{
 let center=u.v3.xy;
 let q=p-center;
 let radius=length(max(center,size-center))*u.v2.x*select(1.01,1.23,ink);
 let radial=length(q)-radius;
 if(radius<0.01 || dot(q,q)==0.0 || abs(radial)>radius*0.16+u.v5.w*0.5+2.0){return radial;}
 // The original clip is a closed 64/128-segment path, including Ink's lobes.
 let stepAngle=2.0*PI/select(64.0,128.0,ink);
 let angle=floor(atan2(q.y,q.x)/stepAngle)*stepAngle;
 let a=radial_vertex(angle,radius,ink);
 let b=radial_vertex(angle+stepAngle,radius,ink);
 let d=b-a;
 if(dot(d,d)==0.0){return radial;}
 let outside=dot(p-a,vec2f(d.y,-d.x))>=0.0;
 var dist=segment_distance(p,a,b);
 if(ink){
  let before=radial_vertex(angle-stepAngle,radius,ink);
  let after=radial_vertex(angle+2.0*stepAngle,radius,ink);
  dist=min(dist,min(segment_distance(p,before,a),segment_distance(p,b,after)));
 }
 return select(-dist,dist,outside);
}
fn wave_vertex(i:f32,n:f32,height:f32,base:f32,amp:f32,cell:f32)->vec2f{
 let fx=i32(u.v1.x);
 let phase=u.v1.z;
 let y=i/n;
 var d=0.0;
 switch fx{
  case 0:{d=0.52*sin(y*6.0+phase)+0.14*cos(y*13.0-phase);}
  case 1:{d=0.37*sin(y*9.0+phase)+0.45*pow(abs(cos(y*12.0-phase*0.65)),6.0);}
  case 2:{d=0.33*sin(y*19.0+phase)+0.22*cos(y*41.0-phase)+0.48*(noise(i)-0.5);}
  case 4:{d=(y-0.5)*(1.0+0.55*u.v2.z);}
  case 6:{d=noise(i)*1.6-0.8;}
  default:{d=0.56*sin(y*5.0-phase)+0.29*cos(y*11.0+phase);}
 }
 if(fx!=6&&fx!=4){d+=u.v1.w*(0.14*sin(phase*1.7-y*8.0)+0.06*sin(phase*2.5+y*16.0));}
 var x=base+d*amp;
 if(fx==6){x=floor(x/cell+0.5)*cell;}
 return round(vec2f(x,y*height)*100.0)*0.01;
}
fn wave_distance(p:vec2f,size:vec2f,fx:i32)->f32{
 let q=vec2f(select(p.x,size.x-p.x,u.v2.w>0.5),p.y);
 let base=size.x*(1.0-u.v2.x);
 let amp=min(size.x*0.21,170.0)*sin(PI*u.v2.x);
 if(abs(base-q.x)>amp*1.2+u.v5.w*0.5+10.0){return base-q.x;}
 let cell=clamp(min(size.x,size.y)/10.0,3.0,14.0);
 let n=select(clamp(ceil(size.y/2.0),16.0,select(96.0,210.0,fx==2)),ceil(size.y/cell),fx==6);
 let i=clamp(floor(p.y/size.y*n),0.0,n-1.0);
 let a=wave_vertex(i,n,size.y,base,amp,cell);
 let b=wave_vertex(i+1.0,n,size.y,base,amp,cell);
 if(fx==6){
  // Pixel Dissolve uses a vertical segment followed by a horizontal one.
  let corner=vec2f(a.x,b.y);
  var dist=min(abs(q.x-a.x),segment_distance(q,corner,b));
  if(i>0.0){
   let before=wave_vertex(i-1.0,n,size.y,base,amp,cell);
   dist=min(dist,segment_distance(q,vec2f(before.x,a.y),a));
  }
  return select(-dist,dist,q.x<=a.x);
 }
 // Measure the perpendicular distance, so a steep stroke keeps its CSS width.
 let d=b-a;
 let side=dot(q-a,vec2f(-d.y,d.x));
 var dist=segment_distance(q,a,b);
 if(fx==2){
  // Organic Dissolve interpolates between noisy vertices. Include the two
  // adjoining edges when a tooth doubles back on itself.
  if(i>0.0){
   let before=wave_vertex(i-1.0,n,size.y,base,amp,cell);
   dist=min(dist,segment_distance(q,before,a));
  }
  if(i+1.0<n){
   let after=wave_vertex(i+2.0,n,size.y,base,amp,cell);
   dist=min(dist,segment_distance(q,b,after));
  }
 }else{
  let projection=dot(q-a,d)/max(dot(d,d),0.000001);
  let j=clamp(floor(i+projection),0.0,n-1.0);
  if(j!=i){
   let aa=wave_vertex(j,n,size.y,base,amp,cell);
   let bb=wave_vertex(j+1.0,n,size.y,base,amp,cell);
   dist=min(dist,segment_distance(q,aa,bb));
  }
 }
 return select(-dist,dist,side>=0.0);
}
fn transition(p:vec2f,size:vec2f,uv:vec2f)->vec4f{
 let fx=i32(u.v1.x);
 let t=u.v1.y;
 let old=textureSampleLevel(previous,smooth_sampler,uv,0.0);
 if(t<=0.0){return old;}
 if(t>=1.0){return vec4f(0.0);}
 if(fx==8){return old*(floor(255.0*(1.0-u.v2.x)+0.5)/255.0);}
 var dist=0.0;
 if(fx==3||fx==5){dist=radial_distance(p,size,fx==5);}
 else{dist=wave_distance(p,size,fx);}
 let dpi=u.v0.w;
 let masked=old*saturate(dist*dpi+0.5);
 let glowAlpha=saturate((u.v5.w*0.5-abs(dist))*dpi+0.5)*u.v7.w;
 let lineAlpha=saturate((u.v6.w*0.5-abs(dist))*dpi+0.5)*u.v8.w;
 var tint=color(u32(u.v4.w));
 if(fx==7){tint=spectrum((p.y-u.v3.z)/u.v3.w);}
 let stroke=select(vec3f(1.0),tint,fx==7);
 let fade=saturate(min(t,1.0-t)*12.0);
 // The SVG front group fades once, after the fine line covers its wider glow.
 let front=mix(vec4f(tint,1.0)*glowAlpha,vec4f(stroke,1.0),lineAlpha)*fade;
 return masked*(1.0-front.a)+front;
}
@fragment fn gallery_fragment(@builtin(position) position:vec4f)->@location(0) vec4f{
 let mode=i32(-u.v0.z)-100;
 let dpi=u.v0.w;
 let p=(position.xy-u.v21.xy)/dpi;
 let size=u.v0.xy/dpi;
 let tex=vec2f(textureDimensions(previous,0));
 if(mode==1){return wallpaper(p,size);}
 if(mode==3 || mode==6){
  let radius=min(u.v9.x,0.5*min(size.x,size.y));
  if(radius>0.0 && rect_distance(p-size*0.5,size*0.5,radius)>0.0){discard;}
  if(mode==6){return textureSampleLevel(previous,smooth_sampler,position.xy/tex,0.0);}
  return transition(p,size,position.xy/tex);
 }
 if(mode==7){
  let delta=p-u.v1.xy;
  // Invert translate * perspective * rotateY * rotateZ * scale in that order.
  // Perspective operates on the projected X coordinate before undoing Z.
  let yrot=u.v2.z;
  let divisor=cos(yrot)-delta.x*sin(yrot)*u.v4.x;
  if(divisor<=0.0){discard;}
  let plane=vec2f(delta.x,delta.y*cos(yrot))/divisor;
  let angle=u.v2.w;
  let rot=vec2f(dot(plane,vec2f(cos(angle),sin(angle))),dot(plane,vec2f(-sin(angle),cos(angle))));
  let q=rot/u.v2.xy;
  let d=rect_distance(q,u.v1.zw*0.5,u.v3.w);
  let edge=d*min(u.v2.x,u.v2.y)*dpi;
  let src=u.v21.xy+(u.v3.xy+q)*dpi;
  if(edge>0.5 || any(src<vec2f(0.0)) || any(src>=tex)){discard;}
  return textureSampleLevel(previous,smooth_sampler,src/tex,0.0)*(saturate(0.5-edge)*u.v3.z);
 }
 let delta=p-u.v1.xy;
 // The title bar meets the body along a straight divider.
 let rimRadius=select(u.v2.w,0.0,u.v3.y>0.5 && p.y>size.y*0.5);
 let depth=-rect_distance(p-size*0.5,size*0.5,rimRadius);
 let lip=u.v3.w<0.0;
 let strength=abs(u.v3.w);
 let d=depth/strength;
 let f=length(delta)/u.v1.z;
 let fall=select(saturate(1.0-f),1.0-smoothstep(0.0,96.0/110.0,f),lip);
 var weight=select(0.22*(3.0-d)/1.3,1.0-0.78*(d-0.8)/0.9,d<1.7);
 weight=select(weight,0.2+d,d<0.8);
 weight=select(weight,1.0-depth/1.6,lip);
 let alpha=saturate(weight*u.v1.w*pow(fall,u.v3.x))*saturate(0.5+depth*dpi);
 return vec4f(u.v2.rgb,1.0)*alpha*u.v21.z;
}
