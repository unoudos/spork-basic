import load from './pimos.rs.js';

const m = await load();
console.log(m.saluda('Victor'));
console.log(m.primos(2000000));