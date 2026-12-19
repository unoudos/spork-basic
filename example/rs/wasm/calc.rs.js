// calc.rs.wasm: funciones de rs{}. Uso:  import load from './calc.rs.js';  const m = await load();  m.suma(...)
const __SIG = [{name:"suma",params:[{type:"i64"},{type:"i64"}],returns:"i64"},{name:"media",params:[{type:"f64"},{type:"f64"}],returns:"f64"},{name:"saluda",params:[{type:"&str"}],returns:"String"},{name:"par",params:[{type:"i64"}],returns:"bool"}];

const __enc = new TextEncoder(), __dec = new TextDecoder();
async function __load(src) {
  const bytes = src instanceof Uint8Array ? src : new Uint8Array(await (await fetch(src)).arrayBuffer());
  const { instance } = await WebAssembly.instantiate(bytes, {});
  const x = instance.exports, V = 24; // Val { i: i64 @0, f: f64 @8, p: u32 @16, n: u32 @20 }
  const api = {};
  for (const fn of __SIG) {
    api[fn.name] = (...args) => {
      const base = x.__spk_alloc(V * (args.length + 1)), strs = [];
      let dv = new DataView(x.memory.buffer);
      args.forEach((v, k) => {
        const o = base + V * k, t = fn.params[k].type;
        if (t === 'i64') dv.setBigInt64(o, BigInt(v), true);
        else if (t === 'f64') dv.setFloat64(o + 8, +v, true);
        else if (t === 'bool') dv.setBigInt64(o, v ? 1n : 0n, true);
        else { const b = __enc.encode(String(v)), p = x.__spk_alloc(b.length || 1); new Uint8Array(x.memory.buffer, p, b.length).set(b); dv = new DataView(x.memory.buffer); dv.setUint32(o + 16, p, true); dv.setUint32(o + 20, b.length, true); strs.push([p, b.length || 1]); }
      });
      const out = base + V * args.length;
      x['__spk_' + fn.name](base, out);
      dv = new DataView(x.memory.buffer);
      let r;
      switch (fn.returns) {
        case 'i64': { const b = dv.getBigInt64(out, true); r = (b >= -9007199254740991n && b <= 9007199254740991n) ? Number(b) : b; break; }
        case 'f64': r = dv.getFloat64(out + 8, true); break;
        case 'bool': r = dv.getBigInt64(out, true) !== 0n; break;
        case 'String': { const p = dv.getUint32(out + 16, true), n = dv.getUint32(out + 20, true); r = __dec.decode(new Uint8Array(x.memory.buffer, p, n)); x.__spk_free(p, n); break; }
        default: r = undefined;
      }
      for (const [p, n] of strs) x.__spk_free(p, n);
      x.__spk_free(base, V * (args.length + 1));
      return r;
    };
  }
  Object.defineProperty(api, '__sig', { value: Object.fromEntries(__SIG.map(f => [f.name, f])) });
  return api;
}

export default function load(src = new URL('calc.rs.wasm', import.meta.url)) { return __load(src); }
