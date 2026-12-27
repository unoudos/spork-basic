// Medición de rendimiento (tiempos en ms). Ejecutar: bun example/bench/basico.js
const fib=n=>n<2?n:fib(n-1)+fib(n-2)
function primos(n){let c=0;for(let i=2;i<n;i++){let p=true,d=2;while(d*d<=i){if(i%d===0){p=false;break}d++}if(p)c++}return c}
function arrays(n){const v=[];for(let i=0;i<n;i++)v.push(i%1000);let s=0;for(let r=0;r<20;r++)for(let i=0;i<v.length;i++)s+=v[i];return s}
function textos(n){const d=new Map();for(let i=0;i<n;i++){const k="k"+i%5000;d.set(k,(d.get(k)??0)+1)}return d.size}
for(const [nom,f,a] of [["fib",fib,35],["primos",primos,3000000],["arrays",arrays,2000000],["textos",textos,2000000]]){const t=Date.now();console.log(f(a));console.log(nom,"ms",Date.now()-t)}
