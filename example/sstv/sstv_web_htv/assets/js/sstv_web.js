// Generado por spk (#@html). No lo edites a mano.
const SB_WEB = typeof document !== 'undefined';
const SB_FS = (!SB_WEB && typeof require !== 'undefined') ? require('fs') : null;
const SB_MIN = -(2n ** 63n), SB_MAX = 2n ** 63n - 1n;
class SbError extends Error { constructor(msg, noLine) { super(msg); this.noLine = !!noLine; } }
class SbExit { constructor(code) { this.code = code; } }
const sb_lineNames = new Map();
const sb_at = l => sb_lineNames.get(l) ?? ('línea ' + l);
let sb_buf = [], sb_buflen = 0;
function sb_write(s) {
if (SB_WEB) { const e = document.getElementById('spork-console'); if (e) { e.append(document.createTextNode(s)); e.scrollTop = e.scrollHeight; } console.log(s.replace(/\n$/, '')); return; }
sb_buf.push(s); sb_buflen += s.length; if (sb_buflen > 65536) sb_flush();
}
function sb_flush() { if (SB_FS && sb_buf.length) { const t = sb_buf.join(''); sb_buf = []; sb_buflen = 0; let b = Buffer.from(t, 'utf8'), o = 0; while (o < b.length) { try { o += SB_FS.writeSync(1, b, o); } catch (e) { if (e.code !== 'EAGAIN') throw e; } } } }
function sb_errln(t) { if (SB_WEB) { const e = document.getElementById('spork-console'); if (e) e.append(document.createTextNode(t + '\n')); console.error(t); } else { sb_flush(); try { SB_FS.writeSync(2, t + '\n'); } catch (e) {} } }
function sb_fmt(f) {
if (Number.isNaN(f)) return 'NaN';
if (!Number.isFinite(f)) return f > 0 ? 'inf' : '-inf';
const r = Number(f.toPrecision(15));
if (Number.isInteger(r) && Math.abs(r) < 1e15) return (Object.is(r, -0) ? '-0' : String(r)) + '.0';
let s = String(r);
if (/e/i.test(s)) s = r.toLocaleString('en-US', { useGrouping: false, maximumFractionDigits: 20 });
return s;
}
function sb_show(v, top) {
switch (typeof v) {
case 'bigint': return v.toString();
case 'number': return sb_fmt(v);
case 'boolean': return String(v);
case 'string': return top ? v : '"' + v + '"';
case 'function': return '<fn>';
case 'undefined': return '';
}
if (v === null) return '';
if (Array.isArray(v)) return '[' + v.map(x => sb_show(x)).join(', ') + ']';
if (v instanceof Map) return '{' + [...v].map(([k, x]) => sb_show(k) + ': ' + sb_show(x)).join(', ') + '}';
if (v.sbShow) return v.sbShow();
return String(v);
}
const sb_str = v => sb_show(v, true);
function sb_print(...a) { sb_write(a.map(x => sb_show(x, true)).join(' ') + '\n'); }
function sb_cp(x) {
if (x === null || typeof x !== 'object') return x;
if (Array.isArray(x)) return x.map(sb_cp);
if (x instanceof Map) { const n = new Map(); for (const [k, v] of x) n.set(k, sb_cp(v)); return n; }
if (x.sbCopy) return x.sbCopy();
return x;
}
const sb_cps = s => Array.from(s);
let sb_bs = '', sb_bb = true;
const sb_bmp = s => s === sb_bs ? sb_bb : (sb_bs = s, sb_bb = !/[\ud800-\udfff]/.test(s));
const sb_cpn = s => sb_bmp(s) ? s.length : Array.from(s).length;
function sb_idx(b, i) {
if (typeof i === 'number' && i >= 0 && i < b.length && Array.isArray(b)) return b[i];
if (Array.isArray(b)) { if (i < 0n || i >= BigInt(b.length)) throw new SbError('índice ' + i + ' fuera de rango (len ' + b.length + ')'); return b[Number(i)]; }
if (typeof b === 'string') { if (sb_bmp(b)) { if (i < 0n || i >= BigInt(b.length)) throw new SbError('índice ' + i + ' fuera de rango (len ' + b.length + ')'); return b[Number(i)]; } const c = sb_cps(b); if (i < 0n || i >= BigInt(c.length)) throw new SbError('índice ' + i + ' fuera de rango (len ' + c.length + ')'); return c[Number(i)]; }
if (b instanceof Map) { if (!b.has(i)) throw new SbError('la clave ' + sb_show(i) + ' no existe en el diccionario'); return b.get(i); }
throw new SbError('no se puede indexar');
}
const sb_iter = x => typeof x === 'string' ? (sb_bmp(x) ? x.split('') : sb_cps(x)) : x instanceof Map ? [...x.keys()] : x.slice();
const sb_replace = (s, f, t) => f === '' ? s : s.split(f).join(t);
const sb_split = (s, sep) => sep === '' ? (sb_bmp(s) ? s.split('') : sb_cps(s)) : s.split(sep);
const sb_join = (a, sep) => a.join(sep);
function sb_int(x) {
if (typeof x === 'bigint') return x;
if (typeof x === 'boolean') return x ? 1n : 0n;
if (typeof x === 'number') { if (Number.isNaN(x)) return 0n; if (x >= 9.223372036854776e18) return SB_MAX; if (x <= -9.223372036854776e18) return SB_MIN; return BigInt(Math.trunc(x)); }
const t = x.trim(); if (!/^[+-]?\d+$/.test(t)) throw new SbError("'" + x + "' no es un int"); const v = BigInt(t); if (v > SB_MAX || v < SB_MIN) throw new SbError("'" + x + "' no es un int"); return v;
}
function sb_float(x) {
if (typeof x === 'number') return x; if (typeof x === 'bigint') return Number(x); if (typeof x === 'boolean') return x ? 1 : 0;
const t = x.trim(); if (t === '' || !/^[+-]?(\d+\.?\d*([eE][+-]?\d+)?|\.\d+([eE][+-]?\d+)?|inf|nan|infinity)$/i.test(t)) throw new SbError("'" + x + "' no es un float"); return Number(t);
}
const sb_sqrt = x => Math.sqrt(Number(x)), sb_abs = x => typeof x === 'bigint' ? (x < 0n ? -x : x) : Math.abs(x), sb_n = x => Number(x);
let sb_args = [];
function sb_done(code) { sb_flush(); if (code !== 0 && !SB_WEB) process.exit(code); }
function sb_frames(st) { const r = []; for (const l of String(st).split('\n')) { const m = /([^\s()@]+):(\d+):\d+\)?\s*$/.exec(l); if (m) r.push([m[1], +m[2]]); } return r; }
function sb_lineOf(e) {
if (e && e.sbLine) return e.sbLine;
try {
const p = sb_frames(sb_p0)[0]; if (!p) return 0;
for (const [f, n] of sb_frames(e.stack)) {
if (f !== p[0] || n < p[1]) continue;
const rel = n - p[1]; let l = 0;
for (let i = 0; i < sb_map.length && sb_map[i] <= rel; i += 2) l = sb_map[i + 1];
return l;
}
} catch (_) {}
return 0;
}
let sb_ln = 0;
function sb_fail(e) {
if (e instanceof SbExit) return e.code;
if (e instanceof SbError) { sb_flush(); sb_errln('Error de ejecución: ' + (e.noLine || !(sb_ln = sb_lineOf(e)) ? '' : sb_at(sb_ln) + ': ') + e.message); return 1; }
if (e instanceof RangeError && /call stack/i.test(e.message)) { sb_flush(); sb_errln('Error de ejecución: desbordamiento de pila'); return 1; }
throw e;
}
function sb_run(body) {
let r;
try { r = body(); } catch (e) { return sb_done(sb_fail(e)); }
if (r && typeof r.then === 'function') r.then(() => sb_done(0), e => sb_done(sb_fail(e))); else sb_done(0);
}
const nat_math_sqrt = Math.sqrt, nat_math_abs = Math.abs, nat_math_sin = Math.sin, nat_math_cos = Math.cos, nat_math_tan = Math.tan;
const nat_math_exp = Math.exp, nat_math_log = Math.log, nat_math_log2 = Math.log2, nat_math_log10 = Math.log10, nat_math_floor = Math.floor, nat_math_ceil = Math.ceil;
const nat_math_round = x => !Number.isFinite(x) ? x : (x < 0 ? -Math.floor(-x + 0.5) : Math.floor(x + 0.5));
const nat_math_trunc = Math.trunc, nat_math_cbrt = Math.cbrt, nat_math_pow = Math.pow, nat_math_atan2 = Math.atan2, nat_math_hypot = Math.hypot;
function sb_ck53(r) { if (r > 9007199254740991 || r < -9007199254740991) sb_ovf(); return r + 0; }
function sb_ovf() { throw new SbError('int fuera del rango de int53'); }
function sb_ovfl(l) { const e = new SbError('int fuera del rango de int53'); e.sbLine = l; return e; }
function sb_oob(b, i) { throw new SbError('índice ' + i + ' fuera de rango (len ' + b.length + ')'); }
function sb_idiv(a, b) { if (b === 0) throw new SbError('división por cero'); return (a - a % b) / b + 0; }
function sb_irem(a, b) { if (b === 0) throw new SbError('división por cero'); return a % b + 0; }
function sb_at53(b, i) {
if (Array.isArray(b)) { if (i >= 0 && i < b.length) return b[i]; throw new SbError('índice ' + i + ' fuera de rango (len ' + b.length + ')'); }
if (b instanceof Map) { if (!b.has(i)) throw new SbError('la clave ' + (typeof i === 'number' ? String(i) : sb_show(i)) + ' no existe en el diccionario'); return b.get(i); }
return sb_idx(b, BigInt(i));
}
function sb_put53(b, i, v) {
if (Array.isArray(b)) { if (i >= 0 && i < b.length) { b[i] = v; return; } throw new SbError('índice ' + i + ' fuera de rango (len ' + b.length + ')'); }
b.set(i, v);
}
const sb_len53 = x => typeof x === 'string' ? sb_cpn(x) : x instanceof Map ? x.size : x.length;
function sb_int53(x) { if (typeof x === 'number') return Number.isNaN(x) ? 0 : sb_ck53(Math.trunc(x)); return sb_ck53(Number(sb_int(x))); }
// ---- programa ----
const sb_p0=new Error().stack;
const sb_map=[2,0,123,2000011,125,2000012,127,2000013,130,2000027,131,2000028,132,2000029,136,2000030,137,2000031,138,2000032,139,2000033,140,2000034,143,2000035,144,2000036,145,2000037,146,2000038,149,2000039,150,2000040,152,2000042,155,2000048,156,2000049,157,2000050,158,2000051,161,2000056,164,2000057,165,2000058,166,2000059,167,2000060,168,2000061,169,2000062,170,2000064,171,2000065,172,2000066,173,2000067,174,2000068,175,2000069,176,2000070,178,2000073,179,2000074,180,2000075,181,2000076,182,2000077,188,2000079,196,2000084,207,2000085,210,2000095,214,2000096,218,2000097,222,2000098,226,2000100,229,2000102,232,2000103,236,2000140,237,2000141,238,2000142,239,2000143,240,2000144,241,2000145,245,2000146,249,2000147,259,2000148,260,2000149,261,2000150,271,2000155,272,2000156,273,2000157,274,2000158,275,2000159,276,2000160,277,2000161,278,2000162,279,2000163,280,2000164,281,2000165,282,2000166,283,2000167,284,2000168,285,2000169,286,2000170,287,2000171,291,2000173,292,2000174,293,2000175,294,2000176,295,2000177,296,2000178,297,2000179,298,2000180,302,2000181,306,2000182,307,2000183,310,2000184,311,2000185,312,2000186,313,2000187,314,2000188,315,2000189,316,2000190,320,2000191,321,2000192,324,2000193,329,2000194,336,2000173,337,2000174,338,2000175,339,2000176,340,2000177,341,2000178,342,2000179,343,2000180,349,2000181,355,2000182,360,2000183,363,2000184,364,2000185,365,2000186,366,2000187,367,2000188,372,2000189,373,2000190,381,2000191,386,2000192,389,2000193,394,2000194,400,2000197,401,2000198,402,2000199,403,2000200,404,2000201,405,2000202,406,2000203,407,2000204,408,2000205,409,2000206,410,2000207,411,2000208,412,2000209,413,2000210,414,2000211,417,2000215,420,2000216,423,2000220,425,2000221,428,2000222,431,2000225,434,2000229,436,2000230,438,2000231,445,2000232,448,2000233,449,2000234,450,2000235,454,2000237,456,2000238,457,2000239,463,2000237,465,2000238,470,2000239,475,2000241,478,2000242,481,2000247,483,2000248,485,2000249,492,2000250,495,2000251,496,2000252,497,2000253,498,2000254,499,2000255,500,2000256,501,2000257,502,2000258,503,2000259,507,2000261,508,2000262,509,2000263,510,2000264,513,2000265,514,2000266,515,2000267,516,2000268,517,2000269,518,2000270,522,2000261,523,2000262,524,2000263,529,2000264,532,2000265,533,2000266,534,2000267,535,2000268,536,2000269,537,2000270,540,2000272,543,2000273,546,2000276,549,2000277,552,2000306,553,2000307,554,2000308,562,2000309,571,2000310,576,2000313,579,2000316,582,2000319,583,2000320,585,2000321,587,2000322,590,2000325,593,2000329,595,2000331,596,2000332,597,2000333,600,2000334,603,2000335,604,2000336,605,2000337,607,2000339,610,2000343,611,2000344,613,2000345,618,2000351,619,2000352,620,2000353,621,2000354,622,2000355,623,2000356,624,2000357,625,2000358,626,2000359,627,2000360,628,2000361,631,2000362,633,2000364,638,2000365,640,2000367,642,2000369,647,2000370,650,2000372,653,2000374,656,2000378,663,2000379,666,2000380,669,2000385,670,2000386,673,2000387,674,2000388,675,2000389,676,2000390,679,2000391,681,2000392,682,2000393,683,2000394,686,2000395,689,2000397,691,2000399,692,2000400,693,2000401,695,2000402,697,2000403,701,2000408,703,2000409,704,2000410,707,2000411,710,2000412,716,2000414,719,2000418,720,2000419,722,2000420,723,2000421,724,2000422,726,2000424,727,2000425,728,2000426,729,2000427,732,2000428,733,2000429,736,2000430,737,2000431,740,2000432,741,2000433,744,2000434,745,2000435,746,2000436,747,2000437,748,2000438,750,2000440,756,2000442,759,2000446,761,2000448,762,2000449,764,2000450,772,2000451,775,2000453,778,2000457,779,2000458,782,2000459,783,2000460,784,2000461,786,2000462,791,2000463,792,2000464,793,2000465,795,2000466,797,2000467,798,2000468,802,2000469,813,2000470,814,2000471,818,2000473,819,2000474,825,2000478,826,2000479,827,2000480,828,2000481,829,2000482,832,2000483,833,2000484,836,2000485,837,2000486,838,2000487,839,2000488,843,2000489,845,2000491,846,2000492,847,2000493,848,2000494,850,2000496,851,2000497,855,2000498,856,2000499,859,2000500,871,2000501,877,2000503,878,2000504,884,2000507,887,2000508,888,2000509,889,2000510,890,2000511,893,2000514,894,2000515,895,2000516,896,2000517,898,2000519,901,2000520,902,2000521,903,2000522,906,2000527,907,2000528,908,2000529,909,2000530,910,2000531,911,2000532,912,2000533,913,2000534,916,2000535,917,2000536,920,2000537,921,2000538,924,2000539,925,2000540,926,2000541,927,2000542,929,2000544,930,2000545,933,2000549,934,2000550,937,2000551,938,2000552,939,2000553,940,2000554,947,2000558,948,2000559,949,2000560,950,2000561,951,2000562,952,2000563,953,2000564,954,2000565,955,2000566,957,2000567,961,2000568,962,2000569,968,2000570,969,2000571,970,2000572,971,2000573,972,2000574,973,2000575,974,2000576,975,2000577,981,2000579,982,2000580,983,2000581,984,2000582,985,2000583,988,2000584,989,2000585,990,2000586,991,2000587,992,2000588,994,2000590,997,2000591,999,2000593,1008,2000598,1009,2000599,1012,2000600,1013,2000601,1023,2000602,1024,2000603,1025,2000604,1026,2000605,1028,2000607,1029,2000608,1030,2000609,1031,2000610,1035,2000611,1036,2000612,1040,2000617,1041,2000618,1044,2000619,1047,2000620,1050,2000621,1056,2000628,1057,2000629,1065,2000630,1068,2000633,1072,2000634,1079,2000635,1080,2000636,1081,2000637,1082,2000638,1083,2000639,1084,2000640,1085,2000641,1089,2000644,1092,2000647,1093,2000648,1096,2000649,1097,2000650,1100,2000651,1103,2000661,1104,2000662,1105,2000663,1106,2000664,1107,2000665,1108,2000666,1109,2000667,1112,2000668,1113,2000669,1121,2000674,1123,2000675,1127,2000680,1129,2000681,1131,2000682,1134,2000687,1136,2000689,1138,2000690,1139,2000691,1140,2000692,1141,2000693,1144,2000694,1147,2000695,1151,2000697,1154,2000701,1156,2000702,1158,2000703,1161,2000707,1162,2000708,1163,2000709,1164,2000710,1168,2000712,1172,2000713,1173,2000714,1175,2000716,1176,2000717,1177,2000718,1178,2000719,1184,2000721,1189,2000722,1190,2000724,1192,2000726,1193,2000727,1197,2000728,1201,2000730,1204,2000731,1210,2000734,1211,2000735,1212,2000736,1213,2000737,1215,2000738,1216,2000739,1217,2000740,1218,2000741,1219,2000742,1227,2000746,1229,2000747,1230,2000748,1233,2000749,1234,2000750,1236,2000751,1238,2000752,1241,2000753,1246,2000754,1251,2000758,1252,2000759,1255,2000764,1256,2000765,1257,2000766,1258,2000767,1261,2000770,1262,2000771,1263,2000772,1264,2000773,1265,2000774,1267,2000775,1271,2000776,1272,2000777,1273,2000778,1277,2000780,1278,2000781,1279,2000782,1286,2000784,1291,2000787,1294,2000792,1295,2000793,1296,2000794,1300,2000795,1307,2000796,1309,2000798,1310,2000799,1318,2000800,1323,2000801,1324,2000802,1325,2000803,1326,2000804,1330,2000807,1331,2000808,1332,2000809,1333,2000810,1334,2000811,1335,2000812,1336,2000813,1337,2000814,1338,2000815,1339,2000816,1341,2000818,1343,2000819,1345,2000820,1346,2000821,1347,2000822,1348,2000823,1349,2000824,1350,2000825,1351,2000826,1352,2000827,1353,2000828,1355,2000830,1361,2000832,1367,2000834,1369,2000835,1371,2000836,1374,3000015,1377,3000016,1380,3000017,1383,3000020,1385,3000021,1387,3000022,1390,3000025,1394,3000029,1395,3000030,1396,3000031,1399,3000034,1402,3000037,1404,3000038,1406,3000039,1410,3000044,1413,3000045,1416,3000046,1419,3000047,1424,3000049,1427,3000054,1428,3000055,1429,3000056,1430,3000058,1432,3000060,1434,3000061,1436,3000063,1437,3000064,1438,3000065,1442,3000067,1443,3000068,1446,3000069,1447,3000070,1450,3000071,1456,3000067,1457,3000068,1460,3000069,1461,3000070,1464,3000071,1469,3000073,1470,3000074,1471,3000075,1477,3000077,1479,3000079,1480,3000080,1481,3000081,1483,3000083,1485,3000085,1486,3000086,1489,3000087,1490,3000088,1493,3000089,1496,3000094,1499,3000095,1501,3000096,1503,3000097,1506,3000101,1509,3000102,1512,3000107,1513,3000108,1514,3000109,1516,3000110,1518,3000111,1520,3000112,1521,3000113,1522,3000114,1523,3000115,1524,3000116,1525,3000117,1526,3000118,1528,3000119,1529,3000120,1531,3000121,1533,3000122,1534,3000123,1535,3000124,1537,3000125,1538,3000126,1540,3000127,1541,3000128,1543,3000129,1544,3000130,1545,3000131,1546,3000132,1547,3000133,1550,3000134,1551,3000135,1552,3000136,1553,3000137,1554,3000138,1555,3000139,1556,3000140,1558,3000141,1559,3000142,1560,3000143,1561,3000144,1562,3000145,1565,3000146,1566,3000147,1567,3000148,1568,3000149,1578,3000155,1579,3000156,1581,3000158,1584,3000159,1585,3000160,1586,3000161,1591,3000162,1592,3000163,1594,3000165,1600,3000167,1601,3000168,1602,3000169,1604,3000170,1606,3000171,1607,3000172,1608,3000173,1613,3000174,1617,11,1618,12,1621,15,1622,16,1625,18,1628,2000043,1668,2000141,1676,2000143,1684,2000222,1692,2000313,1708,2000316,1724,2000325,1740,2000333,1748,2000334,1756,2000521,1764,2000551,1772,2000552,1780,2000635,1788,2000651,1796,2000675,1812,2000794,1820,3000079,1828,3000081,1844,3000089,1852,3000160,1860,3000168,1868,1000011,1869,1000012,1870,1000013,1871,2000005,1872,2000006,1873,2000007,1874,2000008,1875,2000023,1876,2000024,1877,2000091,1878,2000092,1879,2000108,1880,2000109,1881,2000110,1882,2000111,1883,2000112,1884,2000113,1885,2000114,1886,2000115,1887,2000116,1888,2000117,1889,2000118,1890,2000119,1891,2000120,1892,2000121,1893,2000122,1894,2000123,1895,2000124,1896,2000125,1897,2000126,1898,2000127,1899,2000128,1900,2000129,1901,2000130,1902,2000131,1903,2000132,1904,2000133,1905,2000134,1906,2000135,1907,2000137,1908,2000283,1909,2000284,1910,2000285,1911,2000286,1912,2000287,1913,2000288,1914,2000289,1915,2000290,1916,2000291,1917,2000292,1918,2000293,1919,2000294,1920,2000295,1921,2000296,1922,2000297,1923,2000298,1924,2000299,1925,2000301,1926,2000302,1927,2000303,1928,2000655,1929,2000656,1930,2000657,1931,2000658,1932,3000005,1933,3000006,1934,3000007,1935,3000008,1936,3000009,1937,3000010,1938,3000011,1939,3000012,1940,3000013,1941,21,1942,22,1945,24];
class dsp__Modo {
constructor(nombre, vis, w, h, tipo, sync, scan, linea, rows, off0, off1, off2, off3, first, fin, ini, pre, sep, scott) {
this.nombre = nombre;
this.vis = vis;
this.w = w;
this.h = h;
this.tipo = tipo;
this.sync = sync;
this.scan = scan;
this.linea = linea;
this.rows = rows;
this.off0 = off0;
this.off1 = off1;
this.off2 = off2;
this.off3 = off3;
this.first = first;
this.fin = fin;
this.ini = ini;
this.pre = pre;
this.sep = sep;
this.scott = scott;
}
sbShow() { return "dsp.Modo { " + "nombre: " + sb_show(this.nombre) + ", " + "vis: " + sb_show(BigInt(this.vis)) + ", " + "w: " + sb_show(BigInt(this.w)) + ", " + "h: " + sb_show(BigInt(this.h)) + ", " + "tipo: " + sb_show(BigInt(this.tipo)) + ", " + "sync: " + sb_show(this.sync) + ", " + "scan: " + sb_show(this.scan) + ", " + "linea: " + sb_show(this.linea) + ", " + "rows: " + sb_show(BigInt(this.rows)) + ", " + "off0: " + sb_show(this.off0) + ", " + "off1: " + sb_show(this.off1) + ", " + "off2: " + sb_show(this.off2) + ", " + "off3: " + sb_show(this.off3) + ", " + "first: " + sb_show(this.first) + ", " + "fin: " + sb_show(this.fin) + ", " + "ini: " + sb_show(this.ini) + ", " + "pre: " + sb_show(this.pre) + ", " + "sep: " + sb_show(this.sep) + ", " + "scott: " + sb_show(this.scott) + " }"; }
sbFields() { return [["nombre", this.nombre], ["vis", this.vis], ["w", this.w], ["h", this.h], ["tipo", this.tipo], ["sync", this.sync], ["scan", this.scan], ["linea", this.linea], ["rows", this.rows], ["off0", this.off0], ["off1", this.off1], ["off2", this.off2], ["off3", this.off3], ["first", this.first], ["fin", this.fin], ["ini", this.ini], ["pre", this.pre], ["sep", this.sep], ["scott", this.scott]]; }
sbCopy() { return new dsp__Modo(sb_cp(this.nombre), sb_cp(this.vis), sb_cp(this.w), sb_cp(this.h), sb_cp(this.tipo), sb_cp(this.sync), sb_cp(this.scan), sb_cp(this.linea), sb_cp(this.rows), sb_cp(this.off0), sb_cp(this.off1), sb_cp(this.off2), sb_cp(this.off3), sb_cp(this.first), sb_cp(this.fin), sb_cp(this.ini), sb_cp(this.pre), sb_cp(this.sep), sb_cp(this.scott)); }
}
class dsp__Ev {
constructor(tipo, n, texto, ini, largo) {
this.tipo = tipo;
this.n = n;
this.texto = texto;
this.ini = ini;
this.largo = largo;
}
sbShow() { return "dsp.Ev { " + "tipo: " + sb_show(this.tipo) + ", " + "n: " + sb_show(BigInt(this.n)) + ", " + "texto: " + sb_show(this.texto) + ", " + "ini: " + sb_show(BigInt(this.ini)) + ", " + "largo: " + sb_show(BigInt(this.largo)) + " }"; }
sbFields() { return [["tipo", this.tipo], ["n", this.n], ["texto", this.texto], ["ini", this.ini], ["largo", this.largo]]; }
sbCopy() { return new dsp__Ev(sb_cp(this.tipo), sb_cp(this.n), sb_cp(this.texto), sb_cp(this.ini), sb_cp(this.largo)); }
}
class dsp__Pulso {
constructor(t, ancho) {
this.t = t;
this.ancho = ancho;
}
sbShow() { return "dsp.Pulso { " + "t: " + sb_show(this.t) + ", " + "ancho: " + sb_show(this.ancho) + " }"; }
sbFields() { return [["t", this.t], ["ancho", this.ancho]]; }
sbCopy() { return new dsp__Pulso(sb_cp(this.t), sb_cp(this.ancho)); }
}
let math__PI = 0;
let math__TAU = 0;
let math__E = 0;
let dsp__SIN = 0;
let dsp__DOS_PI = 0;
let dsp__WP = 0;
let dsp__TOLP = 0;
let dsp__modos = [];
let dsp__orden = [];
let dsp__pixeles = [];
let dsp__eventos = [];
let dsp__fm_fs = 0;
let dsp__fm_fsd = 0;
let dsp__fm_D = 0;
let dsp__fm_L = 0;
let dsp__fm_cr = 0;
let dsp__fm_ci = 0;
let dsp__fm_pr = 0;
let dsp__fm_pi = 0;
let dsp__fm_b1r = [];
let dsp__fm_b1i = [];
let dsp__fm_b2r = [];
let dsp__fm_b2i = [];
let dsp__fm_k = 0;
let dsp__fm_s1r = 0;
let dsp__fm_s1i = 0;
let dsp__fm_s2r = 0;
let dsp__fm_s2i = 0;
let dsp__fm_zr0 = 0;
let dsp__fm_zi0 = 0;
let dsp__fm_ar = 0;
let dsp__fm_ai = 0;
let dsp__fm_ac = 0;
let dsp__fm_base = 0;
let dsp__fm_re = [];
let dsp__fm_im = [];
let dsp__fm_zr = [];
let dsp__fm_zi = [];
let dsp__fm_n = 0;
let dsp__RING = 0;
let dsp__dec_estado = "";
let dsp__dec_forzado = 0;
let dsp__dec_modo = 0;
let dsp__dec_scanT = 0;
let dsp__dec_esperado = 0;
let dsp__dec_fila = 0;
let dsp__dec_fallos = 0;
let dsp__dec_tol = 0;
let dsp__dec_r36y = [];
let dsp__dec_r36cr = [];
let dsp__dec_pulsos = [];
let dsp__dec_rIni = 0;
let dsp__dec_rFin = 0;
let dsp__dec_pulsoT = 0;
let dsp__dec_ultDiag = 0;
let dsp__dec_ultTexto = "";
let dsp__dec_ultAviso = 0;
let dsp__st_level = 0;
let dsp__st_f = 0;
let dsp__st_diag = "";
let dsp__enc_out = [];
let dsp__enc_fs = 0;
let dsp__enc_t = 0;
let dsp__enc_ph = 0;
let app__salida = [];
let app__banda = 0;
let app__prueba_sig = [];
let app__prueba_i = 0;
let app__probando = false;
let app__emite_sig = [];
let app__emite_i = 0;
let app__emitiendo = false;
let app__fs_actual = 0;
function dsp__ceros(n) {
let v = [];
for (let i = 0, sb_e1 = n; i < sb_e1; i++) {
v.push(0.0);
}
return v;
}
function dsp__modo_rgb(nombre, vis, T, scott) {
let sync = 0.004862;
let pre = 0.000572;
if (scott) {
sync = 0.009;
pre = 0.0015;
}
const sep = pre;
const g = (sync + pre);
const b = ((g + T) + sep);
const r = ((b + T) + sep);
let o0 = r;
let o1 = g;
let o2 = b;
let linea = (((sync + pre) + (3.0 * T)) + (3.0 * sep));
let first = 0.0;
if (scott) {
o0 = (sync + pre);
o1 = (0.0 - ((2.0 * T) + sep));
o2 = (0.0 - T);
linea = (((sync + pre) + (3.0 * T)) + (2.0 * sep));
first = ((2.0 * T) + (2.0 * sep));
}
dsp__modos.push(new dsp__Modo(nombre, vis, 320, 256, 0, sync, T, linea, 1, o0, o1, o2, 0.0, first, (__g_2(o0, __g_1(o1, o2)) + T), __g_5(0.0, __g_4(o0, __g_3(o1, o2))), pre, sep, scott));
}
function dsp__modo_pd(nombre, vis, w, h, T) {
const sync = 0.02;
const pre = 0.00208;
const o = (sync + pre);
dsp__modos.push(new dsp__Modo(nombre, vis, w, h, 1, sync, T, ((sync + pre) + (4.0 * T)), 2, o, (o + T), (o + (2.0 * T)), (o + (3.0 * T)), 0.0, (o + (4.0 * T)), 0.0, pre, 0.0, false));
}
function dsp__init_modos() {
if ((sb_len53(dsp__modos) > 0)) {
return;
}
dsp__modo_rgb("Martin M1", 44, 0.146432, false);
dsp__modo_rgb("Martin M2", 40, 0.073216, false);
dsp__modo_rgb("Scottie S1", 60, 0.13824, true);
dsp__modo_rgb("Scottie S2", 56, 0.088064, true);
dsp__modo_rgb("Scottie DX", 76, 0.3456, true);
dsp__modos.push(new dsp__Modo("Robot 36", 8, 320, 240, 2, 0.009, 0.088, 0.15, 1, 0.012, 0.0, 0.0, 0.0, 0.0, 0.15, 0.0, 0.003, 0.0, false));
dsp__modo_pd("PD 50", 93, 320, 256, 0.09152);
dsp__modo_pd("PD 90", 99, 320, 256, 0.17024);
dsp__modo_pd("PD 120", 95, 640, 496, 0.1216);
dsp__modo_pd("PD 160", 98, 512, 400, 0.195584);
dsp__modo_pd("PD 180", 96, 640, 496, 0.18304);
dsp__modo_pd("PD 240", 97, 640, 496, 0.24448);
dsp__modo_pd("PD 290", 94, 800, 616, 0.2288);
for (let i = 0, sb_e2 = sb_len53(dsp__modos); i < sb_e2; i++) {
dsp__orden.push(i);
let j = i;
while (((j > 0) && (sb_at53(dsp__modos, sb_at53(dsp__orden, (j - 1 <= 9007199254740991 && j - 1 >= -9007199254740991 || sb_ovf(), j - 1))).linea > (i >= 0 && i < dsp__modos.length || sb_oob(dsp__modos, i), dsp__modos[i]).linea))) {
sb_put53(dsp__orden, j, sb_at53(dsp__orden, (j - 1 <= 9007199254740991 && j - 1 >= -9007199254740991 || sb_ovf(), j - 1)));
{
const sb_t = j - 1;
if (sb_t > 9007199254740991 || sb_t < -9007199254740991) throw sb_ov2000077;
j = sb_t;
}
}
if (!(j >= 0 && j < dsp__orden.length)) sb_oob(dsp__orden, j);
dsp__orden[j] = i;
}
}
function dsp__modo_por_vis(v) {
const sb_a3 = 0, sb_e3 = sb_len53(dsp__modos);
if ((sb_a3 >= sb_e3 || sb_a3 >= 0 && sb_e3 <= dsp__modos.length)) {
for (let i = sb_a3; i < sb_e3; i++) {
if ((dsp__modos[i].vis === v)) {
return i;
}
}
} else {
for (let i = sb_a3; i < sb_e3; i++) {
if (((i >= 0 && i < dsp__modos.length || sb_oob(dsp__modos, i), dsp__modos[i]).vis === v)) {
return i;
}
}
}
return (0 - 1);
}
function dsp__sin_evs() {
let v = [];
return v;
}
function dsp__sin_pulsos() {
let v = [];
return v;
}
function dsp__sin_floats() {
let v = [];
return v;
}
function dsp__sin_ints() {
let v = [];
return v;
}
function dsp__evento(tipo, n, texto) {
dsp__eventos.push(new dsp__Ev(tipo, n, texto, 0, 0));
}
function dsp__anota(texto) {
dsp__evento("log", 0, texto);
}
function dsp__limpia_eventos() {
dsp__eventos = dsp__sin_evs();
dsp__pixeles = dsp__sin_ints();
}
function dsp__fm_init(fs) {
dsp__fm_fs = fs;
dsp__fm_D = __g_6(1, sb_int53(nat_math_round(sb_n((fs / 24000.0)))));
dsp__fm_fsd = (fs / dsp__fm_D);
dsp__fm_L = __g_7(3, sb_int53(nat_math_round(sb_n((fs / 3200.0)))));
const w0 = ((dsp__DOS_PI * 1900.0) / fs);
dsp__fm_cr = nat_math_cos(sb_n(w0));
dsp__fm_ci = (0.0 - nat_math_sin(sb_n(w0)));
dsp__fm_pr = 1.0;
dsp__fm_pi = 0.0;
dsp__fm_b1r = dsp__ceros(dsp__fm_L);
dsp__fm_b1i = dsp__ceros(dsp__fm_L);
dsp__fm_b2r = dsp__ceros(dsp__fm_L);
dsp__fm_b2i = dsp__ceros(dsp__fm_L);
dsp__fm_k = 0;
dsp__fm_s1r = 0.0;
dsp__fm_s1i = 0.0;
dsp__fm_s2r = 0.0;
dsp__fm_s2i = 0.0;
dsp__fm_zr0 = 0.0;
dsp__fm_zi0 = 0.0;
dsp__fm_ar = 0.0;
dsp__fm_ai = 0.0;
dsp__fm_ac = 0;
dsp__fm_base = 0;
dsp__fm_n = 0;
if ((sb_len53(dsp__fm_re) === 0)) {
for (let i = 0, sb_e4 = dsp__RING; i < sb_e4; i++) {
dsp__fm_re.push(0.0);
dsp__fm_im.push(0.0);
dsp__fm_zr.push(0.0);
dsp__fm_zi.push(0.0);
}
}
}
function dsp__fm_push_k(x, desde, hasta) {
let l_cr = dsp__fm_cr;
let l_ci = dsp__fm_ci;
let l_pr = dsp__fm_pr;
let l_pi = dsp__fm_pi;
let l_k = dsp__fm_k;
let l_s1r = dsp__fm_s1r;
let l_s1i = dsp__fm_s1i;
let l_s2r = dsp__fm_s2r;
let l_s2i = dsp__fm_s2i;
let l_ar = dsp__fm_ar;
let l_ai = dsp__fm_ai;
let l_zr0 = dsp__fm_zr0;
let l_zi0 = dsp__fm_zi0;
let l_ac = dsp__fm_ac;
let l_L = dsp__fm_L;
let l_D = dsp__fm_D;
let w = sb_irem(dsp__fm_n, dsp__RING);
const sb_a5 = desde, sb_e5 = hasta;
if (l_k >= 0 && l_k < l_L && l_ac >= 0 && l_ac < l_D && w >= 0 && w < dsp__RING && (sb_a5 >= sb_e5 || sb_a5 >= 0 && sb_e5 <= x.length) && l_L <= dsp__fm_b1r.length && l_L <= dsp__fm_b1i.length && l_L <= dsp__fm_b2r.length && l_L <= dsp__fm_b2i.length && dsp__RING <= dsp__fm_re.length && dsp__RING <= dsp__fm_im.length && dsp__RING <= dsp__fm_zr.length && dsp__RING <= dsp__fm_zi.length) {
for (let i = sb_a5; i < sb_e5; i++) {
const v = x[i];
const mr = (v * l_pr);
const mi = (v * l_pi);
const nr = ((l_pr * l_cr) - (l_pi * l_ci));
l_pi = ((l_pr * l_ci) + (l_pi * l_cr));
l_pr = nr;
const k = l_k;
l_s1r = (l_s1r + (mr - dsp__fm_b1r[k]));
dsp__fm_b1r[k] = mr;
l_s1i = (l_s1i + (mi - dsp__fm_b1i[k]));
dsp__fm_b1i[k] = mi;
l_s2r = (l_s2r + (l_s1r - dsp__fm_b2r[k]));
dsp__fm_b2r[k] = l_s1r;
l_s2i = (l_s2i + (l_s1i - dsp__fm_b2i[k]));
dsp__fm_b2i[k] = l_s1i;
l_k = (l_k + 1);
if ((l_k === l_L)) {
l_k = 0;
}
l_ar = (l_ar + ((l_s2r * l_zr0) + (l_s2i * l_zi0)));
l_ai = (l_ai + ((l_s2i * l_zr0) - (l_s2r * l_zi0)));
l_zr0 = l_s2r;
l_zi0 = l_s2i;
l_ac = (l_ac + 1);
if ((l_ac === l_D)) {
dsp__fm_re[w] = l_ar;
dsp__fm_im[w] = l_ai;
dsp__fm_zr[w] = l_s2r;
dsp__fm_zi[w] = l_s2i;
w = (w + 1);
if ((w === dsp__RING)) {
w = 0;
}
{
const sb_t = dsp__fm_n + 1;
if (sb_t > 9007199254740991 || sb_t < -9007199254740991) throw sb_ov2000193;
dsp__fm_n = sb_t;
}
l_ar = 0.0;
l_ai = 0.0;
l_ac = 0;
}
}
} else {
for (let i = sb_a5; i < sb_e5; i++) {
const v = (i >= 0 && i < x.length || sb_oob(x, i), x[i]);
const mr = (v * l_pr);
const mi = (v * l_pi);
const nr = ((l_pr * l_cr) - (l_pi * l_ci));
l_pi = ((l_pr * l_ci) + (l_pi * l_cr));
l_pr = nr;
const k = l_k;
l_s1r = (l_s1r + (mr - (k >= 0 && k < dsp__fm_b1r.length || sb_oob(dsp__fm_b1r, k), dsp__fm_b1r[k])));
if (!(k >= 0 && k < dsp__fm_b1r.length)) sb_oob(dsp__fm_b1r, k);
dsp__fm_b1r[k] = mr;
l_s1i = (l_s1i + (mi - (k >= 0 && k < dsp__fm_b1i.length || sb_oob(dsp__fm_b1i, k), dsp__fm_b1i[k])));
if (!(k >= 0 && k < dsp__fm_b1i.length)) sb_oob(dsp__fm_b1i, k);
dsp__fm_b1i[k] = mi;
l_s2r = (l_s2r + (l_s1r - (k >= 0 && k < dsp__fm_b2r.length || sb_oob(dsp__fm_b2r, k), dsp__fm_b2r[k])));
if (!(k >= 0 && k < dsp__fm_b2r.length)) sb_oob(dsp__fm_b2r, k);
dsp__fm_b2r[k] = l_s1r;
l_s2i = (l_s2i + (l_s1i - (k >= 0 && k < dsp__fm_b2i.length || sb_oob(dsp__fm_b2i, k), dsp__fm_b2i[k])));
if (!(k >= 0 && k < dsp__fm_b2i.length)) sb_oob(dsp__fm_b2i, k);
dsp__fm_b2i[k] = l_s1i;
{
const sb_t = l_k + 1;
if (sb_t > 9007199254740991 || sb_t < -9007199254740991) throw sb_ov2000182;
l_k = sb_t;
}
if ((l_k === l_L)) {
l_k = 0;
}
l_ar = (l_ar + ((l_s2r * l_zr0) + (l_s2i * l_zi0)));
l_ai = (l_ai + ((l_s2i * l_zr0) - (l_s2r * l_zi0)));
l_zr0 = l_s2r;
l_zi0 = l_s2i;
{
const sb_t = l_ac + 1;
if (sb_t > 9007199254740991 || sb_t < -9007199254740991) throw sb_ov2000188;
l_ac = sb_t;
}
if ((l_ac === l_D)) {
if (!(w >= 0 && w < dsp__fm_re.length)) sb_oob(dsp__fm_re, w);
dsp__fm_re[w] = l_ar;
if (!(w >= 0 && w < dsp__fm_im.length)) sb_oob(dsp__fm_im, w);
dsp__fm_im[w] = l_ai;
if (!(w >= 0 && w < dsp__fm_zr.length)) sb_oob(dsp__fm_zr, w);
dsp__fm_zr[w] = l_s2r;
if (!(w >= 0 && w < dsp__fm_zi.length)) sb_oob(dsp__fm_zi, w);
dsp__fm_zi[w] = l_s2i;
{
const sb_t = w + 1;
if (sb_t > 9007199254740991 || sb_t < -9007199254740991) throw sb_ov2000191;
w = sb_t;
}
if ((w === dsp__RING)) {
w = 0;
}
{
const sb_t = dsp__fm_n + 1;
if (sb_t > 9007199254740991 || sb_t < -9007199254740991) throw sb_ov2000193;
dsp__fm_n = sb_t;
}
l_ar = 0.0;
l_ai = 0.0;
l_ac = 0;
}
}
}
const m = sb_sqrt(((l_pr * l_pr) + (l_pi * l_pi)));
l_pr = (l_pr / m);
l_pi = (l_pi / m);
dsp__fm_pr = l_pr;
dsp__fm_pi = l_pi;
dsp__fm_k = l_k;
dsp__fm_s1r = l_s1r;
dsp__fm_s1i = l_s1i;
dsp__fm_s2r = l_s2r;
dsp__fm_s2i = l_s2i;
dsp__fm_ar = l_ar;
dsp__fm_ai = l_ai;
dsp__fm_zr0 = l_zr0;
dsp__fm_zi0 = l_zi0;
dsp__fm_ac = l_ac;
}
function dsp__fm_push(x, desde, hasta) {
if (((desde < 0) || (hasta > sb_len53(x)))) {
return;
}
dsp__fm_push_k(x, desde, hasta);
}
function dsp__fm_drop_before(idx) {
let d = sb_int53(nat_math_floor(sb_n(idx))) - dsp__fm_base;
if (d > 9007199254740991 || d < -9007199254740991) throw sb_ov2000220;
if ((d < 60000)) {
return;
}
dsp__fm_base = __g_8(dsp__fm_n, (dsp__fm_base + d <= 9007199254740991 && dsp__fm_base + d >= -9007199254740991 || sb_ovf(), dsp__fm_base + d));
}
function dsp__fm_now() {
return (dsp__fm_n / dsp__fm_fsd);
}
function dsp__fm_freq(i0, i1) {
const a = sb_int53(nat_math_round(sb_n(i0))) - dsp__fm_base;
if (a > 9007199254740991 || a < -9007199254740991) throw sb_ov2000229;
let b = sb_int53(nat_math_round(sb_n(i1))) - dsp__fm_base;
if (b > 9007199254740991 || b < -9007199254740991) throw sb_ov2000230;
if ((b <= a)) {
{
const sb_t = a + 1;
if (sb_t > 9007199254740991 || sb_t < -9007199254740991) throw sb_ov2000231;
b = sb_t;
}
}
if (((a < 0) || (b > (dsp__fm_n - dsp__fm_base <= 9007199254740991 && dsp__fm_n - dsp__fm_base >= -9007199254740991 || sb_ovf(), dsp__fm_n - dsp__fm_base)))) {
return dsp__SIN;
}
let sr = 0.0;
let si = 0.0;
let k = sb_irem((dsp__fm_base + a <= 9007199254740991 && dsp__fm_base + a >= -9007199254740991 || sb_ovf(), dsp__fm_base + a), dsp__RING);
const sb_a6 = a, sb_e6 = b;
if (k >= 0 && k < dsp__RING && dsp__RING <= dsp__fm_re.length && dsp__RING <= dsp__fm_im.length) {
for (let i = sb_a6; i < sb_e6; i++) {
sr = (sr + dsp__fm_re[k]);
si = (si + dsp__fm_im[k]);
k = (k + 1);
if ((k === dsp__RING)) {
k = 0;
}
}
} else {
for (let i = sb_a6; i < sb_e6; i++) {
sr = (sr + (k >= 0 && k < dsp__fm_re.length || sb_oob(dsp__fm_re, k), dsp__fm_re[k]));
si = (si + (k >= 0 && k < dsp__fm_im.length || sb_oob(dsp__fm_im, k), dsp__fm_im[k]));
{
const sb_t = k + 1;
if (sb_t > 9007199254740991 || sb_t < -9007199254740991) throw sb_ov2000238;
k = sb_t;
}
if ((k === dsp__RING)) {
k = 0;
}
}
}
if (((sr === 0.0) && (si === 0.0))) {
return dsp__SIN;
}
return (1900.0 + ((nat_math_atan2(sb_n(si), sb_n(sr)) * dsp__fm_fs) / dsp__DOS_PI));
}
function dsp__fm_rho(i0, i1) {
const a = sb_int53(nat_math_round(sb_n(i0))) - dsp__fm_base;
if (a > 9007199254740991 || a < -9007199254740991) throw sb_ov2000247;
let b = sb_int53(nat_math_round(sb_n(i1))) - dsp__fm_base;
if (b > 9007199254740991 || b < -9007199254740991) throw sb_ov2000248;
if ((b <= a)) {
{
const sb_t = a + 1;
if (sb_t > 9007199254740991 || sb_t < -9007199254740991) throw sb_ov2000249;
b = sb_t;
}
}
if (((a < 0) || (b > (dsp__fm_n - dsp__fm_base <= 9007199254740991 && dsp__fm_n - dsp__fm_base >= -9007199254740991 || sb_ovf(), dsp__fm_n - dsp__fm_base)))) {
return dsp__SIN;
}
const kk = ((dsp__DOS_PI * 700.0) / dsp__fm_fsd);
let sr = 0.0;
let si = 0.0;
let pw = 0.0;
let c = nat_math_cos(sb_n((kk * (dsp__fm_base + a <= 9007199254740991 && dsp__fm_base + a >= -9007199254740991 || sb_ovf(), dsp__fm_base + a))));
let sn = nat_math_sin(sb_n((kk * (dsp__fm_base + a <= 9007199254740991 && dsp__fm_base + a >= -9007199254740991 || sb_ovf(), dsp__fm_base + a))));
let k = sb_irem((dsp__fm_base + a <= 9007199254740991 && dsp__fm_base + a >= -9007199254740991 || sb_ovf(), dsp__fm_base + a), dsp__RING);
const dc = nat_math_cos(sb_n(kk));
const ds = nat_math_sin(sb_n(kk));
const sb_a7 = a, sb_e7 = b;
if (k >= 0 && k < dsp__RING && dsp__RING <= dsp__fm_zr.length && dsp__RING <= dsp__fm_zi.length) {
for (let i = sb_a7; i < sb_e7; i++) {
const xr = dsp__fm_zr[k];
const xi = dsp__fm_zi[k];
k = (k + 1);
if ((k === dsp__RING)) {
k = 0;
}
sr = (sr + ((xr * c) - (xi * sn)));
si = (si + ((xr * sn) + (xi * c)));
pw = (pw + ((xr * xr) + (xi * xi)));
const nc = ((c * dc) - (sn * ds));
sn = ((c * ds) + (sn * dc));
c = nc;
}
} else {
for (let i = sb_a7; i < sb_e7; i++) {
const xr = (k >= 0 && k < dsp__fm_zr.length || sb_oob(dsp__fm_zr, k), dsp__fm_zr[k]);
const xi = (k >= 0 && k < dsp__fm_zi.length || sb_oob(dsp__fm_zi, k), dsp__fm_zi[k]);
{
const sb_t = k + 1;
if (sb_t > 9007199254740991 || sb_t < -9007199254740991) throw sb_ov2000263;
k = sb_t;
}
if ((k === dsp__RING)) {
k = 0;
}
sr = (sr + ((xr * c) - (xi * sn)));
si = (si + ((xr * sn) + (xi * c)));
pw = (pw + ((xr * xr) + (xi * xi)));
const nc = ((c * dc) - (sn * ds));
sn = ((c * ds) + (sn * dc));
c = nc;
}
}
if ((pw === 0.0)) {
return dsp__SIN;
}
return (((sr * sr) + (si * si)) / ((b - a <= 9007199254740991 && b - a >= -9007199254740991 || sb_ovf(), b - a) * pw));
}
function dsp__frec(t0, t1) {
return dsp__fm_freq((t0 * dsp__fm_fsd), (t1 * dsp__fm_fsd));
}
function dsp__rho(t0, t1) {
return dsp__fm_rho((t0 * dsp__fm_fsd), (t1 * dsp__fm_fsd));
}
function dsp__dec_init(fs) {
dsp__init_modos();
dsp__fm_init(fs);
dsp__dec_estado = "buscar";
dsp__dec_forzado = (0 - 1);
dsp__dec_scanT = 0.0;
dsp__dec_modo = 0;
dsp__dec_esperado = 0.0;
dsp__dec_fila = 0;
dsp__dec_fallos = 0;
dsp__dec_tol = 0.02;
dsp__dec_r36y = dsp__sin_floats();
dsp__dec_r36cr = dsp__sin_floats();
dsp__dec_pulsos = dsp__sin_pulsos();
dsp__dec_rIni = (-1.0);
dsp__dec_rFin = (-1.0);
dsp__dec_pulsoT = 0.0;
dsp__dec_ultDiag = 0.0;
dsp__dec_ultTexto = "";
dsp__dec_ultAviso = (-10.0);
dsp__st_level = 0.0;
dsp__st_f = dsp__SIN;
dsp__st_diag = "";
}
function dsp__val(f) {
return __g_10(0.0, __g_9(255.0, (((f - 1500.0) / 800.0) * 255.0)));
}
function dsp__ventana_sync(syncT) {
return __g_12(0.0024, __g_11(0.008, (0.5 * syncT)));
}
function dsp__canal(t0, T, w) {
let out = [];
const paso = (T / w);
for (let j = 0, sb_e8 = w; j < sb_e8; j++) {
out.push(dsp__val(dsp__frec((t0 + (j * paso)), (t0 + ((j + 1 <= 9007199254740991 && j + 1 >= -9007199254740991 || sb_ovf(), j + 1) * paso)))));
}
return out;
}
function dsp__byte(v) {
return sb_int53(nat_math_round(sb_n(__g_14(0.0, __g_13(255.0, v)))));
}
function dsp__ycc(y, cr, cb, w) {
let px = [];
for (let x = 0, sb_e9 = w; x < sb_e9; x++) {
let c1 = 0.0;
let c2 = 0.0;
if ((sb_len53(cr) > 0)) {
c1 = (sb_at53(cr, __g_15(sb_ck53(sb_len53(cr) - 1), sb_idiv(sb_ck53(x * sb_len53(cr)), w))) - 128.0);
}
if ((sb_len53(cb) > 0)) {
c2 = (sb_at53(cb, __g_16(sb_ck53(sb_len53(cb) - 1), sb_idiv(sb_ck53(x * sb_len53(cb)), w))) - 128.0);
}
px.push(dsp__byte(((x >= 0 && x < y.length || sb_oob(y, x), y[x]) + (1.402 * c1))));
px.push(dsp__byte((((x >= 0 && x < y.length || sb_oob(y, x), y[x]) - (0.344136 * c2)) - (0.714136 * c1))));
px.push(dsp__byte(((x >= 0 && x < y.length || sb_oob(y, x), y[x]) + (1.772 * c2))));
}
return px;
}
function dsp__emite(y, px) {
if (((y >= 0) && (y < (dsp__dec_modo >= 0 && dsp__dec_modo < dsp__modos.length || sb_oob(dsp__modos, dsp__dec_modo), dsp__modos[dsp__dec_modo]).h))) {
dsp__eventos.push(new dsp__Ev("fila", y, "", sb_len53(dsp__pixeles), sb_len53(px)));
for (let v of sb_iter(px)) {
dsp__pixeles.push(v);
}
}
}
function dsp__busca_sync(esp, tol, syncT, estricto) {
const ws = dsp__ventana_sync(syncT);
let ini = dsp__SIN;
let fin = dsp__SIN;
let mIni = dsp__SIN;
let mFin = dsp__SIN;
let mLen = (-1.0);
let a = ((esp - tol) - (0.3 * ws));
const a1 = (((esp + tol) + syncT) - (0.7 * ws));
while ((a <= a1)) {
if ((dsp__rho(a, (a + ws)) > 0.25)) {
if ((ini === dsp__SIN)) {
ini = a;
}
fin = a;
} else {
if (((ini !== dsp__SIN) && ((fin - ini) > mLen))) {
mLen = (fin - ini);
mIni = ini;
mFin = fin;
}
ini = dsp__SIN;
}
a = (a + 0.0002);
}
if (((ini !== dsp__SIN) && ((fin - ini) > mLen))) {
mLen = (fin - ini);
mIni = ini;
mFin = fin;
}
if (((mIni === dsp__SIN) || (mLen < (0.55 * syncT)))) {
return dsp__SIN;
}
if ((estricto && (Math.abs((mLen - syncT)) > (0.3 * syncT)))) {
return dsp__SIN;
}
return ((mFin + (0.5 * ws)) - syncT);
}
function dsp__dec_empieza(m, t0, tol) {
dsp__dec_modo = m;
dsp__dec_esperado = t0;
dsp__dec_fila = 0;
dsp__dec_fallos = 0;
dsp__dec_tol = tol;
dsp__dec_r36y = dsp__sin_floats();
dsp__dec_r36cr = dsp__sin_floats();
dsp__dec_pulsos = dsp__sin_pulsos();
dsp__dec_rIni = (-1.0);
dsp__dec_estado = "imagen";
dsp__evento("modo", m, (m >= 0 && m < dsp__modos.length || sb_oob(dsp__modos, m), dsp__modos[m]).nombre);
}
function dsp__rastrea_pulsos() {
const now = dsp__fm_now();
if ((dsp__dec_pulsoT < (now - 6.0))) {
dsp__dec_pulsoT = (now - 6.0);
}
let a = dsp__dec_pulsoT;
while (((a + dsp__WP) <= (now - 0.03))) {
if ((dsp__rho(a, (a + dsp__WP)) > 0.25)) {
if ((dsp__dec_rIni < 0.0)) {
dsp__dec_rIni = a;
}
dsp__dec_rFin = a;
} else {
if ((dsp__dec_rIni >= 0.0)) {
const ancho = (dsp__dec_rFin - dsp__dec_rIni);
if (((ancho >= 0.0035) && (ancho <= 0.03))) {
dsp__dec_pulsos.push(new dsp__Pulso((dsp__dec_rFin + (0.5 * dsp__WP)), ancho));
}
dsp__dec_rIni = (-1.0);
}
}
a = (a + 0.0005);
}
dsp__dec_pulsoT = a;
if ((sb_len53(dsp__dec_pulsos) > 80)) {
let r = [];
for (let i = sb_ck53(sb_len53(dsp__dec_pulsos) - 80), sb_e10 = sb_len53(dsp__dec_pulsos); i < sb_e10; i++) {
r.push(sb_cp((i >= 0 && i < dsp__dec_pulsos.length || sb_oob(dsp__dec_pulsos, i), dsp__dec_pulsos[i])));
}
dsp__dec_pulsos = sb_cp(r);
}
}
function dsp__busca_pulso(t, sT) {
let i = sb_len53(dsp__dec_pulsos) - 1;
if (i > 9007199254740991 || i < -9007199254740991) throw sb_ov2000408;
while ((i >= 0)) {
if (((i >= 0 && i < dsp__dec_pulsos.length || sb_oob(dsp__dec_pulsos, i), dsp__dec_pulsos[i]).t < (t - dsp__TOLP))) {
break;
}
if (((Math.abs(((i >= 0 && i < dsp__dec_pulsos.length || sb_oob(dsp__dec_pulsos, i), dsp__dec_pulsos[i]).t - t)) <= dsp__TOLP) && (Math.abs(((i >= 0 && i < dsp__dec_pulsos.length || sb_oob(dsp__dec_pulsos, i), dsp__dec_pulsos[i]).ancho - sT)) <= ((0.35 * sT) + 0.0006)))) {
return i;
}
{
const sb_t = i - 1;
if (sb_t > 9007199254740991 || sb_t < -9007199254740991) throw sb_ov2000412;
i = sb_t;
}
}
return (0 - 1);
}
function dsp__cadencia_pulsos() {
const n = sb_len53(dsp__dec_pulsos);
let i = n - 1;
if (i > 9007199254740991 || i < -9007199254740991) throw sb_ov2000419;
while (((i >= 3) && (i >= (n - 12 <= 9007199254740991 && n - 12 >= -9007199254740991 || sb_ovf(), n - 12)))) {
const t3 = (i >= 0 && i < dsp__dec_pulsos.length || sb_oob(dsp__dec_pulsos, i), dsp__dec_pulsos[i]).t;
const a3 = (i >= 0 && i < dsp__dec_pulsos.length || sb_oob(dsp__dec_pulsos, i), dsp__dec_pulsos[i]).ancho;
for (let k = 0, sb_e11 = sb_len53(dsp__orden); k < sb_e11; k++) {
const m = (k >= 0 && k < dsp__orden.length || sb_oob(dsp__orden, k), dsp__orden[k]);
const sync = (m >= 0 && m < dsp__modos.length || sb_oob(dsp__modos, m), dsp__modos[m]).sync;
const linea = (m >= 0 && m < dsp__modos.length || sb_oob(dsp__modos, m), dsp__modos[m]).linea;
if ((Math.abs((a3 - sync)) > ((0.35 * sync) + 0.0006))) {
continue;
}
const p2 = dsp__busca_pulso((t3 - linea), sync);
if ((p2 < 0)) {
continue;
}
const p1 = dsp__busca_pulso(((p2 >= 0 && p2 < dsp__dec_pulsos.length || sb_oob(dsp__dec_pulsos, p2), dsp__dec_pulsos[p2]).t - linea), sync);
if ((p1 < 0)) {
continue;
}
const p0 = dsp__busca_pulso(((p1 >= 0 && p1 < dsp__dec_pulsos.length || sb_oob(dsp__dec_pulsos, p1), dsp__dec_pulsos[p1]).t - linea), sync);
if ((p0 < 0)) {
continue;
}
const t0 = ((p0 >= 0 && p0 < dsp__dec_pulsos.length || sb_oob(dsp__dec_pulsos, p0), dsp__dec_pulsos[p0]).t - sync);
dsp__anota((("modo " + (m >= 0 && m < dsp__modos.length || sb_oob(dsp__modos, m), dsp__modos[m]).nombre) + " reconocido por la cadencia de sync (sin VIS)"));
dsp__dec_scanT = (t0 + 0.01);
dsp__dec_empieza(m, t0, 0.004);
return true;
}
{
const sb_t = i - 1;
if (sb_t > 9007199254740991 || sb_t < -9007199254740991) throw sb_ov2000440;
i = sb_t;
}
}
return false;
}
function dsp__mediana(v) {
let b = [];
for (let x of sb_iter(v)) {
b.push(x);
let j = sb_len53(b) - 1;
if (j > 9007199254740991 || j < -9007199254740991) throw sb_ov2000449;
while (((j > 0) && (sb_at53(b, (j - 1 <= 9007199254740991 && j - 1 >= -9007199254740991 || sb_ovf(), j - 1)) > x))) {
sb_put53(b, j, sb_at53(b, (j - 1 <= 9007199254740991 && j - 1 >= -9007199254740991 || sb_ovf(), j - 1)));
{
const sb_t = j - 1;
if (sb_t > 9007199254740991 || sb_t < -9007199254740991) throw sb_ov2000450;
j = sb_t;
}
}
if (!(j >= 0 && j < b.length)) sb_oob(b, j);
b[j] = x;
}
return sb_at53(b, sb_idiv(sb_len53(b), 2));
}
function dsp__diagnostico() {
const now = dsp__fm_now();
if (((now - dsp__dec_ultDiag) < 3.0)) {
return;
}
dsp__dec_ultDiag = now;
let tiempos = [];
let anchos = [];
for (let p of sb_iter(dsp__dec_pulsos)) {
if ((p.t > (now - 8.0))) {
tiempos.push(p.t);
anchos.push(p.ancho);
}
}
let txt = (sb_str(BigInt(sb_len53(tiempos))) + " pulsos de 1200 Hz en 8 s");
if ((sb_len53(tiempos) >= 2)) {
let iv = [];
for (let i = 1, sb_e12 = sb_len53(tiempos); i < sb_e12; i++) {
iv.push(((i >= 0 && i < tiempos.length || sb_oob(tiempos, i), tiempos[i]) - sb_at53(tiempos, (i - 1 <= 9007199254740991 && i - 1 >= -9007199254740991 || sb_ovf(), i - 1))));
}
const mi = dsp__mediana(iv);
let cerca = "";
const sb_a13 = 0, sb_e13 = sb_len53(dsp__orden);
if ((sb_a13 >= sb_e13 || sb_a13 >= 0 && sb_e13 <= dsp__orden.length)) {
for (let k = sb_a13; k < sb_e13; k++) {
if (((Math.abs((sb_at53(dsp__modos, dsp__orden[k]).linea - mi)) / sb_at53(dsp__modos, dsp__orden[k]).linea) < 0.05)) {
cerca = sb_at53(dsp__modos, dsp__orden[k]).nombre;
}
}
} else {
for (let k = sb_a13; k < sb_e13; k++) {
if (((Math.abs((sb_at53(dsp__modos, (k >= 0 && k < dsp__orden.length || sb_oob(dsp__orden, k), dsp__orden[k])).linea - mi)) / sb_at53(dsp__modos, (k >= 0 && k < dsp__orden.length || sb_oob(dsp__orden, k), dsp__orden[k])).linea) < 0.05)) {
cerca = sb_at53(dsp__modos, (k >= 0 && k < dsp__orden.length || sb_oob(dsp__orden, k), dsp__orden[k])).nombre;
}
}
}
txt = (((((sb_str(BigInt(sb_len53(tiempos))) + " pulsos de sync · cada ") + sb_str(BigInt(sb_int53(nat_math_round(sb_n((mi * 1000.0))))))) + " ms · ancho ") + sb_str((nat_math_round(sb_n((dsp__mediana(anchos) * 10000.0))) / 10.0))) + " ms");
if ((cerca !== "")) {
txt = (txt + (" → parece " + cerca));
}
}
dsp__st_diag = txt;
if ((txt !== dsp__dec_ultTexto)) {
dsp__dec_ultTexto = txt;
dsp__anota(("sync: " + txt));
}
}
function dsp__paso_buscar() {
dsp__rastrea_pulsos();
while (((dsp__dec_scanT + 0.32) <= dsp__fm_now())) {
const p = dsp__dec_scanT;
dsp__dec_scanT = (dsp__dec_scanT + 0.004);
if ((!(dsp__rho((p + 0.01), (p + 0.02)) > 0.35))) {
continue;
}
const fl = dsp__frec((p - 0.15), (p - 0.012));
if ((!((fl > 1830.0) && (fl < 1970.0)))) {
continue;
}
let s = p;
let a = (p - 0.02);
while ((a <= (p + 0.03))) {
if ((dsp__rho(a, (a + 0.004)) > 0.25)) {
s = (a + 0.002);
break;
}
a = (a + 0.0005);
}
let bits = 0;
let peso = 1;
let unos = 0;
let ok = true;
for (let k = 0, sb_e14 = 8; k < sb_e14; k++) {
const fb = dsp__frec(((s + (0.03 * (k + 1 <= 9007199254740991 && k + 1 >= -9007199254740991 || sb_ovf(), k + 1))) + 0.006), ((s + (0.03 * (k + 2 <= 9007199254740991 && k + 2 >= -9007199254740991 || sb_ovf(), k + 2))) - 0.006));
if (((fb < 1020.0) || (fb > 1380.0))) {
ok = false;
break;
}
let bit = 0;
if ((fb < 1200.0)) {
bit = 1;
}
if ((k < 7)) {
{
const sb_t = bits + (bit * peso + 0 <= 9007199254740991 && bit * peso + 0 >= -9007199254740991 || sb_ovf(), bit * peso + 0);
if (sb_t > 9007199254740991 || sb_t < -9007199254740991) throw sb_ov2000500;
bits = sb_t;
}
{
const sb_t = peso * 2 + 0;
if (sb_t > 9007199254740991 || sb_t < -9007199254740991) throw sb_ov2000500;
peso = sb_t;
}
}
{
const sb_t = unos + bit;
if (sb_t > 9007199254740991 || sb_t < -9007199254740991) throw sb_ov2000501;
unos = sb_t;
}
}
if (((!ok) || (sb_irem(unos, 2) !== 0))) {
if (((s - dsp__dec_ultAviso) > 1.0)) {
dsp__dec_ultAviso = s;
dsp__anota("posible VIS descartado (bits o paridad no válidos): señal con ruido o distorsionada");
}
continue;
}
if ((!(dsp__rho((s + 0.276), (s + 0.294)) > 0.35))) {
continue;
}
const m = dsp__modo_por_vis(bits);
if ((m < 0)) {
dsp__anota((("VIS " + sb_str(BigInt(bits))) + ": modo no soportado"));
dsp__dec_scanT = (s + 0.3);
continue;
}
dsp__anota(((("VIS " + sb_str(BigInt(bits))) + " → ") + (m >= 0 && m < dsp__modos.length || sb_oob(dsp__modos, m), dsp__modos[m]).nombre));
dsp__dec_scanT = (s + 0.3);
dsp__dec_empieza(m, ((s + 0.3) + (m >= 0 && m < dsp__modos.length || sb_oob(dsp__modos, m), dsp__modos[m]).first), 0.03);
return true;
}
if (dsp__cadencia_pulsos()) {
return true;
}
dsp__diagnostico();
dsp__fm_drop_before(((__g_17(dsp__dec_scanT, dsp__fm_now()) - 4.0) * dsp__fm_fsd));
return false;
}
function dsp__paso_bloqueo() {
const m = dsp__dec_forzado;
const sync = (m >= 0 && m < dsp__modos.length || sb_oob(dsp__modos, m), dsp__modos[m]).sync;
const linea = (m >= 0 && m < dsp__modos.length || sb_oob(dsp__modos, m), dsp__modos[m]).linea;
while ((((dsp__dec_scanT + (2.0 * linea)) + 0.03) <= dsp__fm_now())) {
const p = dsp__dec_scanT;
dsp__dec_scanT = (dsp__dec_scanT + 0.003);
const t0 = dsp__busca_sync(p, 0.0015, sync, true);
if ((t0 === dsp__SIN)) {
continue;
}
const t1 = dsp__busca_sync((t0 + linea), 0.004, sync, true);
if ((t1 === dsp__SIN)) {
continue;
}
const t2 = dsp__busca_sync((t1 + linea), 0.004, sync, true);
if ((t2 === dsp__SIN)) {
continue;
}
dsp__dec_scanT = (t0 + 0.01);
dsp__anota("sync encontrado sin VIS");
dsp__dec_empieza(m, t0, 0.004);
return true;
}
dsp__fm_drop_before(((dsp__dec_scanT - 1.0) * dsp__fm_fsd));
return false;
}
function dsp__termina_imagen(completa) {
dsp__dec_estado = "buscar";
if ((dsp__dec_forzado >= 0)) {
dsp__dec_estado = "bloqueo";
}
dsp__dec_scanT = __g_18(dsp__dec_scanT, dsp__dec_esperado);
dsp__dec_pulsoT = __g_19(dsp__dec_pulsoT, dsp__dec_esperado);
dsp__dec_rIni = (-1.0);
if (completa) {
dsp__evento("fin", dsp__dec_fila, "");
} else {
dsp__evento("aborta", dsp__dec_fila, "");
}
}
function dsp__decodifica(ts) {
const m = dsp__dec_modo;
const w = (m >= 0 && m < dsp__modos.length || sb_oob(dsp__modos, m), dsp__modos[m]).w;
const scan = (m >= 0 && m < dsp__modos.length || sb_oob(dsp__modos, m), dsp__modos[m]).scan;
const tipo = (m >= 0 && m < dsp__modos.length || sb_oob(dsp__modos, m), dsp__modos[m]).tipo;
if ((tipo === 0)) {
const r = dsp__canal((ts + (m >= 0 && m < dsp__modos.length || sb_oob(dsp__modos, m), dsp__modos[m]).off0), scan, w);
const g = dsp__canal((ts + (m >= 0 && m < dsp__modos.length || sb_oob(dsp__modos, m), dsp__modos[m]).off1), scan, w);
const b = dsp__canal((ts + (m >= 0 && m < dsp__modos.length || sb_oob(dsp__modos, m), dsp__modos[m]).off2), scan, w);
let px = [];
for (let x = 0, sb_e15 = w; x < sb_e15; x++) {
px.push(dsp__byte((x >= 0 && x < r.length || sb_oob(r, x), r[x])));
px.push(dsp__byte((x >= 0 && x < g.length || sb_oob(g, x), g[x])));
px.push(dsp__byte((x >= 0 && x < b.length || sb_oob(b, x), b[x])));
}
dsp__emite(dsp__dec_fila, px);
{
const sb_t = dsp__dec_fila + 1;
if (sb_t > 9007199254740991 || sb_t < -9007199254740991) throw sb_ov2000569;
dsp__dec_fila = sb_t;
}
} else {
if ((tipo === 1)) {
const ye = dsp__canal((ts + (m >= 0 && m < dsp__modos.length || sb_oob(dsp__modos, m), dsp__modos[m]).off0), scan, w);
const ry = dsp__canal((ts + (m >= 0 && m < dsp__modos.length || sb_oob(dsp__modos, m), dsp__modos[m]).off1), scan, w);
const by = dsp__canal((ts + (m >= 0 && m < dsp__modos.length || sb_oob(dsp__modos, m), dsp__modos[m]).off2), scan, w);
const yo = dsp__canal((ts + (m >= 0 && m < dsp__modos.length || sb_oob(dsp__modos, m), dsp__modos[m]).off3), scan, w);
dsp__emite(dsp__dec_fila, dsp__ycc(ye, ry, by, w));
dsp__emite((dsp__dec_fila + 1 <= 9007199254740991 && dsp__dec_fila + 1 >= -9007199254740991 || sb_ovf(), dsp__dec_fila + 1), dsp__ycc(yo, ry, by, w));
{
const sb_t = dsp__dec_fila + 2;
if (sb_t > 9007199254740991 || sb_t < -9007199254740991) throw sb_ov2000577;
dsp__dec_fila = sb_t;
}
} else {
const y = dsp__canal((ts + 0.012), 0.088, 320);
const fsep = dsp__frec((ts + 0.1007), (ts + 0.1038));
const c = dsp__canal((ts + 0.106), 0.044, 160);
let par = (sb_irem(dsp__dec_fila, 2) === 0);
if ((fsep !== dsp__SIN)) {
par = (fsep < 1900.0);
}
let nada = [];
if (par) {
dsp__dec_r36y = sb_cp(y);
dsp__dec_r36cr = sb_cp(c);
dsp__emite(dsp__dec_fila, dsp__ycc(y, c, nada, 320));
} else {
if ((sb_len53(dsp__dec_r36y) > 0)) {
dsp__emite((dsp__dec_fila - 1 <= 9007199254740991 && dsp__dec_fila - 1 >= -9007199254740991 || sb_ovf(), dsp__dec_fila - 1), dsp__ycc(dsp__dec_r36y, dsp__dec_r36cr, c, 320));
}
dsp__emite(dsp__dec_fila, dsp__ycc(y, dsp__dec_r36cr, c, 320));
}
{
const sb_t = dsp__dec_fila + 1;
if (sb_t > 9007199254740991 || sb_t < -9007199254740991) throw sb_ov2000593;
dsp__dec_fila = sb_t;
}
}
}
}
function dsp__paso_imagen() {
const m = dsp__dec_modo;
if ((dsp__fm_now() < (((dsp__dec_esperado + dsp__dec_tol) + (m >= 0 && m < dsp__modos.length || sb_oob(dsp__modos, m), dsp__modos[m]).fin) + 0.003))) {
return false;
}
let ts = dsp__busca_sync(dsp__dec_esperado, dsp__dec_tol, (m >= 0 && m < dsp__modos.length || sb_oob(dsp__modos, m), dsp__modos[m]).sync, false);
if ((ts === dsp__SIN)) {
{
const sb_t = dsp__dec_fallos + 1;
if (sb_t > 9007199254740991 || sb_t < -9007199254740991) throw sb_ov2000601;
dsp__dec_fallos = sb_t;
}
ts = dsp__dec_esperado;
} else {
dsp__dec_fallos = 0;
}
if ((dsp__dec_fallos > 10)) {
dsp__anota(("se perdió la señal en la línea " + sb_str(BigInt(dsp__dec_fila))));
dsp__termina_imagen(false);
return true;
}
dsp__decodifica(ts);
dsp__dec_esperado = (ts + (m >= 0 && m < dsp__modos.length || sb_oob(dsp__modos, m), dsp__modos[m]).linea);
dsp__dec_tol = 0.006;
if ((dsp__dec_fila >= (m >= 0 && m < dsp__modos.length || sb_oob(dsp__modos, m), dsp__modos[m]).h)) {
dsp__termina_imagen(true);
return true;
}
dsp__fm_drop_before((((dsp__dec_esperado + (m >= 0 && m < dsp__modos.length || sb_oob(dsp__modos, m), dsp__modos[m]).ini) - 0.03) * dsp__fm_fsd));
return true;
}
function dsp__dec_avanza() {
for (let guardia = 0, sb_e16 = 100000; guardia < sb_e16; guardia++) {
let seguir = false;
if ((dsp__dec_estado === "imagen")) {
seguir = dsp__paso_imagen();
} else {
if ((dsp__dec_estado === "bloqueo")) {
seguir = dsp__paso_bloqueo();
} else {
seguir = dsp__paso_buscar();
}
}
if ((!seguir)) {
break;
}
}
}
function dsp__dec_tramo(x, desde, hasta) {
let i = desde;
while (((hasta - i <= 9007199254740991 && hasta - i >= -9007199254740991 || sb_ovf(), hasta - i) > 65536)) {
dsp__dec_bloque(x, i, (i + 65536 <= 9007199254740991 && i + 65536 >= -9007199254740991 || sb_ovf(), i + 65536));
{
const sb_t = i + 65536;
if (sb_t > 9007199254740991 || sb_t < -9007199254740991) throw sb_ov2000629;
i = sb_t;
}
}
dsp__dec_bloque(x, i, hasta);
}
function dsp__dec_bloque(x, desde, hasta) {
let s2 = 0.0;
const sb_a17 = desde, sb_e17 = hasta;
if ((sb_a17 >= sb_e17 || sb_a17 >= 0 && sb_e17 <= x.length)) {
for (let i = sb_a17; i < sb_e17; i++) {
s2 = (s2 + (x[i] * x[i]));
}
} else {
for (let i = sb_a17; i < sb_e17; i++) {
s2 = (s2 + ((i >= 0 && i < x.length || sb_oob(x, i), x[i]) * (i >= 0 && i < x.length || sb_oob(x, i), x[i])));
}
}
dsp__st_level = sb_sqrt((s2 / __g_20(1, (hasta - desde <= 9007199254740991 && hasta - desde >= -9007199254740991 || sb_ovf(), hasta - desde))));
dsp__fm_push(x, desde, hasta);
dsp__dec_avanza();
dsp__st_f = dsp__SIN;
if ((dsp__st_level > 0.003)) {
const now = dsp__fm_now();
dsp__st_f = dsp__frec((now - 0.03), now);
}
}
function dsp__dec_process(x) {
dsp__dec_tramo(x, 0, sb_len53(x));
}
function dsp__dec_forzar(m) {
dsp__dec_forzado = m;
if ((dsp__dec_estado === "imagen")) {
return;
}
dsp__dec_estado = "buscar";
if ((m >= 0)) {
dsp__dec_estado = "bloqueo";
}
dsp__dec_scanT = __g_21(0.0, (dsp__fm_now() - 1.0));
}
function dsp__enc_tono(f, d) {
dsp__enc_t = (dsp__enc_t + d);
const fin = sb_int53(nat_math_round(sb_n((dsp__enc_t * dsp__enc_fs))));
const wd = ((dsp__DOS_PI * f) / dsp__enc_fs);
let n = sb_len53(dsp__enc_out);
while ((n < fin)) {
dsp__enc_ph = (dsp__enc_ph + wd);
if ((dsp__enc_ph > dsp__DOS_PI)) {
dsp__enc_ph = (dsp__enc_ph - dsp__DOS_PI);
}
dsp__enc_out.push((0.8 * nat_math_sin(sb_n(dsp__enc_ph))));
{
const sb_t = n + 1;
if (sb_t > 9007199254740991 || sb_t < -9007199254740991) throw sb_ov2000669;
n = sb_t;
}
}
}
function dsp__enc_barrido(vals, T) {
const d = (T / sb_len53(vals));
for (let i = 0, sb_e18 = sb_len53(vals); i < sb_e18; i++) {
dsp__enc_tono((1500.0 + ((800.0 * __g_23(0.0, __g_22(255.0, (i >= 0 && i < vals.length || sb_oob(vals, i), vals[i])))) / 255.0)), d);
}
}
function dsp__enc_plano(img, w, y, c) {
let a = [];
for (let x = 0, sb_e19 = w; x < sb_e19; x++) {
a.push(sb_at53(img, sb_ck53(sb_ck53(sb_ck53((y * w + 0 <= 9007199254740991 && y * w + 0 >= -9007199254740991 || sb_ovf(), y * w + 0) + x) * 3) + c)));
}
return a;
}
function dsp__enc_ycc(img, w, y, comp) {
let v = [];
for (let x = 0, sb_e20 = w; x < sb_e20; x++) {
const i = sb_ck53((y * w + 0 <= 9007199254740991 && y * w + 0 >= -9007199254740991 || sb_ovf(), y * w + 0) + x) * 3 + 0;
if (i > 9007199254740991 || i < -9007199254740991) throw sb_ov2000689;
const r = (i >= 0 && i < img.length || sb_oob(img, i), img[i]);
const g = sb_at53(img, (i + 1 <= 9007199254740991 && i + 1 >= -9007199254740991 || sb_ovf(), i + 1));
const b = sb_at53(img, (i + 2 <= 9007199254740991 && i + 2 >= -9007199254740991 || sb_ovf(), i + 2));
if ((comp === 0)) {
v.push((((0.299 * r) + (0.587 * g)) + (0.114 * b)));
} else {
if ((comp === 1)) {
v.push((((128.0 - (0.168736 * r)) - (0.331264 * g)) + (0.5 * b)));
} else {
v.push((((128.0 + (0.5 * r)) - (0.418688 * g)) - (0.081312 * b)));
}
}
}
return v;
}
function dsp__media2(a, b) {
let r = [];
for (let i = 0, sb_e21 = sb_len53(a); i < sb_e21; i++) {
r.push((((i >= 0 && i < a.length || sb_oob(a, i), a[i]) + (i >= 0 && i < b.length || sb_oob(b, i), b[i])) / 2.0));
}
return r;
}
function dsp__sstv_codifica(mi, img, fs) {
const m = sb_cp((mi >= 0 && mi < dsp__modos.length || sb_oob(dsp__modos, mi), dsp__modos[mi]));
const w = m.w;
const h = m.h;
dsp__enc_out = dsp__sin_floats();
dsp__enc_fs = fs;
dsp__enc_t = 0.0;
dsp__enc_ph = 0.0;
dsp__enc_tono(1900.0, 0.3);
dsp__enc_tono(1200.0, 0.01);
dsp__enc_tono(1900.0, 0.3);
dsp__enc_tono(1200.0, 0.03);
let par = 0;
let resto = m.vis;
for (let k = 0, sb_e22 = 7; k < sb_e22; k++) {
const b = sb_irem(resto, 2);
resto = sb_idiv(resto, 2);
par = sb_irem((par + b <= 9007199254740991 && par + b >= -9007199254740991 || sb_ovf(), par + b), 2);
if ((b === 1)) {
dsp__enc_tono(1100.0, 0.03);
} else {
dsp__enc_tono(1300.0, 0.03);
}
}
if ((par === 1)) {
dsp__enc_tono(1100.0, 0.03);
} else {
dsp__enc_tono(1300.0, 0.03);
}
dsp__enc_tono(1200.0, 0.03);
if ((m.tipo === 0)) {
for (let y = 0, sb_e23 = h; y < sb_e23; y++) {
if (m.scott) {
dsp__enc_tono(1500.0, m.sep);
dsp__enc_barrido(dsp__enc_plano(img, w, y, 1), m.scan);
dsp__enc_tono(1500.0, m.sep);
dsp__enc_barrido(dsp__enc_plano(img, w, y, 2), m.scan);
dsp__enc_tono(1200.0, m.sync);
dsp__enc_tono(1500.0, m.pre);
dsp__enc_barrido(dsp__enc_plano(img, w, y, 0), m.scan);
} else {
dsp__enc_tono(1200.0, m.sync);
dsp__enc_tono(1500.0, m.pre);
for (let c of sb_iter([1, 2, 0])) {
dsp__enc_barrido(dsp__enc_plano(img, w, y, c), m.scan);
dsp__enc_tono(1500.0, m.sep);
}
}
}
} else {
if ((m.tipo === 1)) {
let y = 0;
while ((y < h)) {
dsp__enc_tono(1200.0, m.sync);
dsp__enc_tono(1500.0, m.pre);
dsp__enc_barrido(dsp__enc_ycc(img, w, y, 0), m.scan);
dsp__enc_barrido(dsp__media2(dsp__enc_ycc(img, w, y, 2), dsp__enc_ycc(img, w, (y + 1 <= 9007199254740991 && y + 1 >= -9007199254740991 || sb_ovf(), y + 1), 2)), m.scan);
dsp__enc_barrido(dsp__media2(dsp__enc_ycc(img, w, y, 1), dsp__enc_ycc(img, w, (y + 1 <= 9007199254740991 && y + 1 >= -9007199254740991 || sb_ovf(), y + 1), 1)), m.scan);
dsp__enc_barrido(dsp__enc_ycc(img, w, (y + 1 <= 9007199254740991 && y + 1 >= -9007199254740991 || sb_ovf(), y + 1), 0), m.scan);
{
const sb_t = y + 2;
if (sb_t > 9007199254740991 || sb_t < -9007199254740991) throw sb_ov2000742;
y = sb_t;
}
}
} else {
for (let y = 0, sb_e24 = h; y < sb_e24; y++) {
const y0 = y - sb_irem(y, 2);
if (y0 > 9007199254740991 || y0 < -9007199254740991) throw sb_ov2000746;
let comp = 2;
if ((sb_irem(y, 2) === 1)) {
comp = 1;
}
const dos = dsp__media2(dsp__enc_ycc(img, w, y0, comp), dsp__enc_ycc(img, w, (y0 + 1 <= 9007199254740991 && y0 + 1 >= -9007199254740991 || sb_ovf(), y0 + 1), comp));
let ch = [];
for (let i = 0, sb_e25 = 160; i < sb_e25; i++) {
ch.push(((sb_at53(dos, (2 * i + 0 <= 9007199254740991 && 2 * i + 0 >= -9007199254740991 || sb_ovf(), 2 * i + 0)) + sb_at53(dos, sb_ck53((2 * i + 0 <= 9007199254740991 && 2 * i + 0 >= -9007199254740991 || sb_ovf(), 2 * i + 0) + 1))) / 2.0));
}
dsp__enc_tono(1200.0, 0.009);
dsp__enc_tono(1500.0, 0.003);
dsp__enc_barrido(dsp__enc_ycc(img, w, y, 0), 0.088);
if ((sb_irem(y, 2) === 0)) {
dsp__enc_tono(1500.0, 0.0045);
} else {
dsp__enc_tono(2300.0, 0.0045);
}
dsp__enc_tono(1900.0, 0.0015);
dsp__enc_barrido(ch, 0.044);
}
}
}
dsp__enc_tono(1500.0, 0.5);
return sb_cp(dsp__enc_out);
}
function dsp__imagen_sintetica(w, h) {
const barras = [255, 255, 255, 255, 255, 0, 0, 255, 255, 0, 255, 0, 255, 0, 255, 255, 0, 0, 0, 0, 255, 0, 0, 0];
let px = [];
const fw = w;
const fh = h;
for (let y = 0, sb_e26 = h; y < sb_e26; y++) {
for (let x = 0, sb_e27 = w; x < sb_e27; x++) {
let r = 30;
let g = 58;
let b = 138;
if ((y < (fh * 0.25))) {
const k = sb_idiv((x * 8 + 0 <= 9007199254740991 && x * 8 + 0 >= -9007199254740991 || sb_ovf(), x * 8 + 0), w) * 3 + 0;
if (k > 9007199254740991 || k < -9007199254740991) throw sb_ov2000774;
r = (k >= 0 && k < barras.length || sb_oob(barras, k), barras[k]);
g = sb_at53(barras, (k + 1 <= 9007199254740991 && k + 1 >= -9007199254740991 || sb_ovf(), k + 1));
b = sb_at53(barras, (k + 2 <= 9007199254740991 && k + 2 >= -9007199254740991 || sb_ovf(), k + 2));
} else {
if ((y < (fh * 0.37))) {
const v = sb_idiv((x * 255 + 0 <= 9007199254740991 && x * 255 + 0 >= -9007199254740991 || sb_ovf(), x * 255 + 0), (w - 1 <= 9007199254740991 && w - 1 >= -9007199254740991 || sb_ovf(), w - 1));
r = v;
g = v;
b = v;
} else {
const dx = (x - (fw * 0.78));
const dy = (y - (fh * 0.68));
if ((((dx * dx) + (dy * dy)) < ((fh * 0.17) * (fh * 0.17)))) {
r = 245;
g = 158;
b = 11;
}
}
}
px.push(r);
px.push(g);
px.push(b);
}
}
return px;
}
function dsp__fft_mag(x, desde, n) {
let re = dsp__ceros(n);
let im = dsp__ceros(n);
const nx = __g_24(n, sb_ck53(sb_len53(x) - desde));
const sb_a28 = 0, sb_e28 = nx;
if ((sb_a28 >= sb_e28 || sb_a28 >= 0 && sb_e28 <= re.length)) {
for (let i = sb_a28; i < sb_e28; i++) {
re[i] = (sb_at53(x, (desde + i <= 9007199254740991 && desde + i >= -9007199254740991 || sb_ovf(), desde + i)) * (0.5 - (0.5 * nat_math_cos(sb_n(((dsp__DOS_PI * i) / (n - 1 <= 9007199254740991 && n - 1 >= -9007199254740991 || sb_ovf(), n - 1)))))));
}
} else {
for (let i = sb_a28; i < sb_e28; i++) {
sb_put53(re, i, (sb_at53(x, (desde + i <= 9007199254740991 && desde + i >= -9007199254740991 || sb_ovf(), desde + i)) * (0.5 - (0.5 * nat_math_cos(sb_n(((dsp__DOS_PI * i) / (n - 1 <= 9007199254740991 && n - 1 >= -9007199254740991 || sb_ovf(), n - 1))))))));
}
}
let j = 0;
for (let i = 1, sb_e29 = n; i < sb_e29; i++) {
let bit = sb_idiv(n, 2);
while (((bit > 0) && (j >= bit))) {
{
const sb_t = j - bit;
if (sb_t > 9007199254740991 || sb_t < -9007199254740991) throw sb_ov2000799;
j = sb_t;
}
bit = sb_idiv(bit, 2);
}
{
const sb_t = j + bit;
if (sb_t > 9007199254740991 || sb_t < -9007199254740991) throw sb_ov2000800;
j = sb_t;
}
if ((i < j)) {
const tr = (i >= 0 && i < re.length || sb_oob(re, i), re[i]);
sb_put53(re, i, (j >= 0 && j < re.length || sb_oob(re, j), re[j]));
if (!(j >= 0 && j < re.length)) sb_oob(re, j);
re[j] = tr;
}
}
let l = 2;
while ((l <= n)) {
const ang = (0.0 - (dsp__DOS_PI / l));
const wr = nat_math_cos(sb_n(ang));
const wi = nat_math_sin(sb_n(ang));
const mitad = sb_idiv(l, 2);
let i = 0;
while ((i < n)) {
let cr = 1.0;
let ci = 0.0;
for (let k = 0, sb_e30 = mitad; k < sb_e30; k++) {
const a = i + k;
if (a > 9007199254740991 || a < -9007199254740991) throw sb_ov2000818;
const b = a + mitad;
if (b > 9007199254740991 || b < -9007199254740991) throw sb_ov2000819;
const tr = (((b >= 0 && b < re.length || sb_oob(re, b), re[b]) * cr) - ((b >= 0 && b < im.length || sb_oob(im, b), im[b]) * ci));
const ti = (((b >= 0 && b < re.length || sb_oob(re, b), re[b]) * ci) + ((b >= 0 && b < im.length || sb_oob(im, b), im[b]) * cr));
sb_put53(re, b, ((a >= 0 && a < re.length || sb_oob(re, a), re[a]) - tr));
sb_put53(im, b, ((a >= 0 && a < im.length || sb_oob(im, a), im[a]) - ti));
sb_put53(re, a, ((a >= 0 && a < re.length || sb_oob(re, a), re[a]) + tr));
sb_put53(im, a, ((a >= 0 && a < im.length || sb_oob(im, a), im[a]) + ti));
const nr = ((cr * wr) - (ci * wi));
ci = ((cr * wi) + (ci * wr));
cr = nr;
}
{
const sb_t = i + l;
if (sb_t > 9007199254740991 || sb_t < -9007199254740991) throw sb_ov2000830;
i = sb_t;
}
}
{
const sb_t = l * 2 + 0;
if (sb_t > 9007199254740991 || sb_t < -9007199254740991) throw sb_ov2000832;
l = sb_t;
}
}
let out = [];
for (let i = 0, sb_e31 = sb_idiv(n, 2); i < sb_e31; i++) {
out.push((sb_sqrt((((i >= 0 && i < re.length || sb_oob(re, i), re[i]) * (i >= 0 && i < re.length || sb_oob(re, i), re[i])) + ((i >= 0 && i < im.length || sb_oob(im, i), im[i]) * (i >= 0 && i < im.length || sb_oob(im, i), im[i])))) / n));
}
return out;
}
function app__esc(s) {
return sb_replace(sb_replace(s, "\\", "\\\\"), "\"", "\\\"");
}
function app__manda(s) {
app__salida.push(s);
}
function app__anota(s) {
app__manda((("{\"t\":\"log\",\"s\":\"" + app__esc(s)) + "\"}"));
}
function app__enteros(v) {
let t = [];
for (let x of sb_iter(v)) {
t.push(sb_str(BigInt(x)));
}
return sb_join(t, ",");
}
function app__sin_textos() {
let v = [];
return v;
}
function app__toma() {
const r = (("[" + sb_join(app__salida, ",")) + "]");
app__salida = app__sin_textos();
return r;
}
function app__ocupado() {
return (app__probando || app__emitiendo);
}
function app__trozo(ini, largo) {
let t = [];
for (let i = ini, sb_e32 = (ini + largo <= 9007199254740991 && ini + largo >= -9007199254740991 || sb_ovf(), ini + largo); i < sb_e32; i++) {
t.push(sb_str(BigInt((i >= 0 && i < dsp__pixeles.length || sb_oob(dsp__pixeles, i), dsp__pixeles[i]))));
}
return sb_join(t, ",");
}
function app__recoge() {
for (let e of sb_iter(dsp__eventos)) {
if ((e.tipo === "log")) {
app__anota(e.texto);
} else {
if ((e.tipo === "modo")) {
app__manda((((((("{\"t\":\"modo\",\"n\":\"" + e.texto) + "\",\"w\":") + sb_str(BigInt(sb_at53(dsp__modos, e.n).w))) + ",\"h\":") + sb_str(BigInt(sb_at53(dsp__modos, e.n).h))) + "}"));
} else {
if ((e.tipo === "fila")) {
app__manda((((("{\"t\":\"fila\",\"y\":" + sb_str(BigInt(e.n))) + ",\"px\":[") + app__trozo(e.ini, e.largo)) + "]}"));
} else {
app__manda((((("{\"t\":\"" + e.tipo) + "\",\"lineas\":") + sb_str(BigInt(e.n))) + "}"));
}
}
}
}
dsp__limpia_eventos();
}
function app__medidores(x, desde) {
const n = 4096;
let col = "";
if ((sb_ck53(sb_len53(x) - desde) >= n)) {
let corto = [];
for (let i = 0, sb_e33 = sb_idiv(n, 4); i < sb_e33; i++) {
const j = desde + (i * 4 + 0 <= 9007199254740991 && i * 4 + 0 >= -9007199254740991 || sb_ovf(), i * 4 + 0);
if (j > 9007199254740991 || j < -9007199254740991) throw sb_ov3000060;
corto.push((((((j >= 0 && j < x.length || sb_oob(x, j), x[j]) + sb_at53(x, (j + 1 <= 9007199254740991 && j + 1 >= -9007199254740991 || sb_ovf(), j + 1))) + sb_at53(x, (j + 2 <= 9007199254740991 && j + 2 >= -9007199254740991 || sb_ovf(), j + 2))) + sb_at53(x, (j + 3 <= 9007199254740991 && j + 3 >= -9007199254740991 || sb_ovf(), j + 3))) * 0.25));
}
const mag = dsp__fft_mag(corto, 0, sb_idiv(n, 4));
let eb = 0.0;
let et = 0.0;
const sb_a34 = 1, sb_e34 = sb_len53(mag);
if ((sb_a34 >= sb_e34 || sb_a34 >= 0 && sb_e34 <= mag.length)) {
for (let k = sb_a34; k < sb_e34; k++) {
const f = ((k * app__fs_actual) / n);
if ((f > 4000.0)) {
break;
}
const e = (mag[k] * mag[k]);
if ((f >= 100.0)) {
et = (et + e);
}
if (((f >= 1100.0) && (f <= 2400.0))) {
eb = (eb + e);
}
}
} else {
for (let k = sb_a34; k < sb_e34; k++) {
const f = ((k * app__fs_actual) / n);
if ((f > 4000.0)) {
break;
}
const e = ((k >= 0 && k < mag.length || sb_oob(mag, k), mag[k]) * (k >= 0 && k < mag.length || sb_oob(mag, k), mag[k]));
if ((f >= 100.0)) {
et = (et + e);
}
if (((f >= 1100.0) && (f <= 2400.0))) {
eb = (eb + e);
}
}
}
if ((et > 1e-12)) {
const r = (eb / et);
if ((app__banda < 0.0)) {
app__banda = r;
} else {
app__banda = ((0.7 * app__banda) + (0.3 * r));
}
}
let c = [];
for (let y = 0, sb_e35 = 120; y < sb_e35; y++) {
const k = __g_28(sb_ck53(sb_len53(mag) - 1), sb_int53(nat_math_round(sb_n(((((1.0 - (y / 119.0)) * 3000.0) * n) / app__fs_actual)))));
const db = (20.0 * nat_math_log10(sb_n(((k >= 0 && k < mag.length || sb_oob(mag, k), mag[k]) + 1e-9))));
c.push(sb_int53(nat_math_round(sb_n((__g_30(0.0, __g_29(1.0, ((db + 85.0) / 70.0))) * 255.0)))));
}
col = app__enteros(c);
}
let f = (0 - 1);
if ((dsp__st_f > 0.0)) {
f = sb_int53(nat_math_round(sb_n(dsp__st_f)));
}
let pc = (0 - 1);
if (((dsp__st_level >= 0.003) && (app__banda >= 0.0))) {
pc = sb_int53(nat_math_round(sb_n((app__banda * 100.0))));
}
app__manda((((((((((("{\"t\":\"medidores\",\"nivel\":" + sb_str(BigInt(sb_int53(nat_math_round(sb_n(__g_31(100.0, (dsp__st_level * 300.0)))))))) + ",\"f\":") + sb_str(BigInt(f))) + ",\"banda\":") + sb_str(BigInt(pc))) + ",\"diag\":\"") + app__esc(dsp__st_diag)) + "\",\"col\":[") + col) + "]}"));
}
function app__imagen(m, pixeles) {
if ((sb_len53(pixeles) === 0)) {
return dsp__imagen_sintetica((m >= 0 && m < dsp__modos.length || sb_oob(dsp__modos, m), dsp__modos[m]).w, (m >= 0 && m < dsp__modos.length || sb_oob(dsp__modos, m), dsp__modos[m]).h);
}
let img = [];
for (let s of sb_iter(sb_split(pixeles, ","))) {
img.push(sb_int53(s));
}
return img;
}
function app__modo_de_prueba(m) {
if ((m >= 0)) {
return m;
}
return 5;
}
function app__orden(nombre, datos) {
dsp__init_modos();
if ((nombre === "listo")) {
let l = [];
for (let m of sb_iter(dsp__modos)) {
l.push((((((("{\"n\":\"" + m.nombre) + "\",\"w\":") + sb_str(BigInt(m.w))) + ",\"h\":") + sb_str(BigInt(m.h))) + "}"));
}
app__manda((("{\"t\":\"modos\",\"lista\":[" + sb_join(l, ",")) + "]}"));
} else {
if ((nombre === "iniciar")) {
const p = sb_split(datos, ",");
app__probando = false;
app__fs_actual = sb_float((0 >= 0 && 0 < p.length || sb_oob(p, 0), p[0]));
app__banda = (-1.0);
dsp__dec_init(app__fs_actual);
dsp__dec_forzar(sb_int53((1 >= 0 && 1 < p.length || sb_oob(p, 1), p[1])));
} else {
if ((nombre === "audio")) {
let x = [];
for (let s of sb_iter(sb_split(datos, ","))) {
x.push((sb_float(s) / 32767.0));
}
dsp__dec_process(x);
app__recoge();
app__medidores(x, 0);
} else {
if ((nombre === "forzar")) {
dsp__dec_forzar(sb_int53(datos));
} else {
if ((nombre === "parar")) {
app__probando = false;
} else {
if ((nombre === "prueba")) {
const p = sb_split(datos, ";");
const m = app__modo_de_prueba(sb_int53((0 >= 0 && 0 < p.length || sb_oob(p, 0), p[0])));
let pixeles = "";
if ((sb_len53(p) > 1)) {
pixeles = (1 >= 0 && 1 < p.length || sb_oob(p, 1), p[1]);
}
app__fs_actual = 48000.0;
app__banda = (-1.0);
app__prueba_sig = dsp__sstv_codifica(m, app__imagen(m, pixeles), app__fs_actual);
app__prueba_i = 0;
app__probando = true;
dsp__dec_init(app__fs_actual);
app__anota((((("prueba sin micro: " + (m >= 0 && m < dsp__modos.length || sb_oob(dsp__modos, m), dsp__modos[m]).nombre) + ", ") + sb_str(BigInt(sb_idiv(sb_len53(app__prueba_sig), 48000)))) + " s de audio a 48000 Hz"));
} else {
if ((nombre === "emitir")) {
const p = sb_split(datos, ";");
const m = app__modo_de_prueba(sb_int53((0 >= 0 && 0 < p.length || sb_oob(p, 0), p[0])));
let pixeles = "";
if ((sb_len53(p) > 1)) {
pixeles = (1 >= 0 && 1 < p.length || sb_oob(p, 1), p[1]);
}
app__emite_sig = dsp__sstv_codifica(m, app__imagen(m, pixeles), 24000.0);
app__emite_i = 0;
app__emitiendo = true;
app__anota((((("preparando " + (m >= 0 && m < dsp__modos.length || sb_oob(dsp__modos, m), dsp__modos[m]).nombre) + " para el altavoz (") + sb_str(BigInt(sb_idiv(sb_len53(app__emite_sig), 24000)))) + " s)"));
}
}
}
}
}
}
}
}
function app__paso() {
if (app__probando) {
let ultimo = app__prueba_i;
for (let k = 0, sb_e36 = 4; k < sb_e36; k++) {
if ((app__prueba_i >= sb_len53(app__prueba_sig))) {
break;
}
ultimo = app__prueba_i;
dsp__dec_tramo(app__prueba_sig, app__prueba_i, __g_33(sb_len53(app__prueba_sig), (app__prueba_i + 4096 <= 9007199254740991 && app__prueba_i + 4096 >= -9007199254740991 || sb_ovf(), app__prueba_i + 4096)));
{
const sb_t = app__prueba_i + 4096;
if (sb_t > 9007199254740991 || sb_t < -9007199254740991) throw sb_ov3000161;
app__prueba_i = sb_t;
}
app__recoge();
app__medidores(app__prueba_sig, ultimo);
}
if ((app__prueba_i >= sb_len53(app__prueba_sig))) {
app__probando = false;
app__prueba_sig = dsp__sin_floats();
app__manda("{\"t\":\"prueba_fin\"}");
}
}
if (app__emitiendo) {
const fin = __g_34(sb_len53(app__emite_sig), (app__emite_i + 24000 <= 9007199254740991 && app__emite_i + 24000 >= -9007199254740991 || sb_ovf(), app__emite_i + 24000));
let v = [];
for (let i = app__emite_i, sb_e37 = fin; i < sb_e37; i++) {
v.push(sb_int53(nat_math_round(sb_n(((i >= 0 && i < app__emite_sig.length || sb_oob(app__emite_sig, i), app__emite_sig[i]) * 32767.0)))));
}
app__emite_i = fin;
let ultimo = "false";
if ((fin >= sb_len53(app__emite_sig))) {
app__emitiendo = false;
app__emite_sig = dsp__sin_floats();
ultimo = "true";
}
app__manda((((("{\"t\":\"audio\",\"fs\":24000,\"fin\":" + ultimo) + ",\"v\":[") + app__enteros(v)) + "]}"));
}
}
function api_orden(nombre, datos) {
app__orden(nombre, datos);
return app__toma();
}
function api_paso() {
app__paso();
return app__toma();
}
function api_ocupado() {
return app__ocupado();
}
function __g_1(a0, a1) {
const x = a0;
const y = a1;
if ((y > x)) {
return y;
}
return x;
}
function __g_2(a0, a1) {
const x = a0;
const y = a1;
if ((y > x)) {
return y;
}
return x;
}
function __g_3(a0, a1) {
const x = a0;
const y = a1;
if ((y < x)) {
return y;
}
return x;
}
function __g_4(a0, a1) {
const x = a0;
const y = a1;
if ((y < x)) {
return y;
}
return x;
}
function __g_5(a0, a1) {
const x = a0;
const y = a1;
if ((y < x)) {
return y;
}
return x;
}
function __g_6(a0, a1) {
const x = a0;
const y = a1;
if ((y > x)) {
return y;
}
return x;
}
function __g_7(a0, a1) {
const x = a0;
const y = a1;
if ((y > x)) {
return y;
}
return x;
}
function __g_8(a0, a1) {
const x = a0;
const y = a1;
if ((y < x)) {
return y;
}
return x;
}
function __g_9(a0, a1) {
const x = a0;
const y = a1;
if ((y < x)) {
return y;
}
return x;
}
function __g_10(a0, a1) {
const x = a0;
const y = a1;
if ((y > x)) {
return y;
}
return x;
}
function __g_11(a0, a1) {
const x = a0;
const y = a1;
if ((y < x)) {
return y;
}
return x;
}
function __g_12(a0, a1) {
const x = a0;
const y = a1;
if ((y > x)) {
return y;
}
return x;
}
function __g_13(a0, a1) {
const x = a0;
const y = a1;
if ((y < x)) {
return y;
}
return x;
}
function __g_14(a0, a1) {
const x = a0;
const y = a1;
if ((y > x)) {
return y;
}
return x;
}
function __g_15(a0, a1) {
const x = a0;
const y = a1;
if ((y < x)) {
return y;
}
return x;
}
function __g_16(a0, a1) {
const x = a0;
const y = a1;
if ((y < x)) {
return y;
}
return x;
}
function __g_17(a0, a1) {
const x = a0;
const y = a1;
if ((y < x)) {
return y;
}
return x;
}
function __g_18(a0, a1) {
const x = a0;
const y = a1;
if ((y > x)) {
return y;
}
return x;
}
function __g_19(a0, a1) {
const x = a0;
const y = a1;
if ((y > x)) {
return y;
}
return x;
}
function __g_20(a0, a1) {
const x = a0;
const y = a1;
if ((y > x)) {
return y;
}
return x;
}
function __g_21(a0, a1) {
const x = a0;
const y = a1;
if ((y > x)) {
return y;
}
return x;
}
function __g_22(a0, a1) {
const x = a0;
const y = a1;
if ((y < x)) {
return y;
}
return x;
}
function __g_23(a0, a1) {
const x = a0;
const y = a1;
if ((y > x)) {
return y;
}
return x;
}
function __g_24(a0, a1) {
const x = a0;
const y = a1;
if ((y < x)) {
return y;
}
return x;
}
function __g_28(a0, a1) {
const x = a0;
const y = a1;
if ((y < x)) {
return y;
}
return x;
}
function __g_29(a0, a1) {
const x = a0;
const y = a1;
if ((y < x)) {
return y;
}
return x;
}
function __g_30(a0, a1) {
const x = a0;
const y = a1;
if ((y > x)) {
return y;
}
return x;
}
function __g_31(a0, a1) {
const x = a0;
const y = a1;
if ((y < x)) {
return y;
}
return x;
}
function __g_33(a0, a1) {
const x = a0;
const y = a1;
if ((y < x)) {
return y;
}
return x;
}
function __g_34(a0, a1) {
const x = a0;
const y = a1;
if ((y < x)) {
return y;
}
return x;
}
function sb_top() {
math__PI = 3.141592653589793;
math__TAU = 6.283185307179586;
math__E = 2.718281828459045;
dsp__SIN = (-1000000000.0);
dsp__DOS_PI = 6.283185307179586;
dsp__WP = 0.004;
dsp__TOLP = 0.005;
dsp__modos = [];
dsp__orden = [];
dsp__pixeles = [];
dsp__eventos = [];
dsp__fm_fs = 48000.0;
dsp__fm_fsd = 24000.0;
dsp__fm_D = 2;
dsp__fm_L = 15;
dsp__fm_cr = 1.0;
dsp__fm_ci = 0.0;
dsp__fm_pr = 1.0;
dsp__fm_pi = 0.0;
dsp__fm_b1r = [];
dsp__fm_b1i = [];
dsp__fm_b2r = [];
dsp__fm_b2i = [];
dsp__fm_k = 0;
dsp__fm_s1r = 0.0;
dsp__fm_s1i = 0.0;
dsp__fm_s2r = 0.0;
dsp__fm_s2i = 0.0;
dsp__fm_zr0 = 0.0;
dsp__fm_zi0 = 0.0;
dsp__fm_ar = 0.0;
dsp__fm_ai = 0.0;
dsp__fm_ac = 0;
dsp__fm_base = 0;
dsp__fm_re = [];
dsp__fm_im = [];
dsp__fm_zr = [];
dsp__fm_zi = [];
dsp__fm_n = 0;
dsp__RING = 524288;
dsp__dec_estado = "buscar";
dsp__dec_forzado = (0 - 1);
dsp__dec_modo = 0;
dsp__dec_scanT = 0.0;
dsp__dec_esperado = 0.0;
dsp__dec_fila = 0;
dsp__dec_fallos = 0;
dsp__dec_tol = 0.02;
dsp__dec_r36y = [];
dsp__dec_r36cr = [];
dsp__dec_pulsos = [];
dsp__dec_rIni = (-1.0);
dsp__dec_rFin = (-1.0);
dsp__dec_pulsoT = 0.0;
dsp__dec_ultDiag = 0.0;
dsp__dec_ultTexto = "";
dsp__dec_ultAviso = (-10.0);
dsp__st_level = 0.0;
dsp__st_f = (-1000000000.0);
dsp__st_diag = "";
dsp__enc_out = [];
dsp__enc_fs = 48000.0;
dsp__enc_t = 0.0;
dsp__enc_ph = 0.0;
app__salida = [];
app__banda = (-1.0);
app__prueba_sig = [];
app__prueba_i = 0;
app__probando = false;
app__emite_sig = [];
app__emite_i = 0;
app__emitiendo = false;
app__fs_actual = 48000.0;
let nunca = 0;
if ((nunca === 1)) {
sb_print(api_orden("", ""), api_paso(), api_ocupado());
}
const consola = document.getElementById("spork-console");
if (consola) consola.remove();
let ui = null, trabajando = false;
function bombea() {
ui.recibe(JSON.parse(api_paso()));
if (api_ocupado()) setTimeout(bombea, 0); else trabajando = false;
}
function envia(nombre, datos) {
ui.recibe(JSON.parse(api_orden(nombre, datos)));
if (api_ocupado() && !trabajando) { trabajando = true; setTimeout(bombea, 30); }
}
const guion = document.createElement("script");
guion.src = "assets/ui.js";
guion.onload = () => { ui = SSTV(envia); window.sstv = ui; };
guion.onerror = () => document.body.append("No encuentro assets/ui.js");
document.head.appendChild(guion);
}
sb_lineNames.set(1000011, "línea 11 de math.sb");
sb_lineNames.set(1000012, "línea 12 de math.sb");
sb_lineNames.set(1000013, "línea 13 de math.sb");
sb_lineNames.set(2000005, "línea 5 de dsp.sb");
sb_lineNames.set(2000006, "línea 6 de dsp.sb");
sb_lineNames.set(2000007, "línea 7 de dsp.sb");
sb_lineNames.set(2000008, "línea 8 de dsp.sb");
sb_lineNames.set(2000011, "línea 11 de dsp.sb");
sb_lineNames.set(2000012, "línea 12 de dsp.sb");
sb_lineNames.set(2000013, "línea 13 de dsp.sb");
sb_lineNames.set(2000023, "línea 23 de dsp.sb");
sb_lineNames.set(2000024, "línea 24 de dsp.sb");
sb_lineNames.set(2000027, "línea 27 de dsp.sb");
sb_lineNames.set(2000028, "línea 28 de dsp.sb");
sb_lineNames.set(2000029, "línea 29 de dsp.sb");
sb_lineNames.set(2000030, "línea 30 de dsp.sb");
sb_lineNames.set(2000031, "línea 31 de dsp.sb");
sb_lineNames.set(2000032, "línea 32 de dsp.sb");
sb_lineNames.set(2000033, "línea 33 de dsp.sb");
sb_lineNames.set(2000034, "línea 34 de dsp.sb");
sb_lineNames.set(2000035, "línea 35 de dsp.sb");
sb_lineNames.set(2000036, "línea 36 de dsp.sb");
sb_lineNames.set(2000037, "línea 37 de dsp.sb");
sb_lineNames.set(2000038, "línea 38 de dsp.sb");
sb_lineNames.set(2000039, "línea 39 de dsp.sb");
sb_lineNames.set(2000040, "línea 40 de dsp.sb");
sb_lineNames.set(2000042, "línea 42 de dsp.sb");
sb_lineNames.set(2000043, "línea 43 de dsp.sb");
sb_lineNames.set(2000048, "línea 48 de dsp.sb");
sb_lineNames.set(2000049, "línea 49 de dsp.sb");
sb_lineNames.set(2000050, "línea 50 de dsp.sb");
sb_lineNames.set(2000051, "línea 51 de dsp.sb");
sb_lineNames.set(2000056, "línea 56 de dsp.sb");
sb_lineNames.set(2000057, "línea 57 de dsp.sb");
sb_lineNames.set(2000058, "línea 58 de dsp.sb");
sb_lineNames.set(2000059, "línea 59 de dsp.sb");
sb_lineNames.set(2000060, "línea 60 de dsp.sb");
sb_lineNames.set(2000061, "línea 61 de dsp.sb");
sb_lineNames.set(2000062, "línea 62 de dsp.sb");
sb_lineNames.set(2000064, "línea 64 de dsp.sb");
sb_lineNames.set(2000065, "línea 65 de dsp.sb");
sb_lineNames.set(2000066, "línea 66 de dsp.sb");
sb_lineNames.set(2000067, "línea 67 de dsp.sb");
sb_lineNames.set(2000068, "línea 68 de dsp.sb");
sb_lineNames.set(2000069, "línea 69 de dsp.sb");
sb_lineNames.set(2000070, "línea 70 de dsp.sb");
sb_lineNames.set(2000073, "línea 73 de dsp.sb");
sb_lineNames.set(2000074, "línea 74 de dsp.sb");
sb_lineNames.set(2000075, "línea 75 de dsp.sb");
sb_lineNames.set(2000076, "línea 76 de dsp.sb");
sb_lineNames.set(2000077, "línea 77 de dsp.sb");
sb_lineNames.set(2000079, "línea 79 de dsp.sb");
sb_lineNames.set(2000084, "línea 84 de dsp.sb");
sb_lineNames.set(2000085, "línea 85 de dsp.sb");
sb_lineNames.set(2000091, "línea 91 de dsp.sb");
sb_lineNames.set(2000092, "línea 92 de dsp.sb");
sb_lineNames.set(2000095, "línea 95 de dsp.sb");
sb_lineNames.set(2000096, "línea 96 de dsp.sb");
sb_lineNames.set(2000097, "línea 97 de dsp.sb");
sb_lineNames.set(2000098, "línea 98 de dsp.sb");
sb_lineNames.set(2000100, "línea 100 de dsp.sb");
sb_lineNames.set(2000102, "línea 102 de dsp.sb");
sb_lineNames.set(2000103, "línea 103 de dsp.sb");
sb_lineNames.set(2000108, "línea 108 de dsp.sb");
sb_lineNames.set(2000109, "línea 109 de dsp.sb");
sb_lineNames.set(2000110, "línea 110 de dsp.sb");
sb_lineNames.set(2000111, "línea 111 de dsp.sb");
sb_lineNames.set(2000112, "línea 112 de dsp.sb");
sb_lineNames.set(2000113, "línea 113 de dsp.sb");
sb_lineNames.set(2000114, "línea 114 de dsp.sb");
sb_lineNames.set(2000115, "línea 115 de dsp.sb");
sb_lineNames.set(2000116, "línea 116 de dsp.sb");
sb_lineNames.set(2000117, "línea 117 de dsp.sb");
sb_lineNames.set(2000118, "línea 118 de dsp.sb");
sb_lineNames.set(2000119, "línea 119 de dsp.sb");
sb_lineNames.set(2000120, "línea 120 de dsp.sb");
sb_lineNames.set(2000121, "línea 121 de dsp.sb");
sb_lineNames.set(2000122, "línea 122 de dsp.sb");
sb_lineNames.set(2000123, "línea 123 de dsp.sb");
sb_lineNames.set(2000124, "línea 124 de dsp.sb");
sb_lineNames.set(2000125, "línea 125 de dsp.sb");
sb_lineNames.set(2000126, "línea 126 de dsp.sb");
sb_lineNames.set(2000127, "línea 127 de dsp.sb");
sb_lineNames.set(2000128, "línea 128 de dsp.sb");
sb_lineNames.set(2000129, "línea 129 de dsp.sb");
sb_lineNames.set(2000130, "línea 130 de dsp.sb");
sb_lineNames.set(2000131, "línea 131 de dsp.sb");
sb_lineNames.set(2000132, "línea 132 de dsp.sb");
sb_lineNames.set(2000133, "línea 133 de dsp.sb");
sb_lineNames.set(2000134, "línea 134 de dsp.sb");
sb_lineNames.set(2000135, "línea 135 de dsp.sb");
sb_lineNames.set(2000137, "línea 137 de dsp.sb");
sb_lineNames.set(2000140, "línea 140 de dsp.sb");
sb_lineNames.set(2000141, "línea 141 de dsp.sb");
sb_lineNames.set(2000142, "línea 142 de dsp.sb");
sb_lineNames.set(2000143, "línea 143 de dsp.sb");
sb_lineNames.set(2000144, "línea 144 de dsp.sb");
sb_lineNames.set(2000145, "línea 145 de dsp.sb");
sb_lineNames.set(2000146, "línea 146 de dsp.sb");
sb_lineNames.set(2000147, "línea 147 de dsp.sb");
sb_lineNames.set(2000148, "línea 148 de dsp.sb");
sb_lineNames.set(2000149, "línea 149 de dsp.sb");
sb_lineNames.set(2000150, "línea 150 de dsp.sb");
sb_lineNames.set(2000155, "línea 155 de dsp.sb");
sb_lineNames.set(2000156, "línea 156 de dsp.sb");
sb_lineNames.set(2000157, "línea 157 de dsp.sb");
sb_lineNames.set(2000158, "línea 158 de dsp.sb");
sb_lineNames.set(2000159, "línea 159 de dsp.sb");
sb_lineNames.set(2000160, "línea 160 de dsp.sb");
sb_lineNames.set(2000161, "línea 161 de dsp.sb");
sb_lineNames.set(2000162, "línea 162 de dsp.sb");
sb_lineNames.set(2000163, "línea 163 de dsp.sb");
sb_lineNames.set(2000164, "línea 164 de dsp.sb");
sb_lineNames.set(2000165, "línea 165 de dsp.sb");
sb_lineNames.set(2000166, "línea 166 de dsp.sb");
sb_lineNames.set(2000167, "línea 167 de dsp.sb");
sb_lineNames.set(2000168, "línea 168 de dsp.sb");
sb_lineNames.set(2000169, "línea 169 de dsp.sb");
sb_lineNames.set(2000170, "línea 170 de dsp.sb");
sb_lineNames.set(2000171, "línea 171 de dsp.sb");
sb_lineNames.set(2000173, "línea 173 de dsp.sb");
sb_lineNames.set(2000174, "línea 174 de dsp.sb");
sb_lineNames.set(2000175, "línea 175 de dsp.sb");
sb_lineNames.set(2000176, "línea 176 de dsp.sb");
sb_lineNames.set(2000177, "línea 177 de dsp.sb");
sb_lineNames.set(2000178, "línea 178 de dsp.sb");
sb_lineNames.set(2000179, "línea 179 de dsp.sb");
sb_lineNames.set(2000180, "línea 180 de dsp.sb");
sb_lineNames.set(2000181, "línea 181 de dsp.sb");
sb_lineNames.set(2000182, "línea 182 de dsp.sb");
sb_lineNames.set(2000183, "línea 183 de dsp.sb");
sb_lineNames.set(2000184, "línea 184 de dsp.sb");
sb_lineNames.set(2000185, "línea 185 de dsp.sb");
sb_lineNames.set(2000186, "línea 186 de dsp.sb");
sb_lineNames.set(2000187, "línea 187 de dsp.sb");
sb_lineNames.set(2000188, "línea 188 de dsp.sb");
sb_lineNames.set(2000189, "línea 189 de dsp.sb");
sb_lineNames.set(2000190, "línea 190 de dsp.sb");
sb_lineNames.set(2000191, "línea 191 de dsp.sb");
sb_lineNames.set(2000192, "línea 192 de dsp.sb");
sb_lineNames.set(2000193, "línea 193 de dsp.sb");
sb_lineNames.set(2000194, "línea 194 de dsp.sb");
sb_lineNames.set(2000197, "línea 197 de dsp.sb");
sb_lineNames.set(2000198, "línea 198 de dsp.sb");
sb_lineNames.set(2000199, "línea 199 de dsp.sb");
sb_lineNames.set(2000200, "línea 200 de dsp.sb");
sb_lineNames.set(2000201, "línea 201 de dsp.sb");
sb_lineNames.set(2000202, "línea 202 de dsp.sb");
sb_lineNames.set(2000203, "línea 203 de dsp.sb");
sb_lineNames.set(2000204, "línea 204 de dsp.sb");
sb_lineNames.set(2000205, "línea 205 de dsp.sb");
sb_lineNames.set(2000206, "línea 206 de dsp.sb");
sb_lineNames.set(2000207, "línea 207 de dsp.sb");
sb_lineNames.set(2000208, "línea 208 de dsp.sb");
sb_lineNames.set(2000209, "línea 209 de dsp.sb");
sb_lineNames.set(2000210, "línea 210 de dsp.sb");
sb_lineNames.set(2000211, "línea 211 de dsp.sb");
sb_lineNames.set(2000215, "línea 215 de dsp.sb");
sb_lineNames.set(2000216, "línea 216 de dsp.sb");
sb_lineNames.set(2000220, "línea 220 de dsp.sb");
sb_lineNames.set(2000221, "línea 221 de dsp.sb");
sb_lineNames.set(2000222, "línea 222 de dsp.sb");
sb_lineNames.set(2000225, "línea 225 de dsp.sb");
sb_lineNames.set(2000229, "línea 229 de dsp.sb");
sb_lineNames.set(2000230, "línea 230 de dsp.sb");
sb_lineNames.set(2000231, "línea 231 de dsp.sb");
sb_lineNames.set(2000232, "línea 232 de dsp.sb");
sb_lineNames.set(2000233, "línea 233 de dsp.sb");
sb_lineNames.set(2000234, "línea 234 de dsp.sb");
sb_lineNames.set(2000235, "línea 235 de dsp.sb");
sb_lineNames.set(2000237, "línea 237 de dsp.sb");
sb_lineNames.set(2000238, "línea 238 de dsp.sb");
sb_lineNames.set(2000239, "línea 239 de dsp.sb");
sb_lineNames.set(2000241, "línea 241 de dsp.sb");
sb_lineNames.set(2000242, "línea 242 de dsp.sb");
sb_lineNames.set(2000247, "línea 247 de dsp.sb");
sb_lineNames.set(2000248, "línea 248 de dsp.sb");
sb_lineNames.set(2000249, "línea 249 de dsp.sb");
sb_lineNames.set(2000250, "línea 250 de dsp.sb");
sb_lineNames.set(2000251, "línea 251 de dsp.sb");
sb_lineNames.set(2000252, "línea 252 de dsp.sb");
sb_lineNames.set(2000253, "línea 253 de dsp.sb");
sb_lineNames.set(2000254, "línea 254 de dsp.sb");
sb_lineNames.set(2000255, "línea 255 de dsp.sb");
sb_lineNames.set(2000256, "línea 256 de dsp.sb");
sb_lineNames.set(2000257, "línea 257 de dsp.sb");
sb_lineNames.set(2000258, "línea 258 de dsp.sb");
sb_lineNames.set(2000259, "línea 259 de dsp.sb");
sb_lineNames.set(2000261, "línea 261 de dsp.sb");
sb_lineNames.set(2000262, "línea 262 de dsp.sb");
sb_lineNames.set(2000263, "línea 263 de dsp.sb");
sb_lineNames.set(2000264, "línea 264 de dsp.sb");
sb_lineNames.set(2000265, "línea 265 de dsp.sb");
sb_lineNames.set(2000266, "línea 266 de dsp.sb");
sb_lineNames.set(2000267, "línea 267 de dsp.sb");
sb_lineNames.set(2000268, "línea 268 de dsp.sb");
sb_lineNames.set(2000269, "línea 269 de dsp.sb");
sb_lineNames.set(2000270, "línea 270 de dsp.sb");
sb_lineNames.set(2000272, "línea 272 de dsp.sb");
sb_lineNames.set(2000273, "línea 273 de dsp.sb");
sb_lineNames.set(2000276, "línea 276 de dsp.sb");
sb_lineNames.set(2000277, "línea 277 de dsp.sb");
sb_lineNames.set(2000283, "línea 283 de dsp.sb");
sb_lineNames.set(2000284, "línea 284 de dsp.sb");
sb_lineNames.set(2000285, "línea 285 de dsp.sb");
sb_lineNames.set(2000286, "línea 286 de dsp.sb");
sb_lineNames.set(2000287, "línea 287 de dsp.sb");
sb_lineNames.set(2000288, "línea 288 de dsp.sb");
sb_lineNames.set(2000289, "línea 289 de dsp.sb");
sb_lineNames.set(2000290, "línea 290 de dsp.sb");
sb_lineNames.set(2000291, "línea 291 de dsp.sb");
sb_lineNames.set(2000292, "línea 292 de dsp.sb");
sb_lineNames.set(2000293, "línea 293 de dsp.sb");
sb_lineNames.set(2000294, "línea 294 de dsp.sb");
sb_lineNames.set(2000295, "línea 295 de dsp.sb");
sb_lineNames.set(2000296, "línea 296 de dsp.sb");
sb_lineNames.set(2000297, "línea 297 de dsp.sb");
sb_lineNames.set(2000298, "línea 298 de dsp.sb");
sb_lineNames.set(2000299, "línea 299 de dsp.sb");
sb_lineNames.set(2000301, "línea 301 de dsp.sb");
sb_lineNames.set(2000302, "línea 302 de dsp.sb");
sb_lineNames.set(2000303, "línea 303 de dsp.sb");
sb_lineNames.set(2000306, "línea 306 de dsp.sb");
sb_lineNames.set(2000307, "línea 307 de dsp.sb");
sb_lineNames.set(2000308, "línea 308 de dsp.sb");
sb_lineNames.set(2000309, "línea 309 de dsp.sb");
sb_lineNames.set(2000310, "línea 310 de dsp.sb");
sb_lineNames.set(2000313, "línea 313 de dsp.sb");
sb_lineNames.set(2000316, "línea 316 de dsp.sb");
sb_lineNames.set(2000319, "línea 319 de dsp.sb");
sb_lineNames.set(2000320, "línea 320 de dsp.sb");
sb_lineNames.set(2000321, "línea 321 de dsp.sb");
sb_lineNames.set(2000322, "línea 322 de dsp.sb");
sb_lineNames.set(2000325, "línea 325 de dsp.sb");
sb_lineNames.set(2000329, "línea 329 de dsp.sb");
sb_lineNames.set(2000331, "línea 331 de dsp.sb");
sb_lineNames.set(2000332, "línea 332 de dsp.sb");
sb_lineNames.set(2000333, "línea 333 de dsp.sb");
sb_lineNames.set(2000334, "línea 334 de dsp.sb");
sb_lineNames.set(2000335, "línea 335 de dsp.sb");
sb_lineNames.set(2000336, "línea 336 de dsp.sb");
sb_lineNames.set(2000337, "línea 337 de dsp.sb");
sb_lineNames.set(2000339, "línea 339 de dsp.sb");
sb_lineNames.set(2000343, "línea 343 de dsp.sb");
sb_lineNames.set(2000344, "línea 344 de dsp.sb");
sb_lineNames.set(2000345, "línea 345 de dsp.sb");
sb_lineNames.set(2000351, "línea 351 de dsp.sb");
sb_lineNames.set(2000352, "línea 352 de dsp.sb");
sb_lineNames.set(2000353, "línea 353 de dsp.sb");
sb_lineNames.set(2000354, "línea 354 de dsp.sb");
sb_lineNames.set(2000355, "línea 355 de dsp.sb");
sb_lineNames.set(2000356, "línea 356 de dsp.sb");
sb_lineNames.set(2000357, "línea 357 de dsp.sb");
sb_lineNames.set(2000358, "línea 358 de dsp.sb");
sb_lineNames.set(2000359, "línea 359 de dsp.sb");
sb_lineNames.set(2000360, "línea 360 de dsp.sb");
sb_lineNames.set(2000361, "línea 361 de dsp.sb");
sb_lineNames.set(2000362, "línea 362 de dsp.sb");
sb_lineNames.set(2000364, "línea 364 de dsp.sb");
sb_lineNames.set(2000365, "línea 365 de dsp.sb");
sb_lineNames.set(2000367, "línea 367 de dsp.sb");
sb_lineNames.set(2000369, "línea 369 de dsp.sb");
sb_lineNames.set(2000370, "línea 370 de dsp.sb");
sb_lineNames.set(2000372, "línea 372 de dsp.sb");
sb_lineNames.set(2000374, "línea 374 de dsp.sb");
sb_lineNames.set(2000378, "línea 378 de dsp.sb");
sb_lineNames.set(2000379, "línea 379 de dsp.sb");
sb_lineNames.set(2000380, "línea 380 de dsp.sb");
sb_lineNames.set(2000385, "línea 385 de dsp.sb");
sb_lineNames.set(2000386, "línea 386 de dsp.sb");
sb_lineNames.set(2000387, "línea 387 de dsp.sb");
sb_lineNames.set(2000388, "línea 388 de dsp.sb");
sb_lineNames.set(2000389, "línea 389 de dsp.sb");
sb_lineNames.set(2000390, "línea 390 de dsp.sb");
sb_lineNames.set(2000391, "línea 391 de dsp.sb");
sb_lineNames.set(2000392, "línea 392 de dsp.sb");
sb_lineNames.set(2000393, "línea 393 de dsp.sb");
sb_lineNames.set(2000394, "línea 394 de dsp.sb");
sb_lineNames.set(2000395, "línea 395 de dsp.sb");
sb_lineNames.set(2000397, "línea 397 de dsp.sb");
sb_lineNames.set(2000399, "línea 399 de dsp.sb");
sb_lineNames.set(2000400, "línea 400 de dsp.sb");
sb_lineNames.set(2000401, "línea 401 de dsp.sb");
sb_lineNames.set(2000402, "línea 402 de dsp.sb");
sb_lineNames.set(2000403, "línea 403 de dsp.sb");
sb_lineNames.set(2000408, "línea 408 de dsp.sb");
sb_lineNames.set(2000409, "línea 409 de dsp.sb");
sb_lineNames.set(2000410, "línea 410 de dsp.sb");
sb_lineNames.set(2000411, "línea 411 de dsp.sb");
sb_lineNames.set(2000412, "línea 412 de dsp.sb");
sb_lineNames.set(2000414, "línea 414 de dsp.sb");
sb_lineNames.set(2000418, "línea 418 de dsp.sb");
sb_lineNames.set(2000419, "línea 419 de dsp.sb");
sb_lineNames.set(2000420, "línea 420 de dsp.sb");
sb_lineNames.set(2000421, "línea 421 de dsp.sb");
sb_lineNames.set(2000422, "línea 422 de dsp.sb");
sb_lineNames.set(2000424, "línea 424 de dsp.sb");
sb_lineNames.set(2000425, "línea 425 de dsp.sb");
sb_lineNames.set(2000426, "línea 426 de dsp.sb");
sb_lineNames.set(2000427, "línea 427 de dsp.sb");
sb_lineNames.set(2000428, "línea 428 de dsp.sb");
sb_lineNames.set(2000429, "línea 429 de dsp.sb");
sb_lineNames.set(2000430, "línea 430 de dsp.sb");
sb_lineNames.set(2000431, "línea 431 de dsp.sb");
sb_lineNames.set(2000432, "línea 432 de dsp.sb");
sb_lineNames.set(2000433, "línea 433 de dsp.sb");
sb_lineNames.set(2000434, "línea 434 de dsp.sb");
sb_lineNames.set(2000435, "línea 435 de dsp.sb");
sb_lineNames.set(2000436, "línea 436 de dsp.sb");
sb_lineNames.set(2000437, "línea 437 de dsp.sb");
sb_lineNames.set(2000438, "línea 438 de dsp.sb");
sb_lineNames.set(2000440, "línea 440 de dsp.sb");
sb_lineNames.set(2000442, "línea 442 de dsp.sb");
sb_lineNames.set(2000446, "línea 446 de dsp.sb");
sb_lineNames.set(2000448, "línea 448 de dsp.sb");
sb_lineNames.set(2000449, "línea 449 de dsp.sb");
sb_lineNames.set(2000450, "línea 450 de dsp.sb");
sb_lineNames.set(2000451, "línea 451 de dsp.sb");
sb_lineNames.set(2000453, "línea 453 de dsp.sb");
sb_lineNames.set(2000457, "línea 457 de dsp.sb");
sb_lineNames.set(2000458, "línea 458 de dsp.sb");
sb_lineNames.set(2000459, "línea 459 de dsp.sb");
sb_lineNames.set(2000460, "línea 460 de dsp.sb");
sb_lineNames.set(2000461, "línea 461 de dsp.sb");
sb_lineNames.set(2000462, "línea 462 de dsp.sb");
sb_lineNames.set(2000463, "línea 463 de dsp.sb");
sb_lineNames.set(2000464, "línea 464 de dsp.sb");
sb_lineNames.set(2000465, "línea 465 de dsp.sb");
sb_lineNames.set(2000466, "línea 466 de dsp.sb");
sb_lineNames.set(2000467, "línea 467 de dsp.sb");
sb_lineNames.set(2000468, "línea 468 de dsp.sb");
sb_lineNames.set(2000469, "línea 469 de dsp.sb");
sb_lineNames.set(2000470, "línea 470 de dsp.sb");
sb_lineNames.set(2000471, "línea 471 de dsp.sb");
sb_lineNames.set(2000473, "línea 473 de dsp.sb");
sb_lineNames.set(2000474, "línea 474 de dsp.sb");
sb_lineNames.set(2000478, "línea 478 de dsp.sb");
sb_lineNames.set(2000479, "línea 479 de dsp.sb");
sb_lineNames.set(2000480, "línea 480 de dsp.sb");
sb_lineNames.set(2000481, "línea 481 de dsp.sb");
sb_lineNames.set(2000482, "línea 482 de dsp.sb");
sb_lineNames.set(2000483, "línea 483 de dsp.sb");
sb_lineNames.set(2000484, "línea 484 de dsp.sb");
sb_lineNames.set(2000485, "línea 485 de dsp.sb");
sb_lineNames.set(2000486, "línea 486 de dsp.sb");
sb_lineNames.set(2000487, "línea 487 de dsp.sb");
sb_lineNames.set(2000488, "línea 488 de dsp.sb");
sb_lineNames.set(2000489, "línea 489 de dsp.sb");
sb_lineNames.set(2000491, "línea 491 de dsp.sb");
sb_lineNames.set(2000492, "línea 492 de dsp.sb");
sb_lineNames.set(2000493, "línea 493 de dsp.sb");
sb_lineNames.set(2000494, "línea 494 de dsp.sb");
sb_lineNames.set(2000496, "línea 496 de dsp.sb");
sb_lineNames.set(2000497, "línea 497 de dsp.sb");
sb_lineNames.set(2000498, "línea 498 de dsp.sb");
sb_lineNames.set(2000499, "línea 499 de dsp.sb");
sb_lineNames.set(2000500, "línea 500 de dsp.sb");
sb_lineNames.set(2000501, "línea 501 de dsp.sb");
sb_lineNames.set(2000503, "línea 503 de dsp.sb");
sb_lineNames.set(2000504, "línea 504 de dsp.sb");
sb_lineNames.set(2000507, "línea 507 de dsp.sb");
sb_lineNames.set(2000508, "línea 508 de dsp.sb");
sb_lineNames.set(2000509, "línea 509 de dsp.sb");
sb_lineNames.set(2000510, "línea 510 de dsp.sb");
sb_lineNames.set(2000511, "línea 511 de dsp.sb");
sb_lineNames.set(2000514, "línea 514 de dsp.sb");
sb_lineNames.set(2000515, "línea 515 de dsp.sb");
sb_lineNames.set(2000516, "línea 516 de dsp.sb");
sb_lineNames.set(2000517, "línea 517 de dsp.sb");
sb_lineNames.set(2000519, "línea 519 de dsp.sb");
sb_lineNames.set(2000520, "línea 520 de dsp.sb");
sb_lineNames.set(2000521, "línea 521 de dsp.sb");
sb_lineNames.set(2000522, "línea 522 de dsp.sb");
sb_lineNames.set(2000527, "línea 527 de dsp.sb");
sb_lineNames.set(2000528, "línea 528 de dsp.sb");
sb_lineNames.set(2000529, "línea 529 de dsp.sb");
sb_lineNames.set(2000530, "línea 530 de dsp.sb");
sb_lineNames.set(2000531, "línea 531 de dsp.sb");
sb_lineNames.set(2000532, "línea 532 de dsp.sb");
sb_lineNames.set(2000533, "línea 533 de dsp.sb");
sb_lineNames.set(2000534, "línea 534 de dsp.sb");
sb_lineNames.set(2000535, "línea 535 de dsp.sb");
sb_lineNames.set(2000536, "línea 536 de dsp.sb");
sb_lineNames.set(2000537, "línea 537 de dsp.sb");
sb_lineNames.set(2000538, "línea 538 de dsp.sb");
sb_lineNames.set(2000539, "línea 539 de dsp.sb");
sb_lineNames.set(2000540, "línea 540 de dsp.sb");
sb_lineNames.set(2000541, "línea 541 de dsp.sb");
sb_lineNames.set(2000542, "línea 542 de dsp.sb");
sb_lineNames.set(2000544, "línea 544 de dsp.sb");
sb_lineNames.set(2000545, "línea 545 de dsp.sb");
sb_lineNames.set(2000549, "línea 549 de dsp.sb");
sb_lineNames.set(2000550, "línea 550 de dsp.sb");
sb_lineNames.set(2000551, "línea 551 de dsp.sb");
sb_lineNames.set(2000552, "línea 552 de dsp.sb");
sb_lineNames.set(2000553, "línea 553 de dsp.sb");
sb_lineNames.set(2000554, "línea 554 de dsp.sb");
sb_lineNames.set(2000558, "línea 558 de dsp.sb");
sb_lineNames.set(2000559, "línea 559 de dsp.sb");
sb_lineNames.set(2000560, "línea 560 de dsp.sb");
sb_lineNames.set(2000561, "línea 561 de dsp.sb");
sb_lineNames.set(2000562, "línea 562 de dsp.sb");
sb_lineNames.set(2000563, "línea 563 de dsp.sb");
sb_lineNames.set(2000564, "línea 564 de dsp.sb");
sb_lineNames.set(2000565, "línea 565 de dsp.sb");
sb_lineNames.set(2000566, "línea 566 de dsp.sb");
sb_lineNames.set(2000567, "línea 567 de dsp.sb");
sb_lineNames.set(2000568, "línea 568 de dsp.sb");
sb_lineNames.set(2000569, "línea 569 de dsp.sb");
sb_lineNames.set(2000570, "línea 570 de dsp.sb");
sb_lineNames.set(2000571, "línea 571 de dsp.sb");
sb_lineNames.set(2000572, "línea 572 de dsp.sb");
sb_lineNames.set(2000573, "línea 573 de dsp.sb");
sb_lineNames.set(2000574, "línea 574 de dsp.sb");
sb_lineNames.set(2000575, "línea 575 de dsp.sb");
sb_lineNames.set(2000576, "línea 576 de dsp.sb");
sb_lineNames.set(2000577, "línea 577 de dsp.sb");
sb_lineNames.set(2000579, "línea 579 de dsp.sb");
sb_lineNames.set(2000580, "línea 580 de dsp.sb");
sb_lineNames.set(2000581, "línea 581 de dsp.sb");
sb_lineNames.set(2000582, "línea 582 de dsp.sb");
sb_lineNames.set(2000583, "línea 583 de dsp.sb");
sb_lineNames.set(2000584, "línea 584 de dsp.sb");
sb_lineNames.set(2000585, "línea 585 de dsp.sb");
sb_lineNames.set(2000586, "línea 586 de dsp.sb");
sb_lineNames.set(2000587, "línea 587 de dsp.sb");
sb_lineNames.set(2000588, "línea 588 de dsp.sb");
sb_lineNames.set(2000590, "línea 590 de dsp.sb");
sb_lineNames.set(2000591, "línea 591 de dsp.sb");
sb_lineNames.set(2000593, "línea 593 de dsp.sb");
sb_lineNames.set(2000598, "línea 598 de dsp.sb");
sb_lineNames.set(2000599, "línea 599 de dsp.sb");
sb_lineNames.set(2000600, "línea 600 de dsp.sb");
sb_lineNames.set(2000601, "línea 601 de dsp.sb");
sb_lineNames.set(2000602, "línea 602 de dsp.sb");
sb_lineNames.set(2000603, "línea 603 de dsp.sb");
sb_lineNames.set(2000604, "línea 604 de dsp.sb");
sb_lineNames.set(2000605, "línea 605 de dsp.sb");
sb_lineNames.set(2000607, "línea 607 de dsp.sb");
sb_lineNames.set(2000608, "línea 608 de dsp.sb");
sb_lineNames.set(2000609, "línea 609 de dsp.sb");
sb_lineNames.set(2000610, "línea 610 de dsp.sb");
sb_lineNames.set(2000611, "línea 611 de dsp.sb");
sb_lineNames.set(2000612, "línea 612 de dsp.sb");
sb_lineNames.set(2000617, "línea 617 de dsp.sb");
sb_lineNames.set(2000618, "línea 618 de dsp.sb");
sb_lineNames.set(2000619, "línea 619 de dsp.sb");
sb_lineNames.set(2000620, "línea 620 de dsp.sb");
sb_lineNames.set(2000621, "línea 621 de dsp.sb");
sb_lineNames.set(2000628, "línea 628 de dsp.sb");
sb_lineNames.set(2000629, "línea 629 de dsp.sb");
sb_lineNames.set(2000630, "línea 630 de dsp.sb");
sb_lineNames.set(2000633, "línea 633 de dsp.sb");
sb_lineNames.set(2000634, "línea 634 de dsp.sb");
sb_lineNames.set(2000635, "línea 635 de dsp.sb");
sb_lineNames.set(2000636, "línea 636 de dsp.sb");
sb_lineNames.set(2000637, "línea 637 de dsp.sb");
sb_lineNames.set(2000638, "línea 638 de dsp.sb");
sb_lineNames.set(2000639, "línea 639 de dsp.sb");
sb_lineNames.set(2000640, "línea 640 de dsp.sb");
sb_lineNames.set(2000641, "línea 641 de dsp.sb");
sb_lineNames.set(2000644, "línea 644 de dsp.sb");
sb_lineNames.set(2000647, "línea 647 de dsp.sb");
sb_lineNames.set(2000648, "línea 648 de dsp.sb");
sb_lineNames.set(2000649, "línea 649 de dsp.sb");
sb_lineNames.set(2000650, "línea 650 de dsp.sb");
sb_lineNames.set(2000651, "línea 651 de dsp.sb");
sb_lineNames.set(2000655, "línea 655 de dsp.sb");
sb_lineNames.set(2000656, "línea 656 de dsp.sb");
sb_lineNames.set(2000657, "línea 657 de dsp.sb");
sb_lineNames.set(2000658, "línea 658 de dsp.sb");
sb_lineNames.set(2000661, "línea 661 de dsp.sb");
sb_lineNames.set(2000662, "línea 662 de dsp.sb");
sb_lineNames.set(2000663, "línea 663 de dsp.sb");
sb_lineNames.set(2000664, "línea 664 de dsp.sb");
sb_lineNames.set(2000665, "línea 665 de dsp.sb");
sb_lineNames.set(2000666, "línea 666 de dsp.sb");
sb_lineNames.set(2000667, "línea 667 de dsp.sb");
sb_lineNames.set(2000668, "línea 668 de dsp.sb");
sb_lineNames.set(2000669, "línea 669 de dsp.sb");
sb_lineNames.set(2000674, "línea 674 de dsp.sb");
sb_lineNames.set(2000675, "línea 675 de dsp.sb");
sb_lineNames.set(2000680, "línea 680 de dsp.sb");
sb_lineNames.set(2000681, "línea 681 de dsp.sb");
sb_lineNames.set(2000682, "línea 682 de dsp.sb");
sb_lineNames.set(2000687, "línea 687 de dsp.sb");
sb_lineNames.set(2000689, "línea 689 de dsp.sb");
sb_lineNames.set(2000690, "línea 690 de dsp.sb");
sb_lineNames.set(2000691, "línea 691 de dsp.sb");
sb_lineNames.set(2000692, "línea 692 de dsp.sb");
sb_lineNames.set(2000693, "línea 693 de dsp.sb");
sb_lineNames.set(2000694, "línea 694 de dsp.sb");
sb_lineNames.set(2000695, "línea 695 de dsp.sb");
sb_lineNames.set(2000697, "línea 697 de dsp.sb");
sb_lineNames.set(2000701, "línea 701 de dsp.sb");
sb_lineNames.set(2000702, "línea 702 de dsp.sb");
sb_lineNames.set(2000703, "línea 703 de dsp.sb");
sb_lineNames.set(2000707, "línea 707 de dsp.sb");
sb_lineNames.set(2000708, "línea 708 de dsp.sb");
sb_lineNames.set(2000709, "línea 709 de dsp.sb");
sb_lineNames.set(2000710, "línea 710 de dsp.sb");
sb_lineNames.set(2000712, "línea 712 de dsp.sb");
sb_lineNames.set(2000713, "línea 713 de dsp.sb");
sb_lineNames.set(2000714, "línea 714 de dsp.sb");
sb_lineNames.set(2000716, "línea 716 de dsp.sb");
sb_lineNames.set(2000717, "línea 717 de dsp.sb");
sb_lineNames.set(2000718, "línea 718 de dsp.sb");
sb_lineNames.set(2000719, "línea 719 de dsp.sb");
sb_lineNames.set(2000721, "línea 721 de dsp.sb");
sb_lineNames.set(2000722, "línea 722 de dsp.sb");
sb_lineNames.set(2000724, "línea 724 de dsp.sb");
sb_lineNames.set(2000726, "línea 726 de dsp.sb");
sb_lineNames.set(2000727, "línea 727 de dsp.sb");
sb_lineNames.set(2000728, "línea 728 de dsp.sb");
sb_lineNames.set(2000730, "línea 730 de dsp.sb");
sb_lineNames.set(2000731, "línea 731 de dsp.sb");
sb_lineNames.set(2000734, "línea 734 de dsp.sb");
sb_lineNames.set(2000735, "línea 735 de dsp.sb");
sb_lineNames.set(2000736, "línea 736 de dsp.sb");
sb_lineNames.set(2000737, "línea 737 de dsp.sb");
sb_lineNames.set(2000738, "línea 738 de dsp.sb");
sb_lineNames.set(2000739, "línea 739 de dsp.sb");
sb_lineNames.set(2000740, "línea 740 de dsp.sb");
sb_lineNames.set(2000741, "línea 741 de dsp.sb");
sb_lineNames.set(2000742, "línea 742 de dsp.sb");
sb_lineNames.set(2000746, "línea 746 de dsp.sb");
sb_lineNames.set(2000747, "línea 747 de dsp.sb");
sb_lineNames.set(2000748, "línea 748 de dsp.sb");
sb_lineNames.set(2000749, "línea 749 de dsp.sb");
sb_lineNames.set(2000750, "línea 750 de dsp.sb");
sb_lineNames.set(2000751, "línea 751 de dsp.sb");
sb_lineNames.set(2000752, "línea 752 de dsp.sb");
sb_lineNames.set(2000753, "línea 753 de dsp.sb");
sb_lineNames.set(2000754, "línea 754 de dsp.sb");
sb_lineNames.set(2000758, "línea 758 de dsp.sb");
sb_lineNames.set(2000759, "línea 759 de dsp.sb");
sb_lineNames.set(2000764, "línea 764 de dsp.sb");
sb_lineNames.set(2000765, "línea 765 de dsp.sb");
sb_lineNames.set(2000766, "línea 766 de dsp.sb");
sb_lineNames.set(2000767, "línea 767 de dsp.sb");
sb_lineNames.set(2000770, "línea 770 de dsp.sb");
sb_lineNames.set(2000771, "línea 771 de dsp.sb");
sb_lineNames.set(2000772, "línea 772 de dsp.sb");
sb_lineNames.set(2000773, "línea 773 de dsp.sb");
sb_lineNames.set(2000774, "línea 774 de dsp.sb");
sb_lineNames.set(2000775, "línea 775 de dsp.sb");
sb_lineNames.set(2000776, "línea 776 de dsp.sb");
sb_lineNames.set(2000777, "línea 777 de dsp.sb");
sb_lineNames.set(2000778, "línea 778 de dsp.sb");
sb_lineNames.set(2000780, "línea 780 de dsp.sb");
sb_lineNames.set(2000781, "línea 781 de dsp.sb");
sb_lineNames.set(2000782, "línea 782 de dsp.sb");
sb_lineNames.set(2000784, "línea 784 de dsp.sb");
sb_lineNames.set(2000787, "línea 787 de dsp.sb");
sb_lineNames.set(2000792, "línea 792 de dsp.sb");
sb_lineNames.set(2000793, "línea 793 de dsp.sb");
sb_lineNames.set(2000794, "línea 794 de dsp.sb");
sb_lineNames.set(2000795, "línea 795 de dsp.sb");
sb_lineNames.set(2000796, "línea 796 de dsp.sb");
sb_lineNames.set(2000798, "línea 798 de dsp.sb");
sb_lineNames.set(2000799, "línea 799 de dsp.sb");
sb_lineNames.set(2000800, "línea 800 de dsp.sb");
sb_lineNames.set(2000801, "línea 801 de dsp.sb");
sb_lineNames.set(2000802, "línea 802 de dsp.sb");
sb_lineNames.set(2000803, "línea 803 de dsp.sb");
sb_lineNames.set(2000804, "línea 804 de dsp.sb");
sb_lineNames.set(2000807, "línea 807 de dsp.sb");
sb_lineNames.set(2000808, "línea 808 de dsp.sb");
sb_lineNames.set(2000809, "línea 809 de dsp.sb");
sb_lineNames.set(2000810, "línea 810 de dsp.sb");
sb_lineNames.set(2000811, "línea 811 de dsp.sb");
sb_lineNames.set(2000812, "línea 812 de dsp.sb");
sb_lineNames.set(2000813, "línea 813 de dsp.sb");
sb_lineNames.set(2000814, "línea 814 de dsp.sb");
sb_lineNames.set(2000815, "línea 815 de dsp.sb");
sb_lineNames.set(2000816, "línea 816 de dsp.sb");
sb_lineNames.set(2000818, "línea 818 de dsp.sb");
sb_lineNames.set(2000819, "línea 819 de dsp.sb");
sb_lineNames.set(2000820, "línea 820 de dsp.sb");
sb_lineNames.set(2000821, "línea 821 de dsp.sb");
sb_lineNames.set(2000822, "línea 822 de dsp.sb");
sb_lineNames.set(2000823, "línea 823 de dsp.sb");
sb_lineNames.set(2000824, "línea 824 de dsp.sb");
sb_lineNames.set(2000825, "línea 825 de dsp.sb");
sb_lineNames.set(2000826, "línea 826 de dsp.sb");
sb_lineNames.set(2000827, "línea 827 de dsp.sb");
sb_lineNames.set(2000828, "línea 828 de dsp.sb");
sb_lineNames.set(2000830, "línea 830 de dsp.sb");
sb_lineNames.set(2000832, "línea 832 de dsp.sb");
sb_lineNames.set(2000834, "línea 834 de dsp.sb");
sb_lineNames.set(2000835, "línea 835 de dsp.sb");
sb_lineNames.set(2000836, "línea 836 de dsp.sb");
sb_lineNames.set(3000005, "línea 5 de app.sb");
sb_lineNames.set(3000006, "línea 6 de app.sb");
sb_lineNames.set(3000007, "línea 7 de app.sb");
sb_lineNames.set(3000008, "línea 8 de app.sb");
sb_lineNames.set(3000009, "línea 9 de app.sb");
sb_lineNames.set(3000010, "línea 10 de app.sb");
sb_lineNames.set(3000011, "línea 11 de app.sb");
sb_lineNames.set(3000012, "línea 12 de app.sb");
sb_lineNames.set(3000013, "línea 13 de app.sb");
sb_lineNames.set(3000015, "línea 15 de app.sb");
sb_lineNames.set(3000016, "línea 16 de app.sb");
sb_lineNames.set(3000017, "línea 17 de app.sb");
sb_lineNames.set(3000020, "línea 20 de app.sb");
sb_lineNames.set(3000021, "línea 21 de app.sb");
sb_lineNames.set(3000022, "línea 22 de app.sb");
sb_lineNames.set(3000025, "línea 25 de app.sb");
sb_lineNames.set(3000029, "línea 29 de app.sb");
sb_lineNames.set(3000030, "línea 30 de app.sb");
sb_lineNames.set(3000031, "línea 31 de app.sb");
sb_lineNames.set(3000034, "línea 34 de app.sb");
sb_lineNames.set(3000037, "línea 37 de app.sb");
sb_lineNames.set(3000038, "línea 38 de app.sb");
sb_lineNames.set(3000039, "línea 39 de app.sb");
sb_lineNames.set(3000044, "línea 44 de app.sb");
sb_lineNames.set(3000045, "línea 45 de app.sb");
sb_lineNames.set(3000046, "línea 46 de app.sb");
sb_lineNames.set(3000047, "línea 47 de app.sb");
sb_lineNames.set(3000049, "línea 49 de app.sb");
sb_lineNames.set(3000054, "línea 54 de app.sb");
sb_lineNames.set(3000055, "línea 55 de app.sb");
sb_lineNames.set(3000056, "línea 56 de app.sb");
sb_lineNames.set(3000058, "línea 58 de app.sb");
sb_lineNames.set(3000060, "línea 60 de app.sb");
sb_lineNames.set(3000061, "línea 61 de app.sb");
sb_lineNames.set(3000063, "línea 63 de app.sb");
sb_lineNames.set(3000064, "línea 64 de app.sb");
sb_lineNames.set(3000065, "línea 65 de app.sb");
sb_lineNames.set(3000067, "línea 67 de app.sb");
sb_lineNames.set(3000068, "línea 68 de app.sb");
sb_lineNames.set(3000069, "línea 69 de app.sb");
sb_lineNames.set(3000070, "línea 70 de app.sb");
sb_lineNames.set(3000071, "línea 71 de app.sb");
sb_lineNames.set(3000073, "línea 73 de app.sb");
sb_lineNames.set(3000074, "línea 74 de app.sb");
sb_lineNames.set(3000075, "línea 75 de app.sb");
sb_lineNames.set(3000077, "línea 77 de app.sb");
sb_lineNames.set(3000079, "línea 79 de app.sb");
sb_lineNames.set(3000080, "línea 80 de app.sb");
sb_lineNames.set(3000081, "línea 81 de app.sb");
sb_lineNames.set(3000083, "línea 83 de app.sb");
sb_lineNames.set(3000085, "línea 85 de app.sb");
sb_lineNames.set(3000086, "línea 86 de app.sb");
sb_lineNames.set(3000087, "línea 87 de app.sb");
sb_lineNames.set(3000088, "línea 88 de app.sb");
sb_lineNames.set(3000089, "línea 89 de app.sb");
sb_lineNames.set(3000094, "línea 94 de app.sb");
sb_lineNames.set(3000095, "línea 95 de app.sb");
sb_lineNames.set(3000096, "línea 96 de app.sb");
sb_lineNames.set(3000097, "línea 97 de app.sb");
sb_lineNames.set(3000101, "línea 101 de app.sb");
sb_lineNames.set(3000102, "línea 102 de app.sb");
sb_lineNames.set(3000107, "línea 107 de app.sb");
sb_lineNames.set(3000108, "línea 108 de app.sb");
sb_lineNames.set(3000109, "línea 109 de app.sb");
sb_lineNames.set(3000110, "línea 110 de app.sb");
sb_lineNames.set(3000111, "línea 111 de app.sb");
sb_lineNames.set(3000112, "línea 112 de app.sb");
sb_lineNames.set(3000113, "línea 113 de app.sb");
sb_lineNames.set(3000114, "línea 114 de app.sb");
sb_lineNames.set(3000115, "línea 115 de app.sb");
sb_lineNames.set(3000116, "línea 116 de app.sb");
sb_lineNames.set(3000117, "línea 117 de app.sb");
sb_lineNames.set(3000118, "línea 118 de app.sb");
sb_lineNames.set(3000119, "línea 119 de app.sb");
sb_lineNames.set(3000120, "línea 120 de app.sb");
sb_lineNames.set(3000121, "línea 121 de app.sb");
sb_lineNames.set(3000122, "línea 122 de app.sb");
sb_lineNames.set(3000123, "línea 123 de app.sb");
sb_lineNames.set(3000124, "línea 124 de app.sb");
sb_lineNames.set(3000125, "línea 125 de app.sb");
sb_lineNames.set(3000126, "línea 126 de app.sb");
sb_lineNames.set(3000127, "línea 127 de app.sb");
sb_lineNames.set(3000128, "línea 128 de app.sb");
sb_lineNames.set(3000129, "línea 129 de app.sb");
sb_lineNames.set(3000130, "línea 130 de app.sb");
sb_lineNames.set(3000131, "línea 131 de app.sb");
sb_lineNames.set(3000132, "línea 132 de app.sb");
sb_lineNames.set(3000133, "línea 133 de app.sb");
sb_lineNames.set(3000134, "línea 134 de app.sb");
sb_lineNames.set(3000135, "línea 135 de app.sb");
sb_lineNames.set(3000136, "línea 136 de app.sb");
sb_lineNames.set(3000137, "línea 137 de app.sb");
sb_lineNames.set(3000138, "línea 138 de app.sb");
sb_lineNames.set(3000139, "línea 139 de app.sb");
sb_lineNames.set(3000140, "línea 140 de app.sb");
sb_lineNames.set(3000141, "línea 141 de app.sb");
sb_lineNames.set(3000142, "línea 142 de app.sb");
sb_lineNames.set(3000143, "línea 143 de app.sb");
sb_lineNames.set(3000144, "línea 144 de app.sb");
sb_lineNames.set(3000145, "línea 145 de app.sb");
sb_lineNames.set(3000146, "línea 146 de app.sb");
sb_lineNames.set(3000147, "línea 147 de app.sb");
sb_lineNames.set(3000148, "línea 148 de app.sb");
sb_lineNames.set(3000149, "línea 149 de app.sb");
sb_lineNames.set(3000155, "línea 155 de app.sb");
sb_lineNames.set(3000156, "línea 156 de app.sb");
sb_lineNames.set(3000158, "línea 158 de app.sb");
sb_lineNames.set(3000159, "línea 159 de app.sb");
sb_lineNames.set(3000160, "línea 160 de app.sb");
sb_lineNames.set(3000161, "línea 161 de app.sb");
sb_lineNames.set(3000162, "línea 162 de app.sb");
sb_lineNames.set(3000163, "línea 163 de app.sb");
sb_lineNames.set(3000165, "línea 165 de app.sb");
sb_lineNames.set(3000167, "línea 167 de app.sb");
sb_lineNames.set(3000168, "línea 168 de app.sb");
sb_lineNames.set(3000169, "línea 169 de app.sb");
sb_lineNames.set(3000170, "línea 170 de app.sb");
sb_lineNames.set(3000171, "línea 171 de app.sb");
sb_lineNames.set(3000172, "línea 172 de app.sb");
sb_lineNames.set(3000173, "línea 173 de app.sb");
sb_lineNames.set(3000174, "línea 174 de app.sb");
const sb_ov2000077 = sb_ovfl(2000077);
const sb_ov2000182 = sb_ovfl(2000182);
const sb_ov2000188 = sb_ovfl(2000188);
const sb_ov2000191 = sb_ovfl(2000191);
const sb_ov2000193 = sb_ovfl(2000193);
const sb_ov2000220 = sb_ovfl(2000220);
const sb_ov2000229 = sb_ovfl(2000229);
const sb_ov2000230 = sb_ovfl(2000230);
const sb_ov2000231 = sb_ovfl(2000231);
const sb_ov2000238 = sb_ovfl(2000238);
const sb_ov2000247 = sb_ovfl(2000247);
const sb_ov2000248 = sb_ovfl(2000248);
const sb_ov2000249 = sb_ovfl(2000249);
const sb_ov2000263 = sb_ovfl(2000263);
const sb_ov2000408 = sb_ovfl(2000408);
const sb_ov2000412 = sb_ovfl(2000412);
const sb_ov2000419 = sb_ovfl(2000419);
const sb_ov2000440 = sb_ovfl(2000440);
const sb_ov2000449 = sb_ovfl(2000449);
const sb_ov2000450 = sb_ovfl(2000450);
const sb_ov2000500 = sb_ovfl(2000500);
const sb_ov2000501 = sb_ovfl(2000501);
const sb_ov2000569 = sb_ovfl(2000569);
const sb_ov2000577 = sb_ovfl(2000577);
const sb_ov2000593 = sb_ovfl(2000593);
const sb_ov2000601 = sb_ovfl(2000601);
const sb_ov2000629 = sb_ovfl(2000629);
const sb_ov2000669 = sb_ovfl(2000669);
const sb_ov2000689 = sb_ovfl(2000689);
const sb_ov2000742 = sb_ovfl(2000742);
const sb_ov2000746 = sb_ovfl(2000746);
const sb_ov2000774 = sb_ovfl(2000774);
const sb_ov2000799 = sb_ovfl(2000799);
const sb_ov2000800 = sb_ovfl(2000800);
const sb_ov2000818 = sb_ovfl(2000818);
const sb_ov2000819 = sb_ovfl(2000819);
const sb_ov2000830 = sb_ovfl(2000830);
const sb_ov2000832 = sb_ovfl(2000832);
const sb_ov3000060 = sb_ovfl(3000060);
const sb_ov3000161 = sb_ovfl(3000161);
sb_args = [];
sb_run(() => { sb_top(); });
