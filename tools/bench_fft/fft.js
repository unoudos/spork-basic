const n=4096;const rev=new Int32Array(n),cs=new Float64Array(n),sn=new Float64Array(n);
const bits=Math.log2(n);
for(let i=0;i<n;i++){let r=0,x=i;for(let b=0;b<bits;b++){r=r*2+x%2;x=Math.floor(x/2);}rev[i]=r;cs[i]=Math.cos(2*Math.PI*i/n);sn[i]=-Math.sin(2*Math.PI*i/n);}
function fft(re,im){for(let i=0;i<n;i++){const j=rev[i];if(j>i){let t=re[i];re[i]=re[j];re[j]=t;t=im[i];im[i]=im[j];im[j]=t;}}
for(let len=2;len<=n;len*=2){const half=len/2,step=n/len;for(let i=0;i<n;i+=len){for(let k=0;k<half;k++){const w=k*step,a=i+k,b=a+half;
const tr=re[b]*cs[w]-im[b]*sn[w],ti=re[b]*sn[w]+im[b]*cs[w];re[b]=re[a]-tr;im[b]=im[a]-ti;re[a]+=tr;im[a]+=ti;}}}}
const re=new Float64Array(n),im=new Float64Array(n);let t0=performance.now(),chk=0;
for(let r=0;r<2000;r++){for(let i=0;i<n;i++){re[i]=Math.sin(2*Math.PI*100*i/n)+0.001*r;im[i]=0;}fft(re,im);chk+=re[100]*re[100]+im[100]*im[100];}
console.log("js bin100 chk",chk);console.log("js ms (2000 FFT de 4096)",performance.now()-t0);
t0=performance.now();for(let r=0;r<2000;r++)fft(re,im);console.log("js ms solo FFT",performance.now()-t0);
