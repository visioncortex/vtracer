//! VT1 line art tracer: a black-and-white drawing to centreline vector
//! strokes, each with one width.
#![allow(clippy::all)]

use visioncortex::PointF64;

pub struct Params {
    /// Curve simplification tolerance in pixels; `None` writes a polyline.
    pub simplify: Option<f64>,
    /// Corner threshold in degrees: a sharper turn stays a corner.
    pub corner_threshold: i32,
}

impl Default for Params {
    fn default() -> Self {
        Params { simplify: Some(0.5), corner_threshold: 60 }
    }
}

pub struct Path {
    pub curves: Vec<[PointF64; 4]>,
    pub closed: bool,
    pub width: f64,
}

const N: usize = usize::MAX;

fn near(w: usize, s: &[bool]) -> Vec<usize> {
    let n = s.len();
    let mut c = vec![-1i64; n];
    let mut o = vec![N; n];
    for i in 0..n {
        c[i] = if s[i] { (i / w) as i64 } else if i < w { -1 } else { c[i - w] };
    }
    for i in (0..n.saturating_sub(w)).rev() {
        let (y, u, d) = ((i / w) as i64, c[i], c[i + w]);
        if d > y && (u < 0 || d - y < y - u) {
            c[i] = d;
        }
    }
    let (mut v, mut t) = (vec![0i64; w], vec![0i64; w]);
    for y in 0..n / w {
        let (b, mut k) = (y * w, 0);
        for x in 0..w as i64 {
            let e = c[b + x as usize];
            if e < 0 {
                continue;
            }
            let g = (e - y as i64) * (e - y as i64);
            let mut a = 0;
            while k > 0 {
                let (p, q) = (v[k - 1], t[k - 1]);
                let f = c[b + p as usize] - y as i64;
                if (q - x) * (q - x) + g < (q - p) * (q - p) + f * f {
                    k -= 1;
                    continue;
                }
                a = 1 + (x * x + g - p * p - f * f).div_euclid(2 * (x - p));
                break;
            }
            if k == 0 {
                a = 0;
            }
            if a < w as i64 {
                v[k] = x;
                t[k] = a;
                k += 1;
            }
        }
        let mut j = 0;
        for x in 0..if k > 0 { w } else { 0 } {
            while j + 1 < k && t[j + 1] <= x as i64 {
                j += 1;
            }
            let p = v[j] as usize;
            o[b + x] = c[b + p] as usize * w + p;
        }
    }
    o
}

/// Trace a `w` by `h` drawing, row by row: `true` where a pixel is ink.
pub fn trace(w: usize, h: usize, ink: &[bool], params: &Params) -> Vec<Path> {
    assert_eq!(ink.len(), w * h);
    let mut paths: Vec<Path> = vec![];
    let (l, m) = (w + 8, (w + 8) * (h + 8));
    let o = [N - l, N - l + 1, N - l + 2, 1, l + 1, l, l - 1, N];
    let mut f = vec![false; m];
    for i in 0..w * h {
        f[(i / w + 4) * l + i % w + 4] = ink[i];
    }
    let mut s: Vec<bool> = f.iter().map(|v| !v).collect();
    let mut z = near(l, &s);
    let (mut d, mut r, mut t) = (vec![0u64; m], vec![0f64; m], vec![0f64; m]);
    for i in 0..m {
        let (x, y) = ((i % l).abs_diff(z[i] % l), (i / l).abs_diff(z[i] / l));
        d[i] = (x * x + y * y) as u64;
        r[i] = ((d[i] as f64).sqrt() - 0.5).max(0.5);
        t[i] = r[i] + (0.5 * r[i]).max(1.);
        s[i] = f[i];
    }

    let mut g = 0;
    loop {
        if g == 0 || g > 8 {
            let mut u = s.clone();
            let mut q = std::collections::BinaryHeap::new();
            for i in 0..m {
                if s[i] {
                    q.push(!(d[i] << 32 | i as u64));
                }
            }
            while let Some(k) = q.pop() {
                let i = (!k & 0xffff_ffff) as usize;
                u[i] = false;
                let mut b = 0u32;
                for k in 0..8 {
                    b |= (s[i.wrapping_add(o[k])] as u32) << k;
                }
                let e = !b & 255;
                let e = e | e << 8;
                if b.count_ones() < 2 || (e & !(e >> 1 & e >> 2) & 0xaa).count_ones() != 1 {
                    continue;
                }
                s[i] = false;
                for k in 0..8 {
                    let j = i.wrapping_add(o[k]);
                    if b >> k & 1 == 1 && !u[j] {
                        u[j] = true;
                        q.push(!(d[j] << 32 | j as u64));
                    }
                }
            }
        }
        if g > 8 {
            break;
        }
        g += 1;
        let mut u: Vec<bool> = f.iter().map(|v| !v).collect();
        for i in 0..m {
            if !s[i] {
                continue;
            }
            let (x, y, n) = (i % l, i / l, t[i].ceil() as usize);
            for b in y.saturating_sub(n)..(y + n + 1).min(h + 8) {
                for a in x.saturating_sub(n)..(x + n + 1).min(l) {
                    if (a as f64 - x as f64).hypot(b as f64 - y as f64) <= t[i] {
                        u[b * l + a] = true;
                    }
                }
            }
        }
        z = near(l, &s);
        let mut c = false;
        for i in 0..m {
            if u[i] || z[i] == N {
                continue;
            }
            u[i] = true;
            let (mut p, mut k, mut e, mut v) = (vec![i], 0, i, 0);
            while k < p.len() {
                let a = p[k];
                let (x, y) = ((a % l).abs_diff(z[a] % l), (a / l).abs_diff(z[a] / l));
                if x * x + y * y > v {
                    v = x * x + y * y;
                    e = a;
                }
                for q in o {
                    let j = a.wrapping_add(q);
                    if !u[j] {
                        u[j] = true;
                        p.push(j);
                    }
                }
                k += 1;
            }
            let mut q = vec![];
            while !s[e] {
                q.push(e);
                let (mut b, mut v) = (N, 0);
                for k in 0..8 {
                    let j = e.wrapping_add(o[k]);
                    if !f[j] || d[j] <= d[e] {
                        continue;
                    }
                    let (x, y) = ((j % l).abs_diff(z[j] % l), (j / l).abs_diff(z[j] / l));
                    if b == N || d[j] > d[b] || d[j] == d[b] && x * x + y * y <= v {
                        b = j;
                        v = x * x + y * y;
                    }
                }
                if b == N {
                    let (n, a, mut y) = (z[e], q.len(), true);
                    b = e;
                    while !s[b] {
                        let (x, v) = (b % l, b / l);
                        b = b + (n % l > x) as usize - (n % l < x) as usize;
                        b = b + (n / l > v) as usize * l - (n / l < v) as usize * l;
                        y &= f[b];
                        q.push(b);
                    }
                    if y {
                        q.pop();
                        break;
                    }
                    q.truncate(a);
                    let mut v = std::collections::HashMap::from([(e, (0u64, e))]);
                    let mut c = std::collections::BinaryHeap::from([(!0u64, N - e)]);
                    while let Some((g, i)) = c.pop() {
                        b = N - i;
                        if s[b] {
                            break;
                        }
                        if !g > v[&b].0 {
                            continue;
                        }
                        for k in 0..8 {
                            let j = b.wrapping_add(o[k]);
                            if !f[j] {
                                continue;
                            }
                            let g = !g + ((5 + (k as u64 + 1) % 2 * 2) << 24) / d[j];
                            if !v.contains_key(&j) || g < v[&j].0 {
                                v.insert(j, (g, b));
                                c.push((!g, N - j));
                            }
                        }
                    }
                    b = v[&b].1;
                    while b != e {
                        q.insert(a, b);
                        b = v[&b].1;
                    }
                    break;
                }
                e = b;
            }
            let (mut a, mut b) = (0, vec![false; p.len()]);
            while a + 1 < q.len() {
                let mut y = true;
                for k in 0..p.len() {
                    let (x0, y0) = ((p[k] % l) as f64, (p[k] / l) as f64);
                    b[k] |= ((q[a] % l) as f64 - x0).hypot((q[a] / l) as f64 - y0) <= t[q[a]];
                    let j = q[a + 1];
                    y &= !b[k] || ((j % l) as f64 - x0).hypot((j / l) as f64 - y0) <= t[j];
                }
                if !y {
                    break;
                }
                a += 1;
            }
            for k in a..q.len() {
                s[q[k]] = true;
                c = true;
            }
        }
        if !c || g == 8 {
            g = 9;
        }
    }

    let at = |i: usize| PointF64::new((i % l) as f64 - 3.5, (i / l) as f64 - 3.5);
    let ix = |p: PointF64| (p.y as usize + 4) * l + p.x as usize + 4;
    let mut u = vec![0usize; m];
    let mut c = vec![N; m];
    for i in 0..m {
        for k in 0..if s[i] { 8 } else { 0 } {
            u[i] += s[i.wrapping_add(o[k])] as usize;
        }
    }
    let (mut nx, mut nr, mut nb): (Vec<PointF64>, Vec<f64>, Vec<Vec<usize>>) = (vec![], vec![], vec![]);
    for i in 0..m {
        if u[i] < 3 || c[i] != N {
            continue;
        }
        c[i] = nx.len();
        let (mut p, mut k) = (vec![i], 0);
        while k < p.len() {
            for q in o {
                let j = p[k].wrapping_add(q);
                if u[j] > 2 && c[j] == N {
                    c[j] = nx.len();
                    p.push(j);
                }
            }
            k += 1;
        }
        let (mut x, mut y, mut b) = (0., 0., i);
        for &j in &p {
            x += at(j).x / p.len() as f64;
            y += at(j).y / p.len() as f64;
        }
        for &j in &p {
            let (v, e) = (at(j), at(b));
            if d[j] > d[b] || d[j] == d[b] && (v.x - x).hypot(v.y - y) < (e.x - x).hypot(e.y - y) {
                b = j;
            }
        }
        nx.push(at(b));
        nr.push(r[b]);
        nb.push(p);
    }

    let (mut ev, mut ek, mut er): (Vec<usize>, Vec<u8>, Vec<f64>) = (vec![], vec![], vec![]);
    let (mut ex, mut eb): (Vec<Vec<PointF64>>, Vec<Vec<usize>>) = (vec![], vec![]);
    for i in 0..m {
        if !s[i] || c[i] != N {
            continue;
        }
        c[i] = N - 1;
        let mut p = vec![i];
        for _ in 0..2 {
            let mut e = i;
            loop {
                let mut n = N;
                for k in (0..8).rev() {
                    let j = e.wrapping_add(o[k]);
                    if s[j] && c[j] == N {
                        n = j;
                    }
                }
                if n == N {
                    break;
                }
                c[n] = N - 1;
                p.push(n);
                e = n;
            }
            p.reverse();
        }
        let mut v = [N; 4];
        for k in 0..16 {
            let j = c[p[k / 8 * (p.len() - 1)].wrapping_add(o[k % 8])];
            if j < N - 1 {
                let e = k / 8 * 2;
                v[e + 1] = if v[e] == N { N } else if v[e + 1] == N { v[e].max(j) } else { v[e + 1].max(j) };
                v[e] = v[e].min(j);
            }
        }
        let (mut a, mut b) = (v[0], if p.len() == 1 { v[1] } else { v[2] });
        if p.len() == 1 && a != N && a == b {
            nb[a].push(i);
            continue;
        }
        let mut q: Vec<PointF64> = p.iter().map(|&j| at(j)).collect();
        let mut n = 0.;
        for k in 1..q.len() {
            n += (q[k - 1].x - q[k].x).hypot(q[k - 1].y - q[k].y);
        }
        let (x, y) = (q[0], q[q.len() - 1]);
        let e = (x.x - y.x).hypot(x.y - y.y);
        let mut k = 1;
        if a == N && b == N && p.len() > 3 && e < 1.5 {
            n += e;
            q.push(x);
            k = 2;
        } else if a != N || b != N || p.len() > 1 {
            if a == N {
                a = nx.len();
                nx.push(x);
                nr.push(0.);
                nb.push(vec![]);
            } else {
                q.insert(0, nx[a]);
                n += 0.5;
            }
            if b == N {
                b = nx.len();
                nx.push(y);
                nr.push(0.);
                nb.push(vec![]);
            } else {
                q.push(nx[b]);
                n += 0.5;
            }
        }
        ev.push(a);
        ev.push(b);
        ek.push(k);
        er.push(n);
        ex.push(q);
        eb.push(p);
    }

    let mut rr: Vec<f64> = (0..m).map(|i| if s[i] { r[i] as f32 as f64 } else { -1. }).collect();
    z = near(l, &s);
    let (mut hc, mut hn, mut cv) = (vec![N; m], vec![N; m], vec![0i32; m]);
    for i in 0..m {
        if f[i] && z[i] != N {
            hn[i] = hc[z[i]];
            hc[z[i]] = i;
        }
        if s[i] {
            let v = rr[i] + (0.5 * rr[i]).max(1.);
            let (x, y, n) = (i % l, i / l, v.ceil() as usize);
            for b in y.saturating_sub(n)..(y + n + 1).min(h + 8) {
                for a in x.saturating_sub(n)..(x + n + 1).min(l) {
                    cv[b * l + a] += ((a as f64 - x as f64).hypot(b as f64 - y as f64) <= v) as i32;
                }
            }
        }
    }
    let mut dg = vec![0usize; nx.len()];
    let mut y = true;
    loop {
        dg.fill(0);
        for &v in &ev {
            if v != N {
                dg[v] += 1;
            }
        }
        for n in 0..nx.len() {
            if dg[n] != 2 {
                continue;
            }
            dg[n] = 0;
            let (mut a, mut b) = (N, N);
            for k in 0..ev.len() {
                if ev[k] == n {
                    (a, b) = if a == N { (k, N) } else { (a, k) };
                }
            }
            let v = std::mem::take(&mut nb[n]);
            let (i, j) = (a / 2, b / 2);
            eb[i].extend(v);
            if i == j {
                ek[i] = 2;
                ev[a] = N;
                ev[b] = N;
                continue;
            }
            if a % 2 == 0 {
                ev.swap(a, a + 1);
                ex[i].reverse();
            }
            if b % 2 == 1 {
                ev.swap(b - 1, b);
                ex[j].reverse();
            }
            ev[2 * i + 1] = ev[2 * j + 1];
            ev[2 * j] = N;
            ev[2 * j + 1] = N;
            ek[j] = 0;
            er[i] += er[j];
            let v = std::mem::take(&mut ex[j]);
            ex[i].extend_from_slice(&v[1..]);
            let v = std::mem::take(&mut eb[j]);
            eb[i].extend(v);
        }
        if !y {
            break;
        }
        y = false;
        let mut q: Vec<(f64, usize, usize)> = vec![];
        for e in 0..ek.len() {
            let (a, b) = (ev[2 * e], ev[2 * e + 1]);
            if a == N || dg[a].min(dg[b]) != 1 || dg[a].max(dg[b]) < 3 {
                continue;
            }
            let mut n = 0.;
            for k in 1..ex[e].len() {
                n += (ex[e][k - 1].x - ex[e][k].x).hypot(ex[e][k - 1].y - ex[e][k].y);
            }
            q.push((n, e, if dg[a] == 1 { b } else { a }));
        }
        q.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, e, n) in q {
            if dg[n] < 2 {
                continue;
            }
            let mut c = true;
            for g in [-1, 1] {
                if g == 1 {
                    for &i in &eb[e] {
                        let mut j = hc[i];
                        while j != N {
                            c &= cv[j] > 0;
                            j = hn[j];
                        }
                    }
                    if c {
                        break;
                    }
                }
                for &i in &eb[e] {
                    let v = rr[i] + (0.5 * rr[i]).max(1.);
                    let (x, y, n) = (i % l, i / l, v.ceil() as usize);
                    for b in y.saturating_sub(n)..(y + n + 1).min(h + 8) {
                        for a in x.saturating_sub(n)..(x + n + 1).min(l) {
                            if (a as f64 - x as f64).hypot(b as f64 - y as f64) <= v {
                                cv[b * l + a] += g;
                            }
                        }
                    }
                }
            }
            if !c {
                continue;
            }
            for i in std::mem::take(&mut eb[e]) {
                rr[i] = -1.;
                s[i] = false;
            }
            ek[e] = 0;
            ev[2 * e] = N;
            ev[2 * e + 1] = N;
            dg[n] -= 1;
            y = true;
        }
    }

    let mut q: Vec<usize> = (0..ev.len()).filter(|&k| ev[k] != N && dg[ev[k]] == 1).collect();
    q.sort_by_key(|&k| ev[k]);
    for a in q {
        let p = &mut ex[a / 2];
        if a % 2 == 1 {
            p.reverse();
        }
        let mut k = 0;
        'a: while k + 2 < p.len() {
            let (x, v) = (p[k + 1], rr[ix(p[k + 1])].max(0.));
            for i in 0..=k {
                let b = rr[ix(p[i])].max(0.);
                if !(b < v && (p[i].x - x.x).hypot(p[i].y - x.y) + b <= v + 1.) {
                    break 'a;
                }
            }
            k += 1;
        }
        p.drain(..k);
        if a % 2 == 1 {
            p.reverse();
        }
    }

    loop {
        let (mut e, mut v) = (N, f64::INFINITY);
        for i in 0..ek.len() {
            let (a, b) = (ev[2 * i], ev[2 * i + 1]);
            if a == N || a == b || dg[a] < 3 || dg[b] < 3 {
                continue;
            }
            let mut n = 0.;
            for k in 1..ex[i].len() {
                n += (ex[i][k - 1].x - ex[i][k].x).hypot(ex[i][k - 1].y - ex[i][k].y);
            }
            if n <= nr[a] + nr[b] && n < v {
                e = i;
                v = n;
            }
        }
        if e == N {
            break;
        }
        let (a, b) = (ev[2 * e], ev[2 * e + 1]);
        let p = std::mem::take(&mut ex[e]);
        let (mut x, mut n) = (p[0], 0.);
        for k in 1..p.len() {
            let (i, j) = (p[k - 1], p[k]);
            let g = (i.x - j.x).hypot(i.y - j.y);
            if n + g >= v / 2. && g > 0. {
                let c = (v / 2. - n) / g;
                x = PointF64::new(i.x + c * (j.x - i.x), i.y + c * (j.y - i.y));
                break;
            }
            n += g;
        }
        ek[e] = 0;
        ev[2 * e] = N;
        ev[2 * e + 1] = N;
        for k in 0..ev.len() {
            if ev[k] == a || ev[k] == b {
                ev[k] = nx.len();
                let j = (k % 2) * (ex[k / 2].len() - 1);
                ex[k / 2][j] = x;
            }
        }
        dg.push(dg[a] + dg[b] - 2);
        nx.push(x);
        nr.push(nr[a].max(nr[b]));
    }

    let mut q: Vec<usize> = (0..ev.len()).filter(|&k| ev[k] != N && dg[ev[k]] > 2).collect();
    q.sort_by_key(|&k| ev[k]);
    for &a in &q {
        let (p, x, v) = (&mut ex[a / 2], nx[ev[a]], nr[ev[a]]);
        if a % 2 == 1 {
            p.reverse();
        }
        let mut k = 1;
        while k + 1 < p.len() && (p[k].x - x.x).hypot(p[k].y - x.y) < v + rr[ix(p[k])].max(0.) {
            k += 1;
        }
        p.drain(1..k);
        if a % 2 == 1 {
            p.reverse();
        }
    }

    for e in 0..ek.len() {
        let p = ex[e].clone();
        for i in 0..if ek[e] > 0 && p.len() > 1 { p.len() } else { 0 } {
            let (x, v) = (p[i], rr[ix(p[i])]);
            let (a, b) = (p[i.saturating_sub(3)], p[(i + 3).min(p.len() - 1)]);
            let n = (a.x - b.x).hypot(a.y - b.y);
            if v < 0. || x.x.fract() != 0.5 || x.y.fract() != 0.5 || n < 1e-9 {
                continue;
            }
            let (dx, dy) = ((a.y - b.y) / n, (b.x - a.x) / n);
            let (mut mo, mut ma) = (0., 0.);
            let g = ((v + 1.5) * 2.).ceil() as i32;
            for k in -g..=g {
                let k = k as f64 * 0.5;
                let (fx, fy) = (x.x + k * dx - 0.5, x.y + k * dy - 0.5);
                let (tx, ty) = (fx - fx.floor(), fy - fy.floor());
                let j = (fy.floor() + 4.) as usize * l + (fx.floor() + 4.) as usize;
                let c = |j: usize| f[j] as u8 as f64;
                let c = (c(j) * (1. - tx) + c(j + 1) * tx) * (1. - ty) + (c(j + l) * (1. - tx) + c(j + l + 1) * tx) * ty;
                mo += k * c;
                ma += c;
            }
            if ma > 0. {
                ex[e][i] = PointF64::new(x.x + mo / ma * dx, x.y + mo / ma * dy);
            }
        }
    }

    let mut lk = vec![N; ev.len()];
    let mut i = 0;
    while i < q.len() {
        let mut j = i;
        let mut v: Vec<PointF64> = vec![];
        while j < q.len() && ev[q[j]] == ev[q[i]] {
            let (a, x) = (q[j], nx[ev[q[j]]]);
            let (p, g) = (&ex[a / 2], (2. * nr[ev[a]]).max(4.));
            let n = p.len() - 1;
            let mut k = 1;
            while k < n && (p[if a % 2 == 0 { k } else { n - k }].x - x.x).hypot(p[if a % 2 == 0 { k } else { n - k }].y - x.y) < g {
                k += 1;
            }
            let b = p[if a % 2 == 0 { k } else { n - k }];
            let n = (b.x - x.x).hypot(b.y - x.y).max(1e-9);
            v.push(PointF64::new((b.x - x.x) / n, (b.y - x.y) / n));
            j += 1;
        }
        loop {
            let (mut n, mut a, mut b) = (std::f64::consts::FRAC_PI_4, N, N);
            for x in 0..v.len() {
                for y in x + 1..v.len() {
                    let k = (-(v[x].x * v[y].x + v[x].y * v[y].y)).clamp(-1., 1.).acos();
                    if lk[q[i + x]] == N && lk[q[i + y]] == N && k < n {
                        (n, a, b) = (k, q[i + x], q[i + y]);
                    }
                }
            }
            if a == N {
                break;
            }
            lk[a] = b;
            lk[b] = a;
        }
        i = j;
    }

    let mut sp: Vec<(Vec<PointF64>, bool, f64, f64, f64)> = vec![];
    c.fill(N);
    for i in 0..2 * ek.len() {
        let e = i % ek.len();
        let y = i >= ek.len();
        if ek[e] == 0 || !y && ev[2 * e] != N && lk[2 * e] != N && lk[2 * e + 1] != N {
            continue;
        }
        let mut a = if ev[2 * e] == N || y || lk[2 * e] == N { 2 * e } else { 2 * e + 1 };
        let mut n = if ev[a] == N { 2. * (ek[e] == 1) as u8 as f64 } else { (dg[ev[a]] == 1) as u8 as f64 };
        let (mut p, mut g): (Vec<PointF64>, f64) = (vec![], 0.);
        let o = ev[a] == N && ek[e] == 2 || y;
        loop {
            let mut v = std::mem::take(&mut ex[a / 2]);
            if a % 2 == 1 {
                v.reverse();
            }
            if p.len() > 1 && v.len() > 2 {
                p.pop();
            }
            p.extend_from_slice(&v[(g > 0.) as usize..]);
            g += er[a / 2];
            ek[a / 2] = 0;
            for &j in &eb[a / 2] {
                c[j] = sp.len();
            }
            a ^= 1;
            if ev[a] == N {
                break;
            }
            if lk[a] == N {
                n += (dg[ev[a]] == 1) as u8 as f64;
                break;
            }
            a = lk[a];
            if ek[a / 2] == 0 {
                break;
            }
        }
        sp.push((p, o, g, if y { 0. } else { n }, 0.));
    }
    z = near(l, &s);
    for i in 0..m {
        if f[i] && z[i] != N && c[z[i]] != N {
            sp[c[z[i]]].4 += 1.;
        }
    }

    let tol = params.simplify.unwrap_or(0.);
    for (q, o, g, n, a) in sp {
        let c = n * std::f64::consts::PI / 8.;
        let v = if c > 0. {
            (-g + (g * g + 4. * c * a).sqrt()) / (2. * c)
        } else if g > 0. {
            a / g
        } else {
            0.
        };
        let width = v.max(1.);
        let mut out: Vec<[PointF64; 4]> = vec![];
        if q.len() < 2 {
            out.push([q[0]; 4]);
        } else if !(tol > 0.) {
            for k in 1..q.len() {
                out.push([q[k - 1], q[k - 1], q[k], q[k]]);
            }
        } else {
            let g = width.max(3.);
            let mut p: Vec<PointF64> = vec![q[0]];
            for &x in &q[1..] {
                let y = p[p.len() - 1];
                if !((x.x - y.x).hypot(x.y - y.y) < 1e-9) {
                    p.push(x);
                }
            }
            if o && p.len() > 1 {
                p.pop();
            }
            let n = p.len();
            if n < 2 || o && n < 4 {
                continue;
            }
            let (mut ca, mut ct): (Vec<usize>, Vec<f64>) = (vec![], vec![]);
            for i in 0..n {
                let mut v = [PointF64::new(0., 0.); 2];
                let mut y = true;
                for b in 0..2 {
                    let (mut j, mut k) = (i, 0);
                    while k < n && (o || j != b * (n - 1)) && (p[j].x - p[i].x).hypot(p[j].y - p[i].y) < g {
                        j = (j + n - 1 + 2 * b) % n;
                        k += 1;
                    }
                    let (a, c) = if b == 0 { (p[i], p[j]) } else { (p[j], p[i]) };
                    let (a, c) = (a.x - c.x, a.y - c.y);
                    let k = a.hypot(c);
                    y &= (p[j].x - p[i].x).hypot(p[j].y - p[i].y) >= g;
                    v[b] = if k < 1e-12 { PointF64::new(0., 0.) } else { PointF64::new(a / k, c / k) };
                }
                let a = if y { v[0].dot(v[1]).clamp(-1., 1.).acos() } else { 0. };
                if a < f64::from(params.corner_threshold).to_radians() {
                    continue;
                }
                let k = ca.len();
                if k > 0 && (p[ca[k - 1]].x - p[i].x).hypot(p[ca[k - 1]].y - p[i].y) < g {
                    if a > ct[k - 1] {
                        ca[k - 1] = i;
                        ct[k - 1] = a;
                    }
                } else {
                    ca.push(i);
                    ct.push(a);
                }
            }
            let k = ca.len();
            if o && k > 1 && (p[ca[0]].x - p[ca[k - 1]].x).hypot(p[ca[0]].y - p[ca[k - 1]].y) < g {
                ca.remove(if ct[0] >= ct[k - 1] { k - 1 } else { 0 });
            }
            let y = o && ca.is_empty();
            let b = if o && !y { ca[0] } else { 0 };
            let mut cu = vec![0];
            for x in ca {
                if x > b && (o || x < n - 1) {
                    cu.push(x - b);
                }
            }
            cu.push(if o { n } else { n - 1 });
            for i in 1..cu.len() {
                let mut q: Vec<PointF64> = (cu[i - 1]..=cu[i]).map(|k| p[(b + k) % n]).collect();
                let m = q.len();
                for _ in 0..2 {
                    let v = q.clone();
                    for k in 0..m {
                        if !y && (k == 0 || k == m - 1) {
                            continue;
                        }
                        let (a, c) = if y { (v[(k + m - 2) % (m - 1)], v[(k + 1) % (m - 1)]) } else { (v[k - 1], v[k + 1]) };
                        q[k] = PointF64::new((a.x + 2. * v[k].x + c.x) / 4., (a.y + 2. * v[k].y + c.y) / 4.);
                    }
                }
                let mut tg: Vec<PointF64> = vec![];
                for k in 0..=m {
                    let (mut a, mut c) = (k % m, k % m);
                    let x = q[a];
                    if k < m {
                        while a > 0 && (q[a].x - x.x).hypot(q[a].y - x.y) < g {
                            a -= 1;
                        }
                        while c + 1 < m && (q[c].x - x.x).hypot(q[c].y - x.y) < g {
                            c += 1;
                        }
                    } else if y {
                        c = 1;
                        while c + 1 < m / 2 && (q[c].x - x.x).hypot(q[c].y - x.y) < g {
                            c += 1;
                        }
                        a = m - 1 - c;
                    }
                    let (a, c) = (q[c].x - q[a].x, q[c].y - q[a].y);
                    let v = a.hypot(c);
                    tg.push(if v < 1e-12 { PointF64::new(0., 0.) } else { PointF64::new(a / v, c / v) });
                }
                if y {
                    tg[0] = tg[m];
                    tg[m - 1] = tg[m];
                }
                let (mut kn, mut st, mut ph, mut ii, mut be) = (vec![0], vec![(0, m - 1)], 0, 0, 0);
                loop {
                    let (a, b);
                    if ph == 0 {
                        let Some(v) = st.pop() else {
                            (ph, ii, be) = (1, 1, kn.len());
                            continue;
                        };
                        (a, b) = v;
                    } else if ph == 1 {
                        if ii + 1 >= kn.len() {
                            (ph, ii, be) = if kn.len() == be { (2, 1, 0) } else { (1, 1, kn.len()) };
                            continue;
                        }
                        (a, b) = (kn[ii - 1], kn[ii + 1]);
                    } else {
                        if ii >= kn.len() {
                            break;
                        }
                        (a, b) = (kn[ii - 1], kn[ii]);
                    }
                    let (p, e, u0, u1) = (q[a], q[b], tg[a], tg[b] * -1.);
                    let sp = (p.x - e.x).hypot(p.y - e.y);
                    let (mut cc, mut er, mut wa) = ([p, p, e, e], 0., 0);
                    if b - a == 1 {
                        let k = sp / 3.;
                        cc[1] = PointF64::new(p.x + u0.x * k, p.y + u0.y * k);
                        cc[2] = PointF64::new(e.x + u1.x * k, e.y + u1.y * k);
                    } else {
                        let n = b - a + 1;
                        let mut u = vec![0.; n];
                        for k in 1..n {
                            u[k] = u[k - 1] + (q[a + k].x - q[a + k - 1].x).hypot(q[a + k].y - q[a + k - 1].y);
                        }
                        let v = f64::max(u[n - 1], 1e-12);
                        for k in 0..n {
                            u[k] /= v;
                        }
                        for it in 0..5 {
                            let (mut c0, mut c1, mut c2, mut x0, mut x1) = (0., 0., 0., 0., 0.);
                            for k in 0..n {
                                let (t, s) = (u[k], 1. - u[k]);
                                let (b0, b1, b2, b3) = (s * s * s, 3. * s * s * t, 3. * s * t * t, t * t * t);
                                let (a0, a1) = (u0 * b1, u1 * b2);
                                c0 += a0.dot(a0);
                                c1 += a0.dot(a1);
                                c2 += a1.dot(a1);
                                let x = q[a + k].x - (p.x * (b0 + b1) + e.x * (b2 + b3));
                                let y = q[a + k].y - (p.y * (b0 + b1) + e.y * (b2 + b3));
                                x0 += a0.x * x + a0.y * y;
                                x1 += a1.x * x + a1.y * y;
                            }
                            let v = c0 * c2 - c1 * c1;
                            let (mut j, mut k) = (0., 0.);
                            if f64::abs(v) > 1e-12 {
                                j = (x0 * c2 - x1 * c1) / v;
                                k = (c0 * x1 - c1 * x0) / v;
                            }
                            if j < 1e-6 * sp || k < 1e-6 * sp || j > sp || k > sp {
                                j = sp / 3.;
                                k = sp / 3.;
                            }
                            cc = [p, PointF64::new(p.x + u0.x * j, p.y + u0.y * j), PointF64::new(e.x + u1.x * k, e.y + u1.y * k), e];
                            er = 0.;
                            wa = n / 2;
                            let d: Vec<PointF64> = (0..3).map(|k| (cc[k + 1] - cc[k]) * 3.).collect();
                            let mut w = u.clone();
                            for k in 0..n {
                                let (t, s) = (u[k], 1. - u[k]);
                                let (b0, b1, b2, b3) = (s * s * s, 3. * s * s * t, 3. * s * t * t, t * t * t);
                                let x = b0 * cc[0].x + b1 * cc[1].x + b2 * cc[2].x + b3 * cc[3].x - q[a + k].x;
                                let y = b0 * cc[0].y + b1 * cc[1].y + b2 * cc[2].y + b3 * cc[3].y - q[a + k].y;
                                if k > 0 && k < n - 1 && x.hypot(y) > er {
                                    er = x.hypot(y);
                                    wa = k;
                                }
                                let vx = d[0].x * (s * s) + d[1].x * (2. * s * t) + d[2].x * (t * t);
                                let vy = d[0].y * (s * s) + d[1].y * (2. * s * t) + d[2].y * (t * t);
                                let ax = (d[1].x - d[0].x) * 2. * s + (d[2].x - d[1].x) * 2. * t;
                                let ay = (d[1].y - d[0].y) * 2. * s + (d[2].y - d[1].y) * 2. * t;
                                let v = vx * vx + vy * vy + (x * ax + y * ay);
                                if v.abs() >= 1e-12 {
                                    w[k] = (t - (x * vx + y * vy) / v).clamp(0., 1.);
                                }
                            }
                            if er <= tol || it == 0 && er >= 4. * tol {
                                break;
                            }
                            u = w;
                        }
                    }
                    if ph == 2 {
                        out.push(cc);
                        ii += 1;
                    } else if ph == 1 {
                        if er <= tol {
                            kn.remove(ii);
                        } else {
                            ii += 1;
                        }
                    } else if er <= tol || b - a < 2 {
                        kn.push(b);
                    } else {
                        let k = a + wa.clamp(1, b - a - 1);
                        st.push((k, b));
                        st.push((a, k));
                    }
                }
            }
        }
        if !out.is_empty() {
            paths.push(Path { curves: out, closed: o, width });
        }
    }
    paths
}
