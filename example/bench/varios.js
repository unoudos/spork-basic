// Medición de rendimiento (tiempos en ms). Ejecutar: bun example/bench/varios.js
let t=Date.now();const fin=n=>{console.log(n,"ms",Date.now()-t);t=Date.now()}
let s=0;for(let i=0;i<20000000;i++)s+=Math.sqrt(i)*0.5;console.log(s>0);fin("float")
const ps=[];for(let i=0;i<1000;i++)ps.push({x:i,y:1});let a=0;for(let r=0;r<5000;r++)for(const p of ps)a+=p.x*p.y;console.log(a);fin("structs")
let txt="";for(let i=0;i<2000000;i++)txt+="a";let c=0;for(let i=0;i<txt.length;i++)if(txt[i]==="a")c++;console.log(c);fin("indice_texto")
const v=[];for(let i=0;i<1000000;i++)v.push(i);let z=0;for(let r=0;r<10;r++)z+=v.filter(x=>x%3===0).map(x=>x*2).length;console.log(z);fin("filter_map")
let q=0;for(let i=0;i<300000;i++){const w="uno,dos,tres,cuatro".split(",");q+=w.join("-").length}console.log(q);fin("split_join")
const m=new Map();const cam=n=>{if(n<2)return n;let r=m.get(n);if(r===undefined){r=(cam(n-1)+cam(n-2))%1000000007;m.set(n,r)}return r}
for(let r=0;r<200000;r++)q+=cam(90);console.log(q);fin("memo")
