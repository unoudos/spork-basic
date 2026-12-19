// Generado por `spk kt`. No lo edites a mano. El runtime está en SbRuntime.kt.
import kotlin.math.*

// ---- programa ----
var math__PI: Double = 0.0
var math__TAU: Double = 0.0
var math__E: Double = 0.0
var sdr__fft_rev: MutableList<Long> = SbLA()
var sdr__fft_cos: MutableList<Double> = SbDA()
var sdr__fft_sin: MutableList<Double> = SbDA()
var sdr__fft_n: Long = 0L
fun sdr__zeros(n: Long): MutableList<Double> {
    sb_line = 2000026
    if ((n < 0L)) {
        sb_line = 2000026
        nat_err_fail("sdr.zeros: n negativo")
    }
    sb_line = 2000027
    var a: MutableList<Double> = SbDA()
    for (i in (0L) until (n)) {
        sb_line = 2000028
        sb_app(a, 0.0)
    }
    sb_line = 2000029
    return a
    throw SbError("la función no devuelve ningún valor")
}
fun sdr__u8_to_iq(raw: MutableList<Long>, nsamples: Long, i: MutableList<Double>, q: MutableList<Double>) {
    sb_line = 2000034
    if (((((nsamples < 0L) || (sb_len(raw) < sb_mul(2L, nsamples))) || (sb_len(i) < nsamples)) || (sb_len(q) < nsamples))) {
        sb_line = 2000035
        nat_err_fail("sdr.u8_to_iq: raw necesita 2*nsamples bytes e i, q necesitan nsamples")
    }
    sb_line = 2000037
    sdr__u8_to_iq_k(raw, nsamples, i, q)
}
fun sdr__u8_to_iq_k(raw: MutableList<Long>, nsamples: Long, i: MutableList<Double>, q: MutableList<Double>) {
    for (k in (0L) until (nsamples)) {
        sb_line = 2000043
        sb_set(i, k, sb_div(sb_sub(sb_float(sb_idx(raw, sb_mul(2L, k))), 127.5), 127.5))
        sb_line = 2000044
        sb_set(q, k, sb_div(sb_sub(sb_float(sb_idx(raw, sb_add(sb_mul(2L, k), 1L))), 127.5), 127.5))
    }
}
fun sdr__blackman(n: Long): MutableList<Double> {
    sb_line = 2000063
    var w: MutableList<Double> = SbDA()
    for (k in (0L) until (n)) {
        sb_line = 2000065
        var a: Double = sb_div(sb_mul(sb_mul(2.0, math__PI), sb_float(k)), sb_float(sb_sub(n, 1L)))
        sb_line = 2000066
        sb_app(w, sb_add(sb_sub(0.42, sb_mul(0.5, nat_math_cos(sb_n(a)))), sb_mul(0.08, nat_math_cos(sb_n(sb_mul(2.0, a))))))
    }
    sb_line = 2000068
    return w
    throw SbError("la función no devuelve ningún valor")
}
fun sdr__lowpass_taps(ntaps: Long, cutoff: Double): MutableList<Double> {
    sb_line = 2000087
    if ((ntaps < 3L)) {
        sb_line = 2000087
        nat_err_fail("sdr.lowpass_taps: hacen falta al menos 3 taps")
    }
    sb_line = 2000088
    if (((cutoff <= 0.0) || (cutoff >= 0.5))) {
        sb_line = 2000088
        nat_err_fail("sdr.lowpass_taps: cutoff debe estar entre 0 y 0.5")
    }
    sb_line = 2000089
    var w: MutableList<Double> = sdr__blackman(ntaps)
    sb_line = 2000090
    var h: MutableList<Double> = SbDA()
    sb_line = 2000091
    var m: Double = sb_div(sb_float(sb_sub(ntaps, 1L)), 2.0)
    sb_line = 2000092
    var s: Double = 0.0
    for (k in (0L) until (ntaps)) {
        sb_line = 2000094
        var x: Double = sb_sub(sb_float(k), m)
        sb_line = 2000095
        var v: Double = sb_mul(2.0, cutoff)
        sb_line = 2000096
        if ((x != 0.0)) {
            sb_line = 2000096
            v = sb_div(nat_math_sin(sb_n(sb_mul(sb_mul(sb_mul(2.0, math__PI), cutoff), x))), sb_mul(math__PI, x))
        }
        sb_line = 2000097
        v = sb_mul(v, sb_idx(w, k))
        sb_line = 2000098
        sb_app(h, v)
        sb_line = 2000099
        s = sb_add(s, v)
    }
    for (k in (0L) until (ntaps)) {
        sb_line = 2000101
        sb_set(h, k, sb_div(sb_idx(h, k), s))
    }
    sb_line = 2000102
    return h
    throw SbError("la función no devuelve ningún valor")
}
fun sdr__ssb_taps(ntaps: Long, f_lo: Double, f_hi: Double, usb: Boolean, hi: MutableList<Double>, hq: MutableList<Double>) {
    sb_line = 2000109
    if ((((ntaps < 3L) || (sb_len(hi) < ntaps)) || (sb_len(hq) < ntaps))) {
        sb_line = 2000109
        nat_err_fail("sdr.ssb_taps: ntaps >= 3 y hi, hq con ntaps elementos")
    }
    sb_line = 2000110
    if ((((f_lo < 0.0) || (f_hi <= f_lo)) || (f_hi > 0.5))) {
        sb_line = 2000110
        nat_err_fail("sdr.ssb_taps: 0 <= f_lo < f_hi <= 0.5")
    }
    sb_line = 2000111
    var proto: MutableList<Double> = sdr__lowpass_taps(ntaps, sb_div(sb_sub(f_hi, f_lo), 2.0))
    sb_line = 2000112
    var fc: Double = sb_div(sb_add(f_lo, f_hi), 2.0)
    sb_line = 2000113
    if ((!usb)) {
        sb_line = 2000113
        fc = sb_sub(0.0, fc)
    }
    sb_line = 2000114
    var m: Double = sb_div(sb_float(sb_sub(ntaps, 1L)), 2.0)
    for (k in (0L) until (ntaps)) {
        sb_line = 2000116
        var a: Double = sb_mul(sb_mul(sb_mul(2.0, math__PI), fc), sb_sub(sb_float(k), m))
        sb_line = 2000117
        sb_set(hi, k, sb_mul(sb_idx(proto, k), nat_math_cos(sb_n(a))))
        sb_line = 2000118
        sb_set(hq, k, sb_mul(sb_idx(proto, k), nat_math_sin(sb_n(a))))
    }
}
fun sdr__fir_state(ntaps: Long): MutableList<Double> {
    sb_line = 2000127
    if ((ntaps < 1L)) {
        sb_line = 2000127
        nat_err_fail("sdr.fir_state: ntaps debe ser >= 1")
    }
    sb_line = 2000128
    return sdr__zeros(ntaps)
    throw SbError("la función no devuelve ningún valor")
}
fun sdr__fir_decim(taps: MutableList<Double>, st: MutableList<Double>, x: MutableList<Double>, n: Long, d: Long, out: MutableList<Double>): Long {
    sb_line = 2000135
    var nt: Long = sb_len(taps)
    sb_line = 2000136
    if ((((((nt < 1L) || (d < 1L)) || (n < 0L)) || (n > sb_len(x))) || (sb_len(st) != nt))) {
        sb_line = 2000136
        nat_err_fail("sdr.fir_decim: parámetros incorrectos (st debe salir de fir_state(len(taps)))")
    }
    sb_line = 2000137
    var next: Long = sb_int(sb_idx(st, sb_sub(nt, 1L)))
    sb_line = 2000138
    if (((n > next) && (sb_len(out) < sb_div(sb_sub(sb_add(sb_sub(n, next), d), 1L), d)))) {
        sb_line = 2000138
        nat_err_fail("sdr.fir_decim: out es demasiado corto")
    }
    sb_line = 2000139
    return sdr__fir_k(taps, st, x, n, d, out)
    throw SbError("la función no devuelve ningún valor")
}
fun sdr__fir_k(taps: MutableList<Double>, st: MutableList<Double>, x: MutableList<Double>, n: Long, d: Long, out: MutableList<Double>): Long {
    sb_line = 2000144
    var nt: Long = sb_len(taps)
    sb_line = 2000145
    var h: Long = sb_sub(nt, 1L)
    sb_line = 2000146
    var i: Long = sb_int(sb_idx(st, h))
    sb_line = 2000147
    var j: Long = 0L
    sb_line = 2000148
    while ((i < n)) {
        sb_line = 2000149
        var acc: Double = 0.0
        sb_line = 2000150
        if ((i >= h)) {
            for (k in (0L) until (nt)) {
                sb_line = 2000151
                acc = sb_add(acc, sb_mul(sb_idx(taps, k), sb_idx(x, sb_sub(i, k))))
            }
        } else {
            for (k in (0L) until (nt)) {
                sb_line = 2000154
                var idx: Long = sb_sub(i, k)
                sb_line = 2000155
                if ((idx >= 0L)) {
                    sb_line = 2000155
                    acc = sb_add(acc, sb_mul(sb_idx(taps, k), sb_idx(x, idx)))
                } else {
                    sb_line = 2000155
                    acc = sb_add(acc, sb_mul(sb_idx(taps, k), sb_idx(st, sb_add(h, idx))))
                }
            }
        }
        sb_line = 2000158
        sb_set(out, j, acc)
        sb_line = 2000159
        j = sb_add(j, 1L)
        sb_line = 2000160
        i = sb_add(i, d)
    }
    sb_line = 2000163
    if ((n >= h)) {
        for (t in (0L) until (h)) {
            sb_line = 2000164
            sb_set(st, t, sb_idx(x, sb_add(sb_sub(n, h), t)))
        }
    } else {
        for (t in (0L) until (sb_sub(h, n))) {
            sb_line = 2000166
            sb_set(st, t, sb_idx(st, sb_add(t, n)))
        }
        for (t in (0L) until (n)) {
            sb_line = 2000167
            sb_set(st, sb_add(sb_sub(h, n), t), sb_idx(x, t))
        }
    }
    sb_line = 2000169
    sb_set(st, h, sb_float(sb_sub(i, n)))
    sb_line = 2000170
    return j
    throw SbError("la función no devuelve ningún valor")
}
fun sdr__cfir_decim(hi: MutableList<Double>, hq: MutableList<Double>, sti: MutableList<Double>, stq: MutableList<Double>, xi: MutableList<Double>, xq: MutableList<Double>, n: Long, d: Long, oi: MutableList<Double>, oq: MutableList<Double>): Long {
    sb_line = 2000176
    var nt: Long = sb_len(hi)
    sb_line = 2000177
    if (((((((((nt < 1L) || (sb_len(hq) != nt)) || (d < 1L)) || (n < 0L)) || (n > sb_len(xi))) || (n > sb_len(xq))) || (sb_len(sti) != nt)) || (sb_len(stq) != nt))) {
        sb_line = 2000178
        nat_err_fail("sdr.cfir_decim: parámetros incorrectos (sti y stq deben salir de fir_state(ntaps))")
    }
    sb_line = 2000180
    var next: Long = sb_int(sb_idx(sti, sb_sub(nt, 1L)))
    sb_line = 2000181
    if ((n > next)) {
        sb_line = 2000182
        var need: Long = sb_div(sb_sub(sb_add(sb_sub(n, next), d), 1L), d)
        sb_line = 2000183
        if (((sb_len(oi) < need) || (sb_len(oq) < need))) {
            sb_line = 2000183
            nat_err_fail("sdr.cfir_decim: oi y oq son demasiado cortos")
        }
    }
    sb_line = 2000185
    return sdr__cfir_k(hi, hq, sti, stq, xi, xq, n, d, oi, oq)
    throw SbError("la función no devuelve ningún valor")
}
fun sdr__cfir_k(hi: MutableList<Double>, hq: MutableList<Double>, sti: MutableList<Double>, stq: MutableList<Double>, xi: MutableList<Double>, xq: MutableList<Double>, n: Long, d: Long, oi: MutableList<Double>, oq: MutableList<Double>): Long {
    sb_line = 2000190
    var nt: Long = sb_len(hi)
    sb_line = 2000191
    var h: Long = sb_sub(nt, 1L)
    sb_line = 2000192
    var i: Long = sb_int(sb_idx(sti, h))
    sb_line = 2000193
    var j: Long = 0L
    sb_line = 2000194
    while ((i < n)) {
        sb_line = 2000195
        var ar: Double = 0.0
        sb_line = 2000196
        var ai: Double = 0.0
        for (k in (0L) until (nt)) {
            sb_line = 2000198
            var idx: Long = sb_sub(i, k)
            sb_line = 2000199
            var a: Double = 0.0
            sb_line = 2000200
            var b: Double = 0.0
            sb_line = 2000201
            if ((idx >= 0L)) {
                sb_line = 2000202
                a = sb_idx(xi, idx)
                sb_line = 2000203
                b = sb_idx(xq, idx)
            } else {
                sb_line = 2000205
                a = sb_idx(sti, sb_add(h, idx))
                sb_line = 2000206
                b = sb_idx(stq, sb_add(h, idx))
            }
            sb_line = 2000208
            ar = sb_add(ar, sb_sub(sb_mul(sb_idx(hi, k), a), sb_mul(sb_idx(hq, k), b)))
            sb_line = 2000209
            ai = sb_add(ai, sb_add(sb_mul(sb_idx(hi, k), b), sb_mul(sb_idx(hq, k), a)))
        }
        sb_line = 2000211
        sb_set(oi, j, ar)
        sb_line = 2000212
        sb_set(oq, j, ai)
        sb_line = 2000213
        j = sb_add(j, 1L)
        sb_line = 2000214
        i = sb_add(i, d)
    }
    sb_line = 2000216
    if ((n >= h)) {
        for (t in (0L) until (h)) {
            sb_line = 2000218
            sb_set(sti, t, sb_idx(xi, sb_add(sb_sub(n, h), t)))
            sb_line = 2000219
            sb_set(stq, t, sb_idx(xq, sb_add(sb_sub(n, h), t)))
        }
    } else {
        for (t in (0L) until (sb_sub(h, n))) {
            sb_line = 2000223
            sb_set(sti, t, sb_idx(sti, sb_add(t, n)))
            sb_line = 2000224
            sb_set(stq, t, sb_idx(stq, sb_add(t, n)))
        }
        for (t in (0L) until (n)) {
            sb_line = 2000227
            sb_set(sti, sb_add(sb_sub(h, n), t), sb_idx(xi, t))
            sb_line = 2000228
            sb_set(stq, sb_add(sb_sub(h, n), t), sb_idx(xq, t))
        }
    }
    sb_line = 2000231
    sb_set(sti, h, sb_float(sb_sub(i, n)))
    sb_line = 2000232
    sb_set(stq, h, sb_float(sb_sub(i, n)))
    sb_line = 2000233
    return j
    throw SbError("la función no devuelve ningún valor")
}
fun sdr__cic_state(stages: Long): MutableList<Double> {
    sb_line = 2000238
    if ((stages < 1L)) {
        sb_line = 2000238
        nat_err_fail("sdr.cic_state: stages debe ser >= 1")
    }
    sb_line = 2000239
    return sdr__zeros(sb_add(sb_mul(2L, stages), 1L))
    throw SbError("la función no devuelve ningún valor")
}
fun sdr__cic_decim(st: MutableList<Double>, x: MutableList<Double>, n: Long, r: Long, stages: Long, out: MutableList<Double>): Long {
    sb_line = 2000246
    if ((((((r < 1L) || (stages < 1L)) || (n < 0L)) || (n > sb_len(x))) || (sb_len(st) != sb_add(sb_mul(2L, stages), 1L)))) {
        sb_line = 2000246
        nat_err_fail("sdr.cic_decim: parámetros incorrectos (st debe salir de cic_state(stages))")
    }
    sb_line = 2000247
    if ((sb_len(out) < sb_add(sb_div(n, r), 1L))) {
        sb_line = 2000247
        nat_err_fail("sdr.cic_decim: out es demasiado corto")
    }
    sb_line = 2000248
    return sdr__cic_k(st, x, n, r, stages, out)
    throw SbError("la función no devuelve ningún valor")
}
fun sdr__cic_k(st: MutableList<Double>, x: MutableList<Double>, n: Long, r: Long, stages: Long, out: MutableList<Double>): Long {
    sb_line = 2000253
    var j: Long = 0L
    sb_line = 2000254
    var cnt: Long = sb_int(sb_idx(st, sb_mul(2L, stages)))
    sb_line = 2000255
    var gain: Double = sb_div(1.0, nat_math_pow(sb_n(sb_float(r)), sb_n(sb_float(stages))))
    for (t in (0L) until (n)) {
        sb_line = 2000257
        var v: Double = sb_idx(x, t)
        for (s in (0L) until (stages)) {
            sb_line = 2000259
            sb_set(st, s, sb_add(sb_idx(st, s), v))
            sb_line = 2000260
            v = sb_idx(st, s)
        }
        sb_line = 2000262
        cnt = sb_add(cnt, 1L)
        sb_line = 2000263
        if ((cnt == r)) {
            sb_line = 2000264
            cnt = 0L
            for (s in (0L) until (stages)) {
                sb_line = 2000266
                var prev: Double = sb_idx(st, sb_add(stages, s))
                sb_line = 2000267
                sb_set(st, sb_add(stages, s), v)
                sb_line = 2000268
                v = sb_sub(v, prev)
            }
            sb_line = 2000270
            sb_set(out, j, sb_mul(v, gain))
            sb_line = 2000271
            j = sb_add(j, 1L)
        }
    }
    sb_line = 2000274
    sb_set(st, sb_mul(2L, stages), sb_float(cnt))
    sb_line = 2000275
    return j
    throw SbError("la función no devuelve ningún valor")
}
fun sdr__mix(i: MutableList<Double>, q: MutableList<Double>, n: Long, freq: Double, phase: Double): Double {
    sb_line = 2000284
    if ((((n < 0L) || (n > sb_len(i))) || (n > sb_len(q)))) {
        sb_line = 2000284
        nat_err_fail("sdr.mix: tamaños incorrectos")
    }
    sb_line = 2000285
    sdr__mix_k(i, q, n, nat_math_cos(sb_n(sb_mul(sb_mul(2.0, math__PI), phase))), nat_math_sin(sb_n(sb_mul(sb_mul(2.0, math__PI), phase))), nat_math_cos(sb_n(sb_mul(sb_mul(2.0, math__PI), freq))), nat_math_sin(sb_n(sb_mul(sb_mul(2.0, math__PI), freq))))
    sb_line = 2000286
    var ph: Double = sb_add(phase, sb_mul(freq, sb_float(n)))
    sb_line = 2000287
    return sb_sub(ph, nat_math_floor(sb_n(ph)))
    throw SbError("la función no devuelve ningún valor")
}
fun sdr__mix_k(i: MutableList<Double>, q: MutableList<Double>, n: Long, c0: Double, s0: Double, wr: Double, wi: Double) {
    sb_line = 2000292
    var cr: Double = c0
    sb_line = 2000293
    var ci: Double = s0
    for (k in (0L) until (n)) {
        sb_line = 2000295
        var a: Double = sb_idx(i, k)
        sb_line = 2000296
        var b: Double = sb_idx(q, k)
        sb_line = 2000297
        sb_set(i, k, sb_sub(sb_mul(a, cr), sb_mul(b, ci)))
        sb_line = 2000298
        sb_set(q, k, sb_add(sb_mul(a, ci), sb_mul(b, cr)))
        sb_line = 2000299
        var nr: Double = sb_sub(sb_mul(cr, wr), sb_mul(ci, wi))
        sb_line = 2000300
        ci = sb_add(sb_mul(cr, wi), sb_mul(ci, wr))
        sb_line = 2000301
        cr = nr
    }
}
fun sdr__fm_demod(i: MutableList<Double>, q: MutableList<Double>, n: Long, out: MutableList<Double>, st: MutableList<Double>) {
    sb_line = 2000310
    if ((((((n < 0L) || (n > sb_len(i))) || (n > sb_len(q))) || (n > sb_len(out))) || (sb_len(st) != 2L))) {
        sb_line = 2000310
        nat_err_fail("sdr.fm_demod: parámetros incorrectos (st = sdr.zeros(2))")
    }
    sb_line = 2000311
    sdr__fm_k(i, q, n, out, st)
}
fun sdr__fm_k(i: MutableList<Double>, q: MutableList<Double>, n: Long, out: MutableList<Double>, st: MutableList<Double>) {
    sb_line = 2000316
    var pi0: Double = sb_idx(st, 0L)
    sb_line = 2000317
    var pq0: Double = sb_idx(st, 1L)
    for (k in (0L) until (n)) {
        sb_line = 2000319
        var a: Double = sb_idx(i, k)
        sb_line = 2000320
        var b: Double = sb_idx(q, k)
        sb_line = 2000321
        sb_set(out, k, sb_div(nat_math_atan2(sb_n(sb_sub(sb_mul(b, pi0), sb_mul(a, pq0))), sb_n(sb_add(sb_mul(a, pi0), sb_mul(b, pq0)))), math__PI))
        sb_line = 2000322
        pi0 = a
        sb_line = 2000323
        pq0 = b
    }
    sb_line = 2000325
    sb_set(st, 0L, pi0)
    sb_line = 2000326
    sb_set(st, 1L, pq0)
}
fun sdr__am_demod(i: MutableList<Double>, q: MutableList<Double>, n: Long, out: MutableList<Double>) {
    sb_line = 2000331
    if (((((n < 0L) || (n > sb_len(i))) || (n > sb_len(q))) || (n > sb_len(out)))) {
        sb_line = 2000331
        nat_err_fail("sdr.am_demod: tamaños incorrectos")
    }
    sb_line = 2000332
    sdr__am_k(i, q, n, out)
}
fun sdr__am_k(i: MutableList<Double>, q: MutableList<Double>, n: Long, out: MutableList<Double>) {
    for (k in (0L) until (n)) {
        sb_line = 2000337
        sb_set(out, k, sb_sqrt(sb_add(sb_mul(sb_idx(i, k), sb_idx(i, k)), sb_mul(sb_idx(q, k), sb_idx(q, k)))))
    }
}
fun sdr__fft_init(n: Long) {
    sb_line = 2000348
    if ((n < 2L)) {
        sb_line = 2000348
        nat_err_fail("sdr.fft_init: n debe ser >= 2")
    }
    sb_line = 2000349
    var bits: Long = 0L
    sb_line = 2000350
    var t: Long = n
    sb_line = 2000351
    while ((t > 1L)) {
        sb_line = 2000352
        if ((sb_rem(t, 2L) != 0L)) {
            sb_line = 2000352
            nat_err_fail("sdr.fft_init: n debe ser potencia de 2")
        }
        sb_line = 2000353
        t = sb_div(t, 2L)
        sb_line = 2000354
        bits = sb_add(bits, 1L)
    }
    sb_line = 2000356
    var r: MutableList<Long> = SbLA()
    sb_line = 2000357
    var c: MutableList<Double> = SbDA()
    sb_line = 2000358
    var s: MutableList<Double> = SbDA()
    for (i in (0L) until (n)) {
        sb_line = 2000360
        var rv: Long = 0L
        sb_line = 2000361
        var x: Long = i
        for (b in (0L) until (bits)) {
            sb_line = 2000363
            rv = sb_add(sb_mul(rv, 2L), sb_rem(x, 2L))
            sb_line = 2000364
            x = sb_div(x, 2L)
        }
        sb_line = 2000366
        sb_app(r, rv)
        sb_line = 2000367
        sb_app(c, nat_math_cos(sb_n(sb_div(sb_mul(sb_mul(2.0, math__PI), sb_float(i)), sb_float(n)))))
        sb_line = 2000368
        sb_app(s, sb_sub(0.0, nat_math_sin(sb_n(sb_div(sb_mul(sb_mul(2.0, math__PI), sb_float(i)), sb_float(n))))))
    }
    sb_line = 2000370
    sdr__fft_rev = sb_cp(r)
    sb_line = 2000371
    sdr__fft_cos = sb_cp(c)
    sb_line = 2000372
    sdr__fft_sin = sb_cp(s)
    sb_line = 2000373
    sdr__fft_n = n
}
fun sdr__fft(re: MutableList<Double>, im: MutableList<Double>) {
    sb_line = 2000379
    if ((sdr__fft_n == 0L)) {
        sb_line = 2000379
        nat_err_fail("sdr.fft: llama antes a sdr.fft_init(n)")
    }
    sb_line = 2000380
    if (((sb_len(re) != sdr__fft_n) || (sb_len(im) != sdr__fft_n))) {
        sb_line = 2000380
        nat_err_fail("sdr.fft: re e im deben tener los n elementos de fft_init")
    }
    sb_line = 2000381
    sdr__fft_k(re, im, sdr__fft_rev, sdr__fft_cos, sdr__fft_sin, sdr__fft_n)
}
fun sdr__fft_k(re: MutableList<Double>, im: MutableList<Double>, rv: MutableList<Long>, c: MutableList<Double>, s: MutableList<Double>, n: Long) {
    for (i in (0L) until (n)) {
        sb_line = 2000387
        var j: Long = sb_idx(rv, i)
        sb_line = 2000388
        if ((j > i)) {
            sb_line = 2000389
            var tr: Double = sb_idx(re, i)
            sb_line = 2000390
            var ti: Double = sb_idx(im, i)
            sb_line = 2000391
            sb_set(re, i, sb_idx(re, j))
            sb_line = 2000392
            sb_set(im, i, sb_idx(im, j))
            sb_line = 2000393
            sb_set(re, j, tr)
            sb_line = 2000394
            sb_set(im, j, ti)
        }
    }
    sb_line = 2000397
    var sz: Long = 2L
    sb_line = 2000398
    while ((sz <= n)) {
        sb_line = 2000399
        var half: Long = sb_div(sz, 2L)
        sb_line = 2000400
        var step: Long = sb_div(n, sz)
        sb_line = 2000401
        var i: Long = 0L
        sb_line = 2000402
        while ((i < n)) {
            for (k in (0L) until (half)) {
                sb_line = 2000404
                var w: Long = sb_mul(k, step)
                sb_line = 2000405
                var a: Long = sb_add(i, k)
                sb_line = 2000406
                var b: Long = sb_add(a, half)
                sb_line = 2000407
                var tr: Double = sb_sub(sb_mul(sb_idx(re, b), sb_idx(c, w)), sb_mul(sb_idx(im, b), sb_idx(s, w)))
                sb_line = 2000408
                var ti: Double = sb_add(sb_mul(sb_idx(re, b), sb_idx(s, w)), sb_mul(sb_idx(im, b), sb_idx(c, w)))
                sb_line = 2000409
                sb_set(re, b, sb_sub(sb_idx(re, a), tr))
                sb_line = 2000410
                sb_set(im, b, sb_sub(sb_idx(im, a), ti))
                sb_line = 2000411
                sb_set(re, a, sb_add(sb_idx(re, a), tr))
                sb_line = 2000412
                sb_set(im, a, sb_add(sb_idx(im, a), ti))
            }
            sb_line = 2000414
            i = sb_add(i, sz)
        }
        sb_line = 2000416
        sz = sb_mul(sz, 2L)
    }
}
fun sdr__power_db(re: MutableList<Double>, im: MutableList<Double>, n: Long, out: MutableList<Double>) {
    sb_line = 2000422
    if (((((n < 0L) || (n > sb_len(re))) || (n > sb_len(im))) || (n > sb_len(out)))) {
        sb_line = 2000422
        nat_err_fail("sdr.power_db: tamaños incorrectos")
    }
    sb_line = 2000423
    sdr__power_db_k(re, im, n, out)
}
fun sdr__power_db_k(re: MutableList<Double>, im: MutableList<Double>, n: Long, out: MutableList<Double>) {
    for (k in (0L) until (n)) {
        sb_line = 2000428
        sb_set(out, k, sb_mul(10.0, nat_math_log10(sb_n(sb_add(sb_add(sb_mul(sb_idx(re, k), sb_idx(re, k)), sb_mul(sb_idx(im, k), sb_idx(im, k))), 1e-20)))))
    }
}
fun sdr__fft_shift(x: MutableList<Double>, n: Long) {
    sb_line = 2000433
    if ((((n < 2L) || (sb_rem(n, 2L) != 0L)) || (n > sb_len(x)))) {
        sb_line = 2000433
        nat_err_fail("sdr.fft_shift: n debe ser par y no mayor que el array")
    }
    sb_line = 2000434
    sdr__fft_shift_k(x, n)
}
fun sdr__fft_shift_k(x: MutableList<Double>, n: Long) {
    sb_line = 2000439
    var h: Long = sb_div(n, 2L)
    for (k in (0L) until (h)) {
        sb_line = 2000441
        var t: Double = sb_idx(x, k)
        sb_line = 2000442
        sb_set(x, k, sb_idx(x, sb_add(k, h)))
        sb_line = 2000443
        sb_set(x, sb_add(k, h), t)
    }
}
fun check(nombre: String, ok: Boolean, v: Double) {
    sb_line = 6
    if (ok) {
        sb_line = 6
        sb_print("OK", nombre)
    } else {
        sb_line = 6
        sb_print("FALLA", nombre, v)
    }
}
fun r3(x: Double): Double {
    sb_line = 9
    return sb_add(sb_div(nat_math_round(sb_n(sb_mul(x, 1000.0))), 1000.0), 0.0)
    throw SbError("la función no devuelve ningún valor")
}
fun tono(re: MutableList<Double>, im: MutableList<Double>, n: Long, f: Double, amp: Double, oi: MutableList<Double>, oq: MutableList<Double>) {
    for (k in (0L) until (n)) {
        sb_line = 13
        sb_set(oi, k, sb_mul(amp, nat_math_cos(sb_n(sb_mul(sb_mul(sb_mul(2.0, math__PI), f), sb_float(k))))))
        sb_line = 14
        sb_set(oq, k, sb_mul(amp, nat_math_sin(sb_n(sb_mul(sb_mul(sb_mul(2.0, math__PI), f), sb_float(k))))))
    }
}
fun rms(x: MutableList<Double>, a: Long, b: Long): Double {
    sb_line = 19
    var s: Double = 0.0
    for (k in (a) until (b)) {
        sb_line = 20
        s = sb_add(s, sb_mul(sb_idx(x, k), sb_idx(x, k)))
    }
    sb_line = 21
    return sb_sqrt(sb_div(s, sb_float(sb_sub(b, a))))
    throw SbError("la función no devuelve ningún valor")
}
fun maxdif(a: MutableList<Double>, b: MutableList<Double>, n: Long): Double {
    sb_line = 25
    var m: Double = 0.0
    for (k in (0L) until (n)) {
        sb_line = 27
        var d: Double = sb_abs(sb_sub(sb_idx(a, k), sb_idx(b, k)))
        sb_line = 28
        if ((d > m)) {
            sb_line = 28
            m = d
        }
    }
    sb_line = 30
    return m
    throw SbError("la función no devuelve ningún valor")
}
fun sb_main() {
    sb_line = 35
    sdr__fft_init(64L)
    sb_line = 36
    var re: MutableList<Double> = sdr__zeros(64L)
    sb_line = 37
    var im: MutableList<Double> = sdr__zeros(64L)
    for (k in (0L) until (64L)) {
        sb_line = 38
        sb_set(re, k, nat_math_cos(sb_n(sb_div(sb_mul(sb_mul(sb_mul(2.0, math__PI), 5.0), sb_float(k)), 64.0))))
    }
    sb_line = 39
    sdr__fft(re, im)
    sb_line = 40
    var pico: Double = sb_sqrt(sb_add(sb_mul(sb_idx(re, 5L), sb_idx(re, 5L)), sb_mul(sb_idx(im, 5L), sb_idx(im, 5L))))
    sb_line = 41
    var resto: Double = 0.0
    for (k in (0L) until (64L)) {
        sb_line = 43
        if (((k != 5L) && (k != 59L))) {
            sb_line = 43
            resto = sb_add(resto, sb_add(sb_abs(sb_idx(re, k)), sb_abs(sb_idx(im, k))))
        }
    }
    sb_line = 45
    check("fft pico en el bin 5 vale 32", (sb_abs(sb_sub(pico, 32.0)) < 1e-6), pico)
    sb_line = 46
    check("fft sin fugas en otros bins", (resto < 1e-5), resto)
    sb_line = 49
    sdr__fft_init(128L)
    sb_line = 50
    var xr: MutableList<Double> = sdr__zeros(128L)
    sb_line = 51
    var xi: MutableList<Double> = sdr__zeros(128L)
    sb_line = 52
    var dr: MutableList<Double> = sdr__zeros(128L)
    sb_line = 53
    var di: MutableList<Double> = sdr__zeros(128L)
    for (k in (0L) until (128L)) {
        sb_line = 55
        sb_set(xr, k, sb_add(nat_math_sin(sb_n(sb_div(sb_mul(sb_mul(0.37, sb_float(k)), sb_float(k)), 50.0))), sb_mul(0.3, nat_math_cos(sb_n(sb_mul(1.1, sb_float(k)))))))
        sb_line = 56
        sb_set(xi, k, sb_sub(nat_math_cos(sb_n(sb_mul(0.05, sb_float(k)))), 0.2))
    }
    for (b in (0L) until (128L)) {
        sb_line = 59
        var sr: Double = 0.0
        sb_line = 60
        var si: Double = 0.0
        for (k in (0L) until (128L)) {
            sb_line = 62
            var a: Double = sb_sub(0.0, sb_div(sb_mul(sb_mul(sb_mul(2.0, math__PI), sb_float(b)), sb_float(k)), 128.0))
            sb_line = 63
            sr = sb_add(sr, sb_sub(sb_mul(sb_idx(xr, k), nat_math_cos(sb_n(a))), sb_mul(sb_idx(xi, k), nat_math_sin(sb_n(a)))))
            sb_line = 64
            si = sb_add(si, sb_add(sb_mul(sb_idx(xr, k), nat_math_sin(sb_n(a))), sb_mul(sb_idx(xi, k), nat_math_cos(sb_n(a)))))
        }
        sb_line = 66
        sb_set(dr, b, sr)
        sb_line = 67
        sb_set(di, b, si)
    }
    sb_line = 69
    sdr__fft(xr, xi)
    sb_line = 70
    var e1: Double = maxdif(xr, dr, 128L)
    sb_line = 71
    var e2: Double = maxdif(xi, di, 128L)
    sb_line = 72
    check("fft igual a la DFT (parte real)", (e1 < 1e-9), e1)
    sb_line = 73
    check("fft igual a la DFT (parte imaginaria)", (e2 < 1e-9), e2)
    sb_line = 76
    var pr: MutableList<Double> = sb_dl(1.0, 0.0, 10.0, 0.0)
    sb_line = 77
    var pi2: MutableList<Double> = sb_dl(0.0, 0.0, 0.0, 0.0)
    sb_line = 78
    var pdb: MutableList<Double> = sdr__zeros(4L)
    sb_line = 79
    sdr__power_db(pr, pi2, 4L, pdb)
    sb_line = 80
    check("power_db(1) = 0 dB y power_db(10) = 20 dB", ((sb_abs(sb_idx(pdb, 0L)) < 1e-6) && (sb_abs(sb_sub(sb_idx(pdb, 2L), 20.0)) < 1e-6)), sb_idx(pdb, 2L))
    sb_line = 81
    var sh: MutableList<Double> = sb_dl(0.0, 1.0, 2.0, 3.0)
    sb_line = 82
    sdr__fft_shift(sh, 4L)
    sb_line = 83
    check("fft_shift", ((((sb_idx(sh, 0L) == 2.0) && (sb_idx(sh, 1L) == 3.0)) && (sb_idx(sh, 2L) == 0.0)) && (sb_idx(sh, 3L) == 1.0)), sb_idx(sh, 0L))
    sb_line = 86
    var taps: MutableList<Double> = sdr__lowpass_taps(101L, 0.1)
    sb_line = 87
    var suma: Double = 0.0
    for (k in (0L) until (101L)) {
        sb_line = 88
        suma = sb_add(suma, sb_idx(taps, k))
    }
    sb_line = 89
    check("lowpass ganancia 1 en continua", (sb_abs(sb_sub(suma, 1.0)) < 1e-6), suma)
    sb_line = 90
    var ti: MutableList<Double> = sdr__zeros(4000L)
    sb_line = 91
    var tq: MutableList<Double> = sdr__zeros(4000L)
    sb_line = 92
    var sal: MutableList<Double> = sdr__zeros(4000L)
    sb_line = 93
    tono(re, im, 4000L, 0.02, 1.0, ti, tq)
    sb_line = 94
    var st1: MutableList<Double> = sdr__fir_state(101L)
    sb_line = 95
    var n1: Long = sdr__fir_decim(taps, st1, ti, 4000L, 1L, sal)
    sb_line = 96
    check("fir cuenta de salidas sin decimar", (n1 == 4000L), sb_float(n1))
    sb_line = 97
    var rp: Double = rms(sal, 200L, n1)
    sb_line = 98
    check("fir banda de paso: rms de un coseno de amplitud 1 = 0.707", (sb_abs(sb_sub(rp, 0.7071)) < 0.005), rp)
    sb_line = 99
    tono(re, im, 4000L, 0.3, 1.0, ti, tq)
    sb_line = 100
    var st2: MutableList<Double> = sdr__fir_state(101L)
    sb_line = 101
    sdr__fir_decim(taps, st2, ti, 4000L, 1L, sal)
    sb_line = 102
    var rs: Double = rms(sal, 200L, n1)
    sb_line = 103
    check("fir banda de rechazo por debajo de -60 dB", (rs < sb_mul(0.001, 0.7071)), rs)
    sb_line = 106
    tono(re, im, 4000L, 0.013, 1.0, ti, tq)
    sb_line = 107
    var todo: MutableList<Double> = sdr__zeros(4000L)
    sb_line = 108
    var stA: MutableList<Double> = sdr__fir_state(101L)
    sb_line = 109
    var nt: Long = sdr__fir_decim(taps, stA, ti, 4000L, 10L, todo)
    sb_line = 110
    check("fir decimado: cuenta = ceil(n / d)", (nt == 400L), sb_float(nt))
    sb_line = 112
    var stB: MutableList<Double> = sdr__fir_state(101L)
    sb_line = 113
    var blq: MutableList<Double> = sdr__zeros(1300L)
    sb_line = 114
    var sblq: MutableList<Double> = sdr__zeros(200L)
    sb_line = 115
    var unidas: MutableList<Double> = sdr__zeros(4000L)
    sb_line = 116
    var pos: Long = 0L
    sb_line = 117
    var total: Long = 0L
    sb_line = 118
    var tam: MutableList<Long> = sb_ll(777L, 1223L, 1000L, 1000L)
    for (t in (0L) until (4L)) {
        for (k in (0L) until (sb_idx(tam, t))) {
            sb_line = 120
            sb_set(blq, k, sb_idx(ti, sb_add(pos, k)))
        }
        sb_line = 121
        var c: Long = sdr__fir_decim(taps, stB, blq, sb_idx(tam, t), 10L, sblq)
        for (k in (0L) until (c)) {
            sb_line = 122
            sb_set(unidas, sb_add(total, k), sb_idx(sblq, k))
        }
        sb_line = 123
        total = sb_add(total, c)
        sb_line = 124
        pos = sb_add(pos, sb_idx(tam, t))
    }
    sb_line = 126
    check("fir por bloques de tamaño impar = un solo bloque", ((total == nt) && (maxdif(unidas, todo, nt) < 1e-12)), maxdif(unidas, todo, nt))
    sb_line = 128
    var stC: MutableList<Double> = sdr__fir_state(101L)
    sb_line = 129
    var mini: MutableList<Double> = sdr__zeros(7L)
    sb_line = 130
    var unidas2: MutableList<Double> = sdr__zeros(4000L)
    sb_line = 131
    var total2: Long = 0L
    sb_line = 132
    pos = 0L
    sb_line = 133
    while ((pos < 4000L)) {
        sb_line = 134
        var cuanto: Long = 7L
        sb_line = 135
        if ((sb_add(pos, cuanto) > 4000L)) {
            sb_line = 135
            cuanto = sb_sub(4000L, pos)
        }
        for (k in (0L) until (cuanto)) {
            sb_line = 136
            sb_set(mini, k, sb_idx(ti, sb_add(pos, k)))
        }
        sb_line = 137
        var c2: Long = sdr__fir_decim(taps, stC, mini, cuanto, 10L, sblq)
        for (k in (0L) until (c2)) {
            sb_line = 138
            sb_set(unidas2, sb_add(total2, k), sb_idx(sblq, k))
        }
        sb_line = 139
        total2 = sb_add(total2, c2)
        sb_line = 140
        pos = sb_add(pos, cuanto)
    }
    sb_line = 142
    check("fir con bloques de 7 muestras (menores que los taps)", ((total2 == nt) && (maxdif(unidas2, todo, nt) < 1e-12)), maxdif(unidas2, todo, nt))
    sb_line = 145
    var uno: MutableList<Double> = sdr__zeros(3000L)
    for (k in (0L) until (3000L)) {
        sb_line = 146
        sb_set(uno, k, 1.0)
    }
    sb_line = 147
    var cs: MutableList<Double> = sdr__cic_state(3L)
    sb_line = 148
    var co: MutableList<Double> = sdr__zeros(400L)
    sb_line = 149
    var nc: Long = sdr__cic_decim(cs, uno, 3000L, 8L, 3L, co)
    sb_line = 150
    check("cic cuenta de salidas", (nc == sb_div(3000L, 8L)), sb_float(nc))
    sb_line = 151
    check("cic ganancia 1 tras el transitorio", ((sb_abs(sb_sub(sb_idx(co, 100L), 1.0)) < 1e-6) && (sb_abs(sb_sub(sb_idx(co, 300L), 1.0)) < 1e-6)), sb_idx(co, 300L))
    sb_line = 152
    var senal: MutableList<Double> = sdr__zeros(3000L)
    for (k in (0L) until (3000L)) {
        sb_line = 153
        sb_set(senal, k, sb_add(nat_math_sin(sb_n(sb_mul(0.01, sb_float(k)))), sb_mul(0.5, nat_math_cos(sb_n(sb_mul(0.2, sb_float(k)))))))
    }
    sb_line = 154
    var s1: MutableList<Double> = sdr__cic_state(3L)
    sb_line = 155
    var r1: MutableList<Double> = sdr__zeros(400L)
    sb_line = 156
    var m1: Long = sdr__cic_decim(s1, senal, 3000L, 8L, 3L, r1)
    sb_line = 157
    var s2: MutableList<Double> = sdr__cic_state(3L)
    sb_line = 158
    var ra: MutableList<Double> = sdr__zeros(400L)
    sb_line = 159
    var rb: MutableList<Double> = sdr__zeros(400L)
    sb_line = 160
    var mitad: MutableList<Double> = sdr__zeros(1500L)
    for (k in (0L) until (1500L)) {
        sb_line = 161
        sb_set(mitad, k, sb_idx(senal, k))
    }
    sb_line = 162
    var ma: Long = sdr__cic_decim(s2, mitad, 1500L, 8L, 3L, ra)
    for (k in (0L) until (1500L)) {
        sb_line = 163
        sb_set(mitad, k, sb_idx(senal, sb_add(1500L, k)))
    }
    sb_line = 164
    var mb: Long = sdr__cic_decim(s2, mitad, 1500L, 8L, 3L, rb)
    sb_line = 165
    var junta: MutableList<Double> = sdr__zeros(400L)
    for (k in (0L) until (ma)) {
        sb_line = 166
        sb_set(junta, k, sb_idx(ra, k))
    }
    for (k in (0L) until (mb)) {
        sb_line = 167
        sb_set(junta, sb_add(ma, k), sb_idx(rb, k))
    }
    sb_line = 168
    check("cic por bloques = un solo bloque", ((sb_add(ma, mb) == m1) && (maxdif(junta, r1, m1) < 1e-9)), maxdif(junta, r1, m1))
    sb_line = 171
    tono(re, im, 1000L, 0.1, 1.0, ti, tq)
    sb_line = 172
    var ph: Double = sdr__mix(ti, tq, 1000L, sb_neg(0.1), 0.0)
    sb_line = 173
    check("mix: el tono pasa a continua (I = 1, Q = 0)", (((sb_abs(sb_sub(sb_idx(ti, 999L), 1.0)) < 1e-6) && (sb_abs(sb_idx(tq, 999L)) < 1e-6)) && (sb_abs(sb_sub(sb_idx(ti, 0L), 1.0)) < 1e-6)), sb_idx(tq, 999L))
    sb_line = 174
    check("mix: fase final = frac(freq * n)", ((sb_abs(sb_sub(ph, sb_sub(1.0, 0.0))) < 1e-6) || (sb_abs(ph) < 1e-6)), ph)
    sb_line = 175
    var ai: MutableList<Double> = sdr__zeros(1000L)
    sb_line = 176
    var aq: MutableList<Double> = sdr__zeros(1000L)
    sb_line = 177
    var bi: MutableList<Double> = sdr__zeros(1000L)
    sb_line = 178
    var bq: MutableList<Double> = sdr__zeros(1000L)
    for (k in (0L) until (1000L)) {
        sb_line = 179
        sb_set(ai, k, 1.0)
    }
    for (k in (0L) until (1000L)) {
        sb_line = 180
        sb_set(bi, k, 1.0)
    }
    sb_line = 181
    sdr__mix(bi, bq, 1000L, 0.0123, 0.0)
    sb_line = 182
    var ci2: MutableList<Double> = sdr__zeros(500L)
    sb_line = 183
    var cq2: MutableList<Double> = sdr__zeros(500L)
    for (k in (0L) until (500L)) {
        sb_line = 184
        sb_set(ci2, k, 1.0)
    }
    sb_line = 185
    var p1: Double = sdr__mix(ci2, cq2, 500L, 0.0123, 0.0)
    sb_line = 186
    var di2: MutableList<Double> = sdr__zeros(500L)
    sb_line = 187
    var dq2: MutableList<Double> = sdr__zeros(500L)
    for (k in (0L) until (500L)) {
        sb_line = 188
        sb_set(di2, k, 1.0)
    }
    sb_line = 189
    sdr__mix(di2, dq2, 500L, 0.0123, p1)
    sb_line = 190
    check("mix por bloques continúa la fase", (((sb_abs(sb_sub(sb_idx(ci2, 499L), sb_idx(bi, 499L))) < 1e-6) && (sb_abs(sb_sub(sb_idx(di2, 499L), sb_idx(bi, 999L))) < 1e-6)) && (sb_abs(sb_sub(sb_idx(dq2, 499L), sb_idx(bq, 999L))) < 1e-6)), sb_sub(sb_idx(di2, 499L), sb_idx(bi, 999L)))
    sb_line = 193
    tono(re, im, 2000L, 0.05, 1.0, ti, tq)
    sb_line = 194
    var fo: MutableList<Double> = sdr__zeros(2000L)
    sb_line = 195
    var fst: MutableList<Double> = sdr__zeros(2L)
    sb_line = 196
    sdr__fm_demod(ti, tq, 2000L, fo, fst)
    sb_line = 197
    check("fm: frecuencia 0.05 da 0.1", ((sb_abs(sb_sub(sb_idx(fo, 1000L), 0.1)) < 1e-6) && (sb_abs(sb_sub(sb_idx(fo, 1999L), 0.1)) < 1e-6)), sb_idx(fo, 1000L))
    sb_line = 198
    var fo1: MutableList<Double> = sdr__zeros(1000L)
    sb_line = 199
    var fo2: MutableList<Double> = sdr__zeros(1000L)
    sb_line = 200
    var fst2: MutableList<Double> = sdr__zeros(2L)
    sb_line = 201
    var pi_a: MutableList<Double> = sdr__zeros(1000L)
    sb_line = 202
    var pq_a: MutableList<Double> = sdr__zeros(1000L)
    sb_line = 203
    var pi_b: MutableList<Double> = sdr__zeros(1000L)
    sb_line = 204
    var pq_b: MutableList<Double> = sdr__zeros(1000L)
    for (k in (0L) until (1000L)) {
        sb_line = 206
        sb_set(pi_a, k, sb_idx(ti, k))
        sb_line = 207
        sb_set(pq_a, k, sb_idx(tq, k))
        sb_line = 208
        sb_set(pi_b, k, sb_idx(ti, sb_add(1000L, k)))
        sb_line = 209
        sb_set(pq_b, k, sb_idx(tq, sb_add(1000L, k)))
    }
    sb_line = 211
    sdr__fm_demod(pi_a, pq_a, 1000L, fo1, fst2)
    sb_line = 212
    sdr__fm_demod(pi_b, pq_b, 1000L, fo2, fst2)
    sb_line = 213
    check("fm por bloques = un solo bloque", ((sb_abs(sb_sub(sb_idx(fo2, 0L), sb_idx(fo, 1000L))) < 1e-6) && (sb_abs(sb_sub(sb_idx(fo2, 500L), sb_idx(fo, 1500L))) < 1e-6)), sb_sub(sb_idx(fo2, 0L), sb_idx(fo, 1000L)))
    sb_line = 216
    var ei: MutableList<Double> = sdr__zeros(500L)
    sb_line = 217
    var eq: MutableList<Double> = sdr__zeros(500L)
    sb_line = 218
    var eo: MutableList<Double> = sdr__zeros(500L)
    for (k in (0L) until (500L)) {
        sb_line = 219
        sb_set(ei, k, sb_add(1.0, sb_mul(0.5, nat_math_cos(sb_n(sb_mul(0.1, sb_float(k)))))))
    }
    sb_line = 220
    sdr__am_demod(ei, eq, 500L, eo)
    sb_line = 221
    check("am: envolvente", (maxdif(eo, ei, 500L) < 1e-6), maxdif(eo, ei, 500L))
    sb_line = 224
    var hi: MutableList<Double> = sdr__zeros(201L)
    sb_line = 225
    var hq: MutableList<Double> = sdr__zeros(201L)
    sb_line = 226
    sdr__ssb_taps(201L, 0.01, 0.1, true, hi, hq)
    sb_line = 227
    var zi: MutableList<Double> = sdr__zeros(3000L)
    sb_line = 228
    var zq: MutableList<Double> = sdr__zeros(3000L)
    sb_line = 229
    var ya: MutableList<Double> = sdr__zeros(3000L)
    sb_line = 230
    var yb: MutableList<Double> = sdr__zeros(3000L)
    sb_line = 231
    var sI: MutableList<Double> = sdr__fir_state(201L)
    sb_line = 232
    var sQ: MutableList<Double> = sdr__fir_state(201L)
    sb_line = 233
    tono(re, im, 3000L, 0.03, 1.0, zi, zq)
    sb_line = 234
    var ns: Long = sdr__cfir_decim(hi, hq, sI, sQ, zi, zq, 3000L, 1L, ya, yb)
    sb_line = 235
    var usb_pos: Double = rms(ya, 300L, ns)
    sb_line = 236
    tono(re, im, 3000L, sb_neg(0.03), 1.0, zi, zq)
    sb_line = 237
    sI = sdr__fir_state(201L)
    sb_line = 238
    sQ = sdr__fir_state(201L)
    sb_line = 239
    sdr__cfir_decim(hi, hq, sI, sQ, zi, zq, 3000L, 1L, ya, yb)
    sb_line = 240
    var usb_neg: Double = rms(ya, 300L, ns)
    sb_line = 241
    check("ssb usb: tono positivo pasa (rms 0.707)", (sb_abs(sb_sub(usb_pos, 0.7071)) < 0.01), usb_pos)
    sb_line = 242
    check("ssb usb: tono negativo rechazado (-40 dB o más)", (usb_neg < sb_mul(0.01, 0.7071)), usb_neg)
    sb_line = 243
    sdr__ssb_taps(201L, 0.01, 0.1, false, hi, hq)
    sb_line = 244
    sI = sdr__fir_state(201L)
    sb_line = 245
    sQ = sdr__fir_state(201L)
    sb_line = 246
    sdr__cfir_decim(hi, hq, sI, sQ, zi, zq, 3000L, 1L, ya, yb)
    sb_line = 247
    var lsb_neg: Double = rms(ya, 300L, ns)
    sb_line = 248
    check("ssb lsb: tono negativo pasa", (sb_abs(sb_sub(lsb_neg, 0.7071)) < 0.01), lsb_neg)
    sb_line = 250
    var oa: MutableList<Double> = sdr__zeros(800L)
    sb_line = 251
    var ob: MutableList<Double> = sdr__zeros(800L)
    sb_line = 252
    sI = sdr__fir_state(201L)
    sb_line = 253
    sQ = sdr__fir_state(201L)
    sb_line = 254
    var nall: Long = sdr__cfir_decim(hi, hq, sI, sQ, zi, zq, 3000L, 4L, oa, ob)
    sb_line = 255
    var pa: MutableList<Double> = sdr__zeros(800L)
    sb_line = 256
    var pb: MutableList<Double> = sdr__zeros(800L)
    sb_line = 257
    var ci1: MutableList<Double> = sdr__zeros(1600L)
    sb_line = 258
    var cq1: MutableList<Double> = sdr__zeros(1600L)
    sb_line = 259
    var ra2: MutableList<Double> = sdr__zeros(500L)
    sb_line = 260
    var rb2: MutableList<Double> = sdr__zeros(500L)
    sb_line = 261
    sI = sdr__fir_state(201L)
    sb_line = 262
    sQ = sdr__fir_state(201L)
    sb_line = 263
    var tc: Long = 0L
    sb_line = 264
    var pc: Long = 0L
    sb_line = 265
    var tams: MutableList<Long> = sb_ll(1100L, 333L, 1567L)
    for (t in (0L) until (3L)) {
        for (k in (0L) until (sb_idx(tams, t))) {
            sb_line = 268
            sb_set(ci1, k, sb_idx(zi, sb_add(pc, k)))
            sb_line = 269
            sb_set(cq1, k, sb_idx(zq, sb_add(pc, k)))
        }
        sb_line = 271
        var cc: Long = sdr__cfir_decim(hi, hq, sI, sQ, ci1, cq1, sb_idx(tams, t), 4L, ra2, rb2)
        for (k in (0L) until (cc)) {
            sb_line = 273
            sb_set(pa, sb_add(tc, k), sb_idx(ra2, k))
            sb_line = 274
            sb_set(pb, sb_add(tc, k), sb_idx(rb2, k))
        }
        sb_line = 276
        tc = sb_add(tc, cc)
        sb_line = 277
        pc = sb_add(pc, sb_idx(tams, t))
    }
    sb_line = 279
    check("cfir por bloques de tamaño impar = un solo bloque", (((tc == nall) && (maxdif(pa, oa, nall) < 1e-12)) && (maxdif(pb, ob, nall) < 1e-12)), maxdif(pa, oa, nall))
    sb_line = 282
    var qa: MutableList<Double> = sdr__zeros(800L)
    sb_line = 283
    var qb: MutableList<Double> = sdr__zeros(800L)
    sb_line = 284
    var bi1: MutableList<Double> = sdr__zeros(150L)
    sb_line = 285
    var bq1: MutableList<Double> = sdr__zeros(150L)
    sb_line = 286
    var sa1: MutableList<Double> = sdr__zeros(100L)
    sb_line = 287
    var sb1: MutableList<Double> = sdr__zeros(100L)
    sb_line = 288
    sI = sdr__fir_state(201L)
    sb_line = 289
    sQ = sdr__fir_state(201L)
    sb_line = 290
    var tq2: Long = 0L
    sb_line = 291
    var pq2: Long = 0L
    sb_line = 292
    while ((pq2 < 3000L)) {
        sb_line = 293
        var cu: Long = 150L
        for (k in (0L) until (cu)) {
            sb_line = 295
            sb_set(bi1, k, sb_idx(zi, sb_add(pq2, k)))
            sb_line = 296
            sb_set(bq1, k, sb_idx(zq, sb_add(pq2, k)))
        }
        sb_line = 298
        var cx: Long = sdr__cfir_decim(hi, hq, sI, sQ, bi1, bq1, cu, 4L, sa1, sb1)
        for (k in (0L) until (cx)) {
            sb_line = 300
            sb_set(qa, sb_add(tq2, k), sb_idx(sa1, k))
            sb_line = 301
            sb_set(qb, sb_add(tq2, k), sb_idx(sb1, k))
        }
        sb_line = 303
        tq2 = sb_add(tq2, cx)
        sb_line = 304
        pq2 = sb_add(pq2, cu)
    }
    sb_line = 306
    check("cfir con bloques menores que los taps", (((tq2 == nall) && (maxdif(qa, oa, nall) < 1e-12)) && (maxdif(qb, ob, nall) < 1e-12)), maxdif(qb, ob, nall))
    sb_line = 309
    var crudo: MutableList<Long> = sb_ll(0L, 255L, 128L, 127L)
    sb_line = 310
    var ui: MutableList<Double> = sdr__zeros(2L)
    sb_line = 311
    var uq: MutableList<Double> = sdr__zeros(2L)
    sb_line = 312
    sdr__u8_to_iq(crudo, 2L, ui, uq)
    sb_line = 313
    check("u8_to_iq", ((((r3(sb_idx(ui, 0L)) == sb_neg(1.0)) && (r3(sb_idx(uq, 0L)) == 1.0)) && (r3(sb_idx(ui, 1L)) == 0.004)) && (r3(sb_idx(uq, 1L)) == sb_neg(0.004))), sb_idx(ui, 1L))
    sb_line = 316
    var dio_error: Boolean = false
    sb_line = 317
    var stX: MutableList<Double> = sdr__fir_state(101L)
    try {
        sb_line = 318
        sdr__fir_decim(taps, stX, ti, 2000L, 1L, uq)
    } catch (sb_e: SbError) {
        val e = sb_e.message ?: ""
        sb_line = 318
        dio_error = true
    }
    sb_line = 319
    check("fir_decim con out corto da error", dio_error, 0.0)
    sb_line = 320
    dio_error = false
    try {
        sb_line = 321
        sdr__fft(re, im)
    } catch (sb_e: SbError) {
        val e = sb_e.message ?: ""
        sb_line = 321
        dio_error = true
    }
    sb_line = 322
    check("fft con tamaño distinto de fft_init da error", dio_error, 0.0)
    sb_line = 323
    dio_error = false
    try {
        sb_line = 324
        sdr__fft_init(100L)
    } catch (sb_e: SbError) {
        val e = sb_e.message ?: ""
        sb_line = 324
        dio_error = true
    }
    sb_line = 325
    check("fft_init rechaza n que no es potencia de 2", dio_error, 0.0)
}
fun sb_top() {
    sb_line = 1000011
    math__PI = 3.141592653589793
    sb_line = 1000012
    math__TAU = 6.283185307179586
    sb_line = 1000013
    math__E = 2.718281828459045
    sb_line = 2000017
    sdr__fft_rev = SbLA()
    sb_line = 2000018
    sdr__fft_cos = SbDA()
    sb_line = 2000019
    sdr__fft_sin = SbDA()
    sb_line = 2000020
    sdr__fft_n = 0L
}
val sb_lineNames_init = run {
    sb_lineNames[1000011] = "línea 11 de math.sb"
    sb_lineNames[1000012] = "línea 12 de math.sb"
    sb_lineNames[1000013] = "línea 13 de math.sb"
    sb_lineNames[2000017] = "línea 17 de sdr.sb"
    sb_lineNames[2000018] = "línea 18 de sdr.sb"
    sb_lineNames[2000019] = "línea 19 de sdr.sb"
    sb_lineNames[2000020] = "línea 20 de sdr.sb"
    sb_lineNames[2000026] = "línea 26 de sdr.sb"
    sb_lineNames[2000027] = "línea 27 de sdr.sb"
    sb_lineNames[2000028] = "línea 28 de sdr.sb"
    sb_lineNames[2000029] = "línea 29 de sdr.sb"
    sb_lineNames[2000034] = "línea 34 de sdr.sb"
    sb_lineNames[2000035] = "línea 35 de sdr.sb"
    sb_lineNames[2000037] = "línea 37 de sdr.sb"
    sb_lineNames[2000043] = "línea 43 de sdr.sb"
    sb_lineNames[2000044] = "línea 44 de sdr.sb"
    sb_lineNames[2000063] = "línea 63 de sdr.sb"
    sb_lineNames[2000065] = "línea 65 de sdr.sb"
    sb_lineNames[2000066] = "línea 66 de sdr.sb"
    sb_lineNames[2000068] = "línea 68 de sdr.sb"
    sb_lineNames[2000087] = "línea 87 de sdr.sb"
    sb_lineNames[2000088] = "línea 88 de sdr.sb"
    sb_lineNames[2000089] = "línea 89 de sdr.sb"
    sb_lineNames[2000090] = "línea 90 de sdr.sb"
    sb_lineNames[2000091] = "línea 91 de sdr.sb"
    sb_lineNames[2000092] = "línea 92 de sdr.sb"
    sb_lineNames[2000094] = "línea 94 de sdr.sb"
    sb_lineNames[2000095] = "línea 95 de sdr.sb"
    sb_lineNames[2000096] = "línea 96 de sdr.sb"
    sb_lineNames[2000097] = "línea 97 de sdr.sb"
    sb_lineNames[2000098] = "línea 98 de sdr.sb"
    sb_lineNames[2000099] = "línea 99 de sdr.sb"
    sb_lineNames[2000101] = "línea 101 de sdr.sb"
    sb_lineNames[2000102] = "línea 102 de sdr.sb"
    sb_lineNames[2000109] = "línea 109 de sdr.sb"
    sb_lineNames[2000110] = "línea 110 de sdr.sb"
    sb_lineNames[2000111] = "línea 111 de sdr.sb"
    sb_lineNames[2000112] = "línea 112 de sdr.sb"
    sb_lineNames[2000113] = "línea 113 de sdr.sb"
    sb_lineNames[2000114] = "línea 114 de sdr.sb"
    sb_lineNames[2000116] = "línea 116 de sdr.sb"
    sb_lineNames[2000117] = "línea 117 de sdr.sb"
    sb_lineNames[2000118] = "línea 118 de sdr.sb"
    sb_lineNames[2000127] = "línea 127 de sdr.sb"
    sb_lineNames[2000128] = "línea 128 de sdr.sb"
    sb_lineNames[2000135] = "línea 135 de sdr.sb"
    sb_lineNames[2000136] = "línea 136 de sdr.sb"
    sb_lineNames[2000137] = "línea 137 de sdr.sb"
    sb_lineNames[2000138] = "línea 138 de sdr.sb"
    sb_lineNames[2000139] = "línea 139 de sdr.sb"
    sb_lineNames[2000144] = "línea 144 de sdr.sb"
    sb_lineNames[2000145] = "línea 145 de sdr.sb"
    sb_lineNames[2000146] = "línea 146 de sdr.sb"
    sb_lineNames[2000147] = "línea 147 de sdr.sb"
    sb_lineNames[2000148] = "línea 148 de sdr.sb"
    sb_lineNames[2000149] = "línea 149 de sdr.sb"
    sb_lineNames[2000150] = "línea 150 de sdr.sb"
    sb_lineNames[2000151] = "línea 151 de sdr.sb"
    sb_lineNames[2000154] = "línea 154 de sdr.sb"
    sb_lineNames[2000155] = "línea 155 de sdr.sb"
    sb_lineNames[2000158] = "línea 158 de sdr.sb"
    sb_lineNames[2000159] = "línea 159 de sdr.sb"
    sb_lineNames[2000160] = "línea 160 de sdr.sb"
    sb_lineNames[2000163] = "línea 163 de sdr.sb"
    sb_lineNames[2000164] = "línea 164 de sdr.sb"
    sb_lineNames[2000166] = "línea 166 de sdr.sb"
    sb_lineNames[2000167] = "línea 167 de sdr.sb"
    sb_lineNames[2000169] = "línea 169 de sdr.sb"
    sb_lineNames[2000170] = "línea 170 de sdr.sb"
    sb_lineNames[2000176] = "línea 176 de sdr.sb"
    sb_lineNames[2000177] = "línea 177 de sdr.sb"
    sb_lineNames[2000178] = "línea 178 de sdr.sb"
    sb_lineNames[2000180] = "línea 180 de sdr.sb"
    sb_lineNames[2000181] = "línea 181 de sdr.sb"
    sb_lineNames[2000182] = "línea 182 de sdr.sb"
    sb_lineNames[2000183] = "línea 183 de sdr.sb"
    sb_lineNames[2000185] = "línea 185 de sdr.sb"
    sb_lineNames[2000190] = "línea 190 de sdr.sb"
    sb_lineNames[2000191] = "línea 191 de sdr.sb"
    sb_lineNames[2000192] = "línea 192 de sdr.sb"
    sb_lineNames[2000193] = "línea 193 de sdr.sb"
    sb_lineNames[2000194] = "línea 194 de sdr.sb"
    sb_lineNames[2000195] = "línea 195 de sdr.sb"
    sb_lineNames[2000196] = "línea 196 de sdr.sb"
    sb_lineNames[2000198] = "línea 198 de sdr.sb"
    sb_lineNames[2000199] = "línea 199 de sdr.sb"
    sb_lineNames[2000200] = "línea 200 de sdr.sb"
    sb_lineNames[2000201] = "línea 201 de sdr.sb"
    sb_lineNames[2000202] = "línea 202 de sdr.sb"
    sb_lineNames[2000203] = "línea 203 de sdr.sb"
    sb_lineNames[2000205] = "línea 205 de sdr.sb"
    sb_lineNames[2000206] = "línea 206 de sdr.sb"
    sb_lineNames[2000208] = "línea 208 de sdr.sb"
    sb_lineNames[2000209] = "línea 209 de sdr.sb"
    sb_lineNames[2000211] = "línea 211 de sdr.sb"
    sb_lineNames[2000212] = "línea 212 de sdr.sb"
    sb_lineNames[2000213] = "línea 213 de sdr.sb"
    sb_lineNames[2000214] = "línea 214 de sdr.sb"
    sb_lineNames[2000216] = "línea 216 de sdr.sb"
    sb_lineNames[2000218] = "línea 218 de sdr.sb"
    sb_lineNames[2000219] = "línea 219 de sdr.sb"
    sb_lineNames[2000223] = "línea 223 de sdr.sb"
    sb_lineNames[2000224] = "línea 224 de sdr.sb"
    sb_lineNames[2000227] = "línea 227 de sdr.sb"
    sb_lineNames[2000228] = "línea 228 de sdr.sb"
    sb_lineNames[2000231] = "línea 231 de sdr.sb"
    sb_lineNames[2000232] = "línea 232 de sdr.sb"
    sb_lineNames[2000233] = "línea 233 de sdr.sb"
    sb_lineNames[2000238] = "línea 238 de sdr.sb"
    sb_lineNames[2000239] = "línea 239 de sdr.sb"
    sb_lineNames[2000246] = "línea 246 de sdr.sb"
    sb_lineNames[2000247] = "línea 247 de sdr.sb"
    sb_lineNames[2000248] = "línea 248 de sdr.sb"
    sb_lineNames[2000253] = "línea 253 de sdr.sb"
    sb_lineNames[2000254] = "línea 254 de sdr.sb"
    sb_lineNames[2000255] = "línea 255 de sdr.sb"
    sb_lineNames[2000257] = "línea 257 de sdr.sb"
    sb_lineNames[2000259] = "línea 259 de sdr.sb"
    sb_lineNames[2000260] = "línea 260 de sdr.sb"
    sb_lineNames[2000262] = "línea 262 de sdr.sb"
    sb_lineNames[2000263] = "línea 263 de sdr.sb"
    sb_lineNames[2000264] = "línea 264 de sdr.sb"
    sb_lineNames[2000266] = "línea 266 de sdr.sb"
    sb_lineNames[2000267] = "línea 267 de sdr.sb"
    sb_lineNames[2000268] = "línea 268 de sdr.sb"
    sb_lineNames[2000270] = "línea 270 de sdr.sb"
    sb_lineNames[2000271] = "línea 271 de sdr.sb"
    sb_lineNames[2000274] = "línea 274 de sdr.sb"
    sb_lineNames[2000275] = "línea 275 de sdr.sb"
    sb_lineNames[2000284] = "línea 284 de sdr.sb"
    sb_lineNames[2000285] = "línea 285 de sdr.sb"
    sb_lineNames[2000286] = "línea 286 de sdr.sb"
    sb_lineNames[2000287] = "línea 287 de sdr.sb"
    sb_lineNames[2000292] = "línea 292 de sdr.sb"
    sb_lineNames[2000293] = "línea 293 de sdr.sb"
    sb_lineNames[2000295] = "línea 295 de sdr.sb"
    sb_lineNames[2000296] = "línea 296 de sdr.sb"
    sb_lineNames[2000297] = "línea 297 de sdr.sb"
    sb_lineNames[2000298] = "línea 298 de sdr.sb"
    sb_lineNames[2000299] = "línea 299 de sdr.sb"
    sb_lineNames[2000300] = "línea 300 de sdr.sb"
    sb_lineNames[2000301] = "línea 301 de sdr.sb"
    sb_lineNames[2000310] = "línea 310 de sdr.sb"
    sb_lineNames[2000311] = "línea 311 de sdr.sb"
    sb_lineNames[2000316] = "línea 316 de sdr.sb"
    sb_lineNames[2000317] = "línea 317 de sdr.sb"
    sb_lineNames[2000319] = "línea 319 de sdr.sb"
    sb_lineNames[2000320] = "línea 320 de sdr.sb"
    sb_lineNames[2000321] = "línea 321 de sdr.sb"
    sb_lineNames[2000322] = "línea 322 de sdr.sb"
    sb_lineNames[2000323] = "línea 323 de sdr.sb"
    sb_lineNames[2000325] = "línea 325 de sdr.sb"
    sb_lineNames[2000326] = "línea 326 de sdr.sb"
    sb_lineNames[2000331] = "línea 331 de sdr.sb"
    sb_lineNames[2000332] = "línea 332 de sdr.sb"
    sb_lineNames[2000337] = "línea 337 de sdr.sb"
    sb_lineNames[2000348] = "línea 348 de sdr.sb"
    sb_lineNames[2000349] = "línea 349 de sdr.sb"
    sb_lineNames[2000350] = "línea 350 de sdr.sb"
    sb_lineNames[2000351] = "línea 351 de sdr.sb"
    sb_lineNames[2000352] = "línea 352 de sdr.sb"
    sb_lineNames[2000353] = "línea 353 de sdr.sb"
    sb_lineNames[2000354] = "línea 354 de sdr.sb"
    sb_lineNames[2000356] = "línea 356 de sdr.sb"
    sb_lineNames[2000357] = "línea 357 de sdr.sb"
    sb_lineNames[2000358] = "línea 358 de sdr.sb"
    sb_lineNames[2000360] = "línea 360 de sdr.sb"
    sb_lineNames[2000361] = "línea 361 de sdr.sb"
    sb_lineNames[2000363] = "línea 363 de sdr.sb"
    sb_lineNames[2000364] = "línea 364 de sdr.sb"
    sb_lineNames[2000366] = "línea 366 de sdr.sb"
    sb_lineNames[2000367] = "línea 367 de sdr.sb"
    sb_lineNames[2000368] = "línea 368 de sdr.sb"
    sb_lineNames[2000370] = "línea 370 de sdr.sb"
    sb_lineNames[2000371] = "línea 371 de sdr.sb"
    sb_lineNames[2000372] = "línea 372 de sdr.sb"
    sb_lineNames[2000373] = "línea 373 de sdr.sb"
    sb_lineNames[2000379] = "línea 379 de sdr.sb"
    sb_lineNames[2000380] = "línea 380 de sdr.sb"
    sb_lineNames[2000381] = "línea 381 de sdr.sb"
    sb_lineNames[2000387] = "línea 387 de sdr.sb"
    sb_lineNames[2000388] = "línea 388 de sdr.sb"
    sb_lineNames[2000389] = "línea 389 de sdr.sb"
    sb_lineNames[2000390] = "línea 390 de sdr.sb"
    sb_lineNames[2000391] = "línea 391 de sdr.sb"
    sb_lineNames[2000392] = "línea 392 de sdr.sb"
    sb_lineNames[2000393] = "línea 393 de sdr.sb"
    sb_lineNames[2000394] = "línea 394 de sdr.sb"
    sb_lineNames[2000397] = "línea 397 de sdr.sb"
    sb_lineNames[2000398] = "línea 398 de sdr.sb"
    sb_lineNames[2000399] = "línea 399 de sdr.sb"
    sb_lineNames[2000400] = "línea 400 de sdr.sb"
    sb_lineNames[2000401] = "línea 401 de sdr.sb"
    sb_lineNames[2000402] = "línea 402 de sdr.sb"
    sb_lineNames[2000404] = "línea 404 de sdr.sb"
    sb_lineNames[2000405] = "línea 405 de sdr.sb"
    sb_lineNames[2000406] = "línea 406 de sdr.sb"
    sb_lineNames[2000407] = "línea 407 de sdr.sb"
    sb_lineNames[2000408] = "línea 408 de sdr.sb"
    sb_lineNames[2000409] = "línea 409 de sdr.sb"
    sb_lineNames[2000410] = "línea 410 de sdr.sb"
    sb_lineNames[2000411] = "línea 411 de sdr.sb"
    sb_lineNames[2000412] = "línea 412 de sdr.sb"
    sb_lineNames[2000414] = "línea 414 de sdr.sb"
    sb_lineNames[2000416] = "línea 416 de sdr.sb"
    sb_lineNames[2000422] = "línea 422 de sdr.sb"
    sb_lineNames[2000423] = "línea 423 de sdr.sb"
    sb_lineNames[2000428] = "línea 428 de sdr.sb"
    sb_lineNames[2000433] = "línea 433 de sdr.sb"
    sb_lineNames[2000434] = "línea 434 de sdr.sb"
    sb_lineNames[2000439] = "línea 439 de sdr.sb"
    sb_lineNames[2000441] = "línea 441 de sdr.sb"
    sb_lineNames[2000442] = "línea 442 de sdr.sb"
    sb_lineNames[2000443] = "línea 443 de sdr.sb"
}
fun main(args: Array<String>) {
    sb_args.addAll(args)
    sb_run { sb_top(); sb_main() }
}
