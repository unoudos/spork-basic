const taps=new Float32Array(64).fill(1/64);
const N=240000;const xi=new Float32Array(N),xq=new Float32Array(N);
for(let k=0;k<N;k++){xi[k]=Math.sin(k*0.01);xq[k]=Math.cos(k*0.01);}
function fir(x,d){const out=[];for(let i=64;i<x.length;i+=d){let a=0;for(let k=0;k<64;k++)a+=taps[k]*x[i-k];out.push(a);}return out;}
function fm(i,q){let s=0,pi=i[0],pq=q[0];for(let k=1;k<i.length;k++){const re=i[k]*pi+q[k]*pq,im=q[k]*pi-i[k]*pq;s+=Math.atan2(im,re);pi=i[k];pq=q[k];}return s;}
const t0=performance.now();let tot=0;
for(let b=0;b<10;b++){const fi=fir(xi,10),fq=fir(xq,10);tot+=fm(fi,fq);}
console.log("js resultado",tot);console.log("js segundos",(performance.now()-t0)/1000);
