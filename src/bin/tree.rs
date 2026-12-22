//! Joint search over row order, a/b swaps, tree shape and state sharing.
//! usage: tree WORDFILE SECONDS THREADS SEED MODE [LAYOUT]
//! MODE 0: fixed words; 1: row order and a<->b swaps (last row stays last; its a and c may swap).
//! Energy = decoder labels (distinct nodes - compatible pairs + missing reset). Total states = 93 + energy; the comparator is the node (B*), entered after a 1.
#[path = "../exact.rs"]
mod exact;
#[path = "../fast.rs"]
mod fast;
use std::sync::Mutex;
use std::time::{Duration, Instant};

const NN: usize = 1200;
const K: usize = 420; // hash-consed ids; 0..6 are leaves A B C Z * +
const NONE: u16 = u16::MAX;
fn code(c: u8) -> u16 { b"ABCZ*+".iter().position(|&x| x == c).unwrap() as u16 }
fn okl(v: u16) -> bool { v != 0 && v != 5 } // read on a 1
fn okr(v: u16) -> bool { v != 1 && v != 2 } // read on a 0

/// The controller finds the end of the address by scanning for a marker, starting in state 25 at cell 0.
/// A leaf is good if the scan never stops early for any bits that can stand below it.
struct Scan { up: Vec<u8>, tails: Vec<Vec<Vec<u8>>>, memo: Vec<Vec<std::sync::atomic::AtomicU8>>, tm: Vec<(i32, u16)> }
static SCAN: std::sync::OnceLock<Scan> = std::sync::OnceLock::new();
impl Scan {
    fn load(tm: &str) -> Scan {
        let bits = |s: &str| s.bytes().map(|b| b - b'0').collect::<Vec<u8>>();
        let f = std::fs::read_to_string("input/tails.txt").unwrap(); let mut l = f.lines(); let up = bits(&l.next().unwrap()[6..]);
        let tails = l.map(|x| x.split(' ').skip(1).map(|y| if y == "-" { vec![] } else { bits(y) }).collect()).collect();
        let tm = std::fs::read_to_string(tm).unwrap().lines().map(|l| { let f: Vec<&str> = l.split(' ').collect(); assert!(f[0].parse::<usize>().unwrap() > 65 || ![25, 28, 29, 30, 31, 45].contains(&f[0].parse::<usize>().unwrap()) || f[1] == f[2]); (if f[3] == "R" { 1 } else { -1 }, f[4].parse().unwrap()) }).collect();
        Scan { up, tails, memo: (0..6).map(|_| (0..1 << 22).map(|_| std::sync::atomic::AtomicU8::new(0)).collect()).collect(), tm }
    }
    fn good(&self, c: u16, path: u32, depth: usize) -> bool {
        use std::sync::atomic::Ordering::Relaxed;
        if depth >= 22 { return false; }
        let m = &self.memo[c as usize][1 << depth | path as usize]; let v = m.load(Relaxed); if v != 0 { return v == 1; }
        let ok = self.tails[c as usize].iter().all(|t| {
            let mut x = [1u8; 50]; x[30..].copy_from_slice(&self.up);
            if depth + t.len() > 29 { return false; }
            for i in 0..depth { x[29 - i] = (path >> (depth - 1 - i) & 1) as u8; }
            for (i, &b) in t.iter().enumerate() { x[29 - depth - i] = b; }
            let (mut q, mut j) = (25u16, 0i32);
            for _ in 0..400 { if q == 127 { return j == 39; } if j < 0 || j > 49 || ![25, 28, 29, 30, 31, 45, 65].contains(&q) { return false; }
                let (d, u) = self.tm[q as usize * 2 + x[j as usize] as usize]; j += d; q = u; }
            false });
        m.store(if ok { 1 } else { 2 }, Relaxed); ok
    }
}
/// Launch headers spelling ZC*+: 0 = (Z(C(*+))) and 1 = (Z((C*)+)) for address 342, 2 = ((Z(C*))+) for address 598.
fn hdr0() -> u8 { static H: std::sync::OnceLock<u8> = std::sync::OnceLock::new(); *H.get_or_init(|| std::env::var("HDR").map_or(0, |x| match x.as_str() { "598" => 2, "342b" => 1, _ => 0 })) }
struct Rng(u64);
impl Rng {
    fn n(&mut self, m: usize) -> usize { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; ((self.0 >> 11) % m as u64) as usize }
    fn f(&mut self) -> f64 { self.n(1 << 30) as f64 / (1u64 << 30) as f64 }
}
/// Nodes 0..n are leaves in order; others internal. ch = [read 0, read 1].
#[derive(Clone)]
struct T { n: usize, val: Vec<u16>, ch: Vec<[u16; 2]>, par: Vec<u16>, lo: Vec<u16>, hi: Vec<u16>, root: u16, ord: Vec<(u8, u8)> }

struct Ev { ids: Vec<[u16; 2]>, inc: Vec<u8>, of: Vec<u16>, tab: Vec<(u32, u16)>, partner: Vec<u16>, rel: Vec<Vec<u16>>, touched: Vec<usize>,
    conf: Vec<(u16, u16, u8)>, pairs: Vec<(u16, u16)>, hdr: u8, root: u16, head: u16, cmp: u16, rsn: Vec<(u16, u16)>, hs: Vec<u64>, wrong: usize }
impl Ev {
    fn new() -> Ev { Ev { ids: vec![], inc: vec![], of: vec![0; NN], tab: vec![(u32::MAX, 0); 4096], partner: vec![], rel: vec![vec![]; 2 * K * K], touched: vec![], conf: vec![], pairs: vec![], hdr: hdr0(), root: 0, head: 0, cmp: 0, rsn: vec![], hs: vec![], wrong: 0 } }
    fn cons(&mut self, a: u16, b: u16) -> u16 {
        let key = (a as u32) << 16 | b as u32;
        let mut h = (key.wrapping_mul(2654435761) >> 20) as usize;
        loop {
            if self.tab[h].0 == key { return self.tab[h].1; }
            if self.tab[h].0 == u32::MAX { let i = self.ids.len() as u16; self.tab[h] = (key, i); self.ids.push([a, b]); self.inc.push(0); return i; }
            h = (h + 1) & 4095;
        }
    }
    fn direct(&self, x: u16, b: usize) -> bool {
        let p = self.partner[x as usize];
        p == NONE || self.ids[p as usize][b] == self.ids[x as usize][b]
    }
    fn relay(&self, u: u16, v: u16, b: usize) -> Option<u16> {
        self.rel[(u as usize * K + v as usize) * 2 + b].iter().copied().find(|&w| {
            let [c0, c1] = self.ids[w as usize];
            self.direct(w, 0) && self.direct(w, 1) && self.direct(c0, b) && self.direct(c1, b)
        })
    }
    fn hashes(&mut self) { self.hs.clear(); for i in 0..self.ids.len() { let v = if i < 6 { (i as u64 + 1).wrapping_mul(0x9E3779B97F4A7C15) } else { let [a, b] = self.ids[i]; (self.hs[a as usize].rotate_left(17) ^ self.hs[b as usize].wrapping_mul(0xD6E8FEB86659FD93)).wrapping_mul(0xA0761D6478BD642F) ^ 0x5555 }; self.hs.push(v ^ v >> 29); } }
    fn reset(&self) -> bool {
        self.rsn.iter().any(|&(w, b)| self.direct(w, 0) && self.direct(w, 1) && self.direct(b, 1))
    }
    fn valid(&self) -> bool { self.conf.iter().all(|&(u, v, b)| self.relay(u, v, b as usize).is_some()) }
    /// Try to add the pair x (incoming 0) with y (incoming 1).
    fn add(&mut self, x: u16, y: u16, rs: bool) -> bool {
        let k = self.conf.len();
        for b in 0..2 { let (u, v) = (self.ids[x as usize][b], self.ids[y as usize][b]); if u != v { self.conf.push((u, v, b as u8)); } }
        self.partner[x as usize] = y; self.partner[y as usize] = x;
        if self.valid() && (!rs || self.reset()) { self.pairs.push((x, y)); return true; }
        self.partner[x as usize] = NONE; self.partner[y as usize] = NONE; self.conf.truncate(k);
        false
    }
    fn drop(&mut self, i: usize) {
        let (x, y) = self.pairs.swap_remove(i);
        self.partner[x as usize] = NONE; self.partner[y as usize] = NONE;
        self.conf.clear();
        for &(x, y) in &self.pairs { for b in 0..2 { let (u, v) = (self.ids[x as usize][b], self.ids[y as usize][b]); if u != v { self.conf.push((u, v, b as u8)); } } }
    }
    fn build(&mut self, t: &T) {
        for e in self.tab.iter_mut() { e.0 = u32::MAX; }
        self.ids.clear(); self.inc.clear();
        for _ in 0..6 { self.ids.push([NONE, NONE]); self.inc.push(0); }
        fn go(e: &mut Ev, t: &T, i: u16, w: u32, d: usize) -> u16 {
            let r = if (i as usize) < t.n { let v = t.val[i as usize]; if !SCAN.get().unwrap().good(v, w, d) { e.wrong += 1; } v } else { let [a, b] = t.ch[i as usize]; let a = go(e, t, a, w << 1, d + 1); let b = go(e, t, b, w << 1 | 1, d + 1); let r = e.cons(a, b); e.inc[a as usize] |= 1; e.inc[b as usize] |= 2; r };
            e.of[i as usize] = r; r
        }
        self.wrong = 0; let r = go(self, t, t.root, 0, 0); self.inc[r as usize] |= 1; self.root = r;
        let (sp, c, h) = match self.hdr { 0 => { let sp = self.cons(5, 4); let c = self.cons(sp, 2); (sp, c, self.cons(c, 3)) } 1 => { let sp = self.cons(4, 2); let c = self.cons(5, sp); (sp, c, self.cons(c, 3)) } _ => { let sp = self.cons(4, 2); let c = self.cons(sp, 3); (sp, c, self.cons(5, c)) } }; self.head = h;
        let k = self.cons(4, 1); self.cmp = k; self.inc[k as usize] |= 2;
        for (p, q) in match self.hdr { 0 => [(5u16, 1u8), (4, 2), (sp, 1), (2, 2), (c, 1), (3, 2), (h, 2)], 1 => [(5u16, 1u8), (4, 1), (sp, 2), (2, 2), (c, 1), (3, 2), (h, 2)], _ => [(5u16, 1u8), (4, 1), (sp, 1), (2, 2), (c, 2), (3, 2), (h, 2)] } { self.inc[p as usize] |= q; }
        for &i in &self.touched { self.rel[i].clear(); } self.touched.clear();
        for w in 6..self.ids.len() { let [a, b] = self.ids[w];
            if a >= 6 && b >= 6 { for s in 0..2 {
                let i = (self.ids[a as usize][s] as usize * K + self.ids[b as usize][s] as usize) * 2 + s;
                if self.rel[i].is_empty() { self.touched.push(i); } self.rel[i].push(w as u16); } } }
        self.rsn = (6..self.ids.len()).filter(|&w| { let [a, b] = self.ids[w]; a == 4 && b >= 6 && self.ids[b as usize][1] == 3 }).map(|w| (w as u16, self.ids[w][1])).collect();
        self.partner.clear(); self.partner.resize(self.ids.len(), NONE); self.pairs.clear(); self.conf.clear();
    }
    fn cands(&self) -> Vec<(u8, u16, u16)> {
        let z: Vec<u16> = (6..self.ids.len() as u16).filter(|&i| self.inc[i as usize] == 1).collect();
        let o: Vec<u16> = (6..self.ids.len() as u16).filter(|&i| self.inc[i as usize] == 2).collect();
        let mut c = vec![];
        let mut by = vec![[0u64; 4]; 2 * self.ids.len()]; // which y (index in o) has child c on side s
        for (i, &y) in o.iter().enumerate() { for s in 0..2 { by[self.ids[y as usize][s] as usize * 2 + s][i / 64] |= 1 << (i % 64); } }
        let mut reach = vec![[0u64; 4]; 2 * self.ids.len()]; // y whose child on side s is reachable from c by equality or relay
        for c in 0..2 * self.ids.len() { reach[c] = by[c]; }
        for &i in &self.touched { let (s, uv) = (i & 1, i / 2); let (u, v) = (uv / K, uv % K); for q in 0..4 { let z = by[v * 2 + s][q]; reach[u * 2 + s][q] |= z; } }
        for &x in &z { let a = self.ids[x as usize]; for q in 0..4 {
            let mut w = reach[a[0] as usize * 2][q] & reach[a[1] as usize * 2 + 1][q];
            while w != 0 { let i = q * 64 + w.trailing_zeros() as usize; w &= w - 1; let y = o[i]; let b = self.ids[y as usize];
                c.push(((a[0] != b[0]) as u8 + (a[1] != b[1]) as u8, x, y)); } } }
        c
    }
    fn energy(&mut self, t: &T, r: &mut Rng, extra: usize) -> i32 { self.energy_cap(t, r, extra, usize::MAX) }
    fn energy_cap(&mut self, t: &T, r: &mut Rng, extra: usize, cap: usize) -> i32 {
        self.build(t);
        if self.ids.len() > cap { return 999; }
        if self.ids.len() >= K { return 999; }
        let mut c = self.cands();
        for i in (1..c.len()).rev() { c.swap(i, r.n(i + 1)); }
        c.sort_by_key(|x| x.0);
        let rs = self.reset();
        let d = self.ids.len() as i32 - 6 + !rs as i32;
        for &(_, x, y) in &c { if self.partner[x as usize] == NONE && self.partner[y as usize] == NONE { self.add(x, y, rs); } }
        let mut best = self.pairs.clone();
        for _ in 0..extra {
            // Kick: remove a few pairs, refill in random order.
            for _ in 0..1 + r.n(3) { if !self.pairs.is_empty() { let i = r.n(self.pairs.len()); self.drop(i); } }
            let s = r.n(c.len().max(1));
            for j in 0..c.len() { let (_, x, y) = c[(j + s) % c.len()]; if self.partner[x as usize] == NONE && self.partner[y as usize] == NONE { self.add(x, y, rs); } }
            if self.pairs.len() >= best.len() { best = self.pairs.clone(); }
            else if self.pairs.len() + 1 < best.len() || r.n(4) == 0 {
                while !self.pairs.is_empty() { let l = self.pairs.len() - 1; self.drop(l); }
                for &(x, y) in &best { self.add(x, y, rs); }
            }
        }
        d - best.len() as i32
    }
}

impl T {
    fn fix(&mut self, i: u16) { let [a, b] = self.ch[i as usize]; self.par[a as usize] = i; self.par[b as usize] = i; self.lo[i as usize] = self.lo[b as usize]; self.hi[i as usize] = self.hi[a as usize]; }
    fn legal(&self, one: u16, zero: u16) -> bool { (one as usize >= self.n || okl(self.val[one as usize])) && (zero as usize >= self.n || okr(self.val[zero as usize])) }
    /// Join a forest (in order) into one tree with the given spare internal nodes.
    fn join(&mut self, mut f: Vec<u16>, spare: &[u16], known: &dyn Fn(u16, u16) -> bool, r: &mut Rng) -> Option<u16> {
        let mut k = 0;
        while f.len() > 1 {
            let mut c = vec![]; let mut g = vec![];
            for i in 0..f.len() - 1 { if self.legal(f[i], f[i + 1]) { c.push(i); if known(f[i], f[i + 1]) { g.push(i); } } }
            if c.is_empty() { return None; }
            let i = if !g.is_empty() && r.n(8) > 0 { g[r.n(g.len())] } else { c[r.n(c.len())] };
            let s = spare[k]; k += 1;
            self.ch[s as usize] = [f[i + 1], f[i]]; self.fix(s);
            f[i] = s; f.remove(i + 1);
        }
        Some(f[0])
    }
    fn hang(&mut self, m: u16, p: u16, x: u16) { // put x where m was under p
        if p == NONE { self.root = x; self.par[x as usize] = NONE; return; }
        let s = (self.ch[p as usize][1] == m) as usize;
        self.ch[p as usize][s] = x; self.par[x as usize] = p;
    }
    fn rotate(&mut self, r: &mut Rng) -> bool {
        let i = (self.n + r.n(self.n - 1)) as u16; let s = r.n(2);
        let c = self.ch[i as usize][s]; if (c as usize) < self.n { return false; }
        let (o, inner, outer) = (self.ch[i as usize][1 - s], self.ch[c as usize][1 - s], self.ch[c as usize][s]);
        // i=(o,c) with c=(inner,outer) becomes i=((o,inner),outer) on side s
        let ok = if s == 1 { self.legal(inner, o) && self.legal(outer, c) } else { self.legal(o, inner) && self.legal(c, outer) };
        if !ok { return false; }
        self.ch[c as usize][1 - s] = o; self.ch[c as usize][s] = inner; self.fix(c);
        self.ch[i as usize][1 - s] = c; self.ch[i as usize][s] = outer; self.fix(i);
        true
    }
    /// Reparse another occurrence of some phrase in the same shape.
    fn copy(&mut self, ev: &Ev, r: &mut Rng) -> bool {
        let u = (self.n + r.n(self.n - 1)) as usize; let (a, l) = (self.lo_first(u), self.hi[u] as usize + 1 - self.lo_first(u));
        if l > 60 { return false; }
        let mut occ = vec![];
        for j in 0..=self.n - l { if (j + l <= a || j >= a + l) && self.val[j..j + l] == self.val[a..a + l] && !self.is_node(j, j + l - 1, ev, ev.of[u]) { occ.push(j); } }
        if occ.is_empty() { return false; }
        let j = occ[r.n(occ.len())]; let e = j + l - 1;
        let mut m = j as u16; while self.lo_first(m as usize) > j || (self.hi[m as usize] as usize) < e { m = self.par[m as usize]; }
        let p = self.par[m as usize];
        let (mut left, mut right, mut spare) = (vec![], vec![], vec![]);
        fn cut(t: &T, i: u16, j: usize, e: usize, l: &mut Vec<u16>, r: &mut Vec<u16>, s: &mut Vec<u16>) {
            let (a, b) = (t.lo_first(i as usize), t.hi[i as usize] as usize);
            if b < j { l.push(i); return; } if a > e { r.push(i); return; }
            if (i as usize) < t.n { return; }
            s.push(i); cut(t, t.ch[i as usize][1], j, e, l, r, s); cut(t, t.ch[i as usize][0], j, e, l, r, s);
        }
        cut(self, m, j, e, &mut left, &mut right, &mut spare);
        let mut k = 0;
        fn clone(t: &mut T, u: u16, d: isize, sp: &[u16], k: &mut usize) -> u16 {
            if (u as usize) < t.n { return (u as isize + d) as u16; }
            let [z, o] = t.ch[u as usize]; let z = clone(t, z, d, sp, k); let o = clone(t, o, d, sp, k);
            let s = sp[*k]; *k += 1; t.ch[s as usize] = [z, o]; t.fix(s); s
        }
        let x = clone(self, u as u16, j as isize - a as isize, &spare, &mut k);
        let mut f = left; f.push(x); f.extend(right);
        match self.join(f, &spare[k..], &|_, _| false, r) { Some(y) => { self.hang(m, p, y); true } None => false }
    }
    fn lo_first(&self, i: usize) -> usize { self.lo[i] as usize }
    fn is_node(&self, a: usize, b: usize, ev: &Ev, id: u16) -> bool {
        let mut m = a; while (self.hi[m] as usize) < b && self.lo[m] as usize == a { if self.par[m] == NONE { return false; } m = self.par[m] as usize; }
        self.lo[m] as usize == a && self.hi[m] as usize == b && ev.of[m] == id
    }
}
type Rows = Vec<Vec<Vec<u16>>>; // rows[r][variant]
fn make(rows: &Rows, ord: Vec<(u8, u8)>, r: &mut Rng, old: Option<(&T, &Ev)>) -> Option<T> {
    let mut val = vec![]; let mut st = vec![];
    for &(a, v) in &ord { st.push(val.len()); val.extend(rows[a as usize][v as usize].iter()); }
    let n = val.len();
    let mut t = T { n, val, ch: vec![[NONE; 2]; 2 * n - 1], par: vec![NONE; 2 * n - 1], lo: vec![0; 2 * n - 1], hi: vec![0; 2 * n - 1], root: 0, ord };
    for i in 0..n { t.lo[i] = i as u16; t.hi[i] = i as u16; }
    let mut next = n; let mut f: Vec<u16> = vec![]; let mut old_pairs = std::collections::HashSet::new(); let mut idof = vec![NONE; 2 * n - 1];
    for i in 0..n { idof[i] = t.val[i]; }
    if let Some((o, ev)) = old {
        for w in 6..ev.ids.len() { old_pairs.insert((ev.ids[w][1], ev.ids[w][0])); }
        let mut os = vec![0; rows.len()]; let mut p = 0;
        for &(a, v) in &o.ord { os[a as usize] = p; p += rows[a as usize][v as usize].len(); }
        for (z, &(a, v)) in t.ord.clone().iter().enumerate() {
            let len = rows[a as usize][v as usize].len(); let (s, q) = (st[z], os[a as usize]);
            let mut i = 0;
            while i < len {
                let mut l = 0; while i + l < len && t.val[s + i + l] == o.val[q + i + l] { l += 1; }
                if l == 0 { f.push((s + i) as u16); i += 1; continue; }
                let mut m = q + i;
                while o.par[m] != NONE { let p = o.par[m] as usize; if o.lo[p] as usize != q + i || o.hi[p] as usize >= q + i + l { break; } m = p; }
                fn cp(t: &mut T, o: &T, u: u16, d: isize, next: &mut usize, id: &mut [u16], ev: &Ev) -> u16 {
                    if (u as usize) < o.n { return (u as isize + d) as u16; }
                    let [z, w] = o.ch[u as usize]; let z = cp(t, o, z, d, next, id, ev); let w = cp(t, o, w, d, next, id, ev);
                    let s = *next; *next += 1; t.ch[s] = [z, w]; t.fix(s as u16); id[s] = ev.of[u as usize]; s as u16
                }
                let x = cp(&mut t, o, m as u16, (s + i) as isize - (q + i) as isize, &mut next, &mut idof, ev);
                i += o.hi[m] as usize + 1 - (q + i); f.push(x);
            }
        }
    } else { f = (0..n as u16).collect(); }
    let spare: Vec<u16> = (next as u16..(2 * n - 1) as u16).collect();
    let known = |a: u16, b: u16| { let (x, y) = (idof[a as usize], idof[b as usize]); x != NONE && y != NONE && old_pairs.contains(&(x, y)) };
    let root = t.join(f, &spare, &known, r)?; t.root = root; t.par[root as usize] = NONE; Some(t)
}
fn show(t: &T, i: u16) -> String { if (i as usize) < t.n { return (b"ABCZ*+"[t.val[i as usize] as usize] as char).to_string(); } format!("({}{})", show(t, t.ch[i as usize][1]), show(t, t.ch[i as usize][0])) }
fn parse(t: &mut T, s: &[u8]) { // fixed words, layout tree
    fn go(t: &mut T, s: &[u8], p: &mut usize, leaf: &mut usize, next: &mut usize) -> u16 {
        if s[*p] == b'(' { *p += 1; let a = go(t, s, p, leaf, next); let b = go(t, s, p, leaf, next); assert!(s[*p] == b')'); *p += 1;
            let k = *next; *next += 1; t.ch[k] = [b, a]; t.fix(k as u16); k as u16 }
        else { assert_eq!(code(s[*p]), t.val[*leaf]); *p += 1; *leaf += 1; *leaf as u16 - 1 }
    }
    let (mut p, mut l, mut n) = (0, 0, t.n); let r = go(t, s, &mut p, &mut l, &mut n); t.root = r; t.par[r as usize] = NONE;
}
/// Modes 2 and 3: start from the wiring stored in the layout file. Mode 2 keeps the tree, mode 3 also changes it
/// and adapts the current wiring to the new tree instead of building one from nothing.
fn wired(path: &str, rows: &Rows, start: &(dyn Fn(&mut Rng) -> T + Sync), secs: u64, thr: usize, seed: u64, mode: usize) {
    let f: Vec<String> = std::fs::read_to_string(path).unwrap().split_whitespace().map(|x| x.to_string()).collect();
    let num = |i: usize| f[i].parse::<i32>().unwrap(); let w: Vec<i32> = (7..f.len()).map(num).collect();
    let t0 = Instant::now(); let end = t0 + Duration::from_secs(secs); let glob = Mutex::new((900i32, 0usize));
    let pool: Mutex<Vec<(T, exact::Wiring, bool, u8)>> = Mutex::new(vec![]);
    std::thread::scope(|sc| for th in 0..thr { let (w, glob, pool) = (&w, &glob, &pool); let (en, hd, rs0, sh) = (num(3) as u16, num(4) as u16, num(5) as u16, f[6].trim_start_matches("shared:").parse::<u16>().ok()); sc.spawn(move || {
        let mut r = Rng((seed * 1000 + th as u64 + 1).wrapping_mul(0x9E3779B97F4A7C15)); for _ in 0..20 { r.n(2); }
        let mut t = start(&mut r); let mut ev = Ev::new(); ev.build(&t); ev.hashes();
        let mut px = exact::Px::new(&ev, ev.root, ev.head, if sh.is_some() { ev.cmp } else { NONE });
        assert!(px.import(en, hd, rs0, sh, w), "cannot read the wiring"); let ok = px.valid(); if th == 0 { println!("wiring read, {} states used, valid {ok}, false markers {}", px.wiring().0.len(), ev.wrong); } assert!(ok);
        let wr0 = ev.wrong; let mut cm = th % 2 == 1; let id: Vec<u16> = (0..ev.ids.len() as u16).collect(); let mut wi = px.wiring();
        if cm != sh.is_some() { px = exact::Px::new(&ev, ev.root, ev.head, if cm { ev.cmp } else { NONE }); wi = px.adapt(&wi, &id, &mut r).unwrap(); }
        let rounds = if mode == 2 { 400 } else { 6 }; let mut e = px.solve_from(&mut r, rounds, &[], Some(&wi)).0; wi = px.wiring(); let e0 = e; let wt = [0.0, 0.05, 0.1, 0.15][th % 4]; let mut ro = px.roles() as f64;
        let mut tmp = Ev::new(); let (mut it, mut acc, mut low) = (0u64, 0u64, e); let temp = [0.2, 0.3, 0.25, 0.35, 0.15, 0.28][th % 6];
        while Instant::now() < end {
            it += 1;
            if it % 3000 == 0 && r.n(2) == 0 { let g = pool.lock().unwrap(); if !g.is_empty() { let x = g[r.n(g.len())].clone(); drop(g); t = x.0; wi = x.1; cm = x.2; ev.hdr = x.3; ev.build(&t); ev.hashes(); e = glob.lock().unwrap().0; ro = exact::Px::new(&ev, ev.root, ev.head, if cm { ev.cmp } else { NONE }).roles() as f64; } }
            let mut t2 = t.clone();
            if mode == 4 && r.n(100) < 5 { let nr = rows.len(); let mut o = t.ord.clone(); let k = nr - 1;
                match r.n(4) { 0 | 1 => { let i = r.n(nr); o[i].1 ^= 1; } 2 => { let (i, j) = (r.n(k), r.n(k)); o.swap(i, j); } _ => { let x = o.remove(r.n(k)); o.insert(r.n(k), x); } }
                match make(rows, o, &mut r, Some((&t, &ev))) { Some(x) => t2 = x, None => continue } }
            else if mode >= 3 { if r.n(100) < 45 { if !t2.copy(&ev, &mut r) { continue; } } else { if !t2.rotate(&mut r) { continue; } if r.n(3) == 0 { t2.rotate(&mut r); } } }
            tmp.hdr = if ev.hdr < 2 && r.n(200) == 0 { 1 - ev.hdr } else { ev.hdr };
            tmp.build(&t2); if tmp.wrong > wr0 || tmp.ids.len() > ev.ids.len() + 4 { continue; } tmp.hashes();
            let pos: std::collections::HashMap<u64, u16> = tmp.hs.iter().enumerate().map(|(i, &h)| (h, i as u16)).collect();
            let map: Vec<u16> = ev.hs.iter().enumerate().map(|(i, h)| if i < 6 { i as u16 } else { pos.get(h).copied().unwrap_or(NONE) }).collect();
            let cm2 = if r.n(300) == 0 { !cm } else { cm }; let mut px = exact::Px::new(&tmp, tmp.root, tmp.head, if cm2 { tmp.cmp } else { NONE });
            let Some(w2) = px.adapt(&wi, &map, &mut r) else { continue };
            let mut e2 = px.solve_from(&mut r, if mode == 2 { 400 } else { 3 }, &[], Some(&w2)).0;
            if mode >= 3 && e2 <= e + 1 { let w3 = px.wiring(); e2 = px.solve_from(&mut r, 12, &[], Some(&w3)).0; }
            let ro2 = px.roles() as f64; let de = (e - e2) as f64 + wt * (ro - ro2);
            if de >= 0.0 || r.f() < (de / temp).exp() { acc += 1; ro = ro2; t = t2; e = e2; cm = cm2; wi = px.wiring(); std::mem::swap(&mut ev, &mut tmp); if e < low { low = e; }
                let mut g = glob.lock().unwrap(); if e > g.0 { continue; }
                assert!(px.valid());
                if e < g.0 { *g = (e, 0); pool.lock().unwrap().clear(); println!("{:6.1}s thread {th}: labels {e} -> {} states, distinct nodes {}, header {}, comparator role {cm}", t0.elapsed().as_secs_f32(), e + 93, ev.ids.len() - 6, ev.hdr); }
                { let mut p = pool.lock().unwrap(); let x = (t.clone(), wi.clone(), cm, ev.hdr); if p.len() < 300 { p.push(x); } else { let i = r.n(300); p[i] = x; } }
                if g.1 < 40 { g.1 += 1; let o: String = t.ord.iter().map(|x| format!("{}.{},", x.0, x.1)).collect(); let (en, hd, rs, w, c) = px.wires();
                    std::fs::write(format!("out/W{}_m{mode}_s{seed}_{}.layout", e + 93, g.1), format!("{o} {} {} {en} {hd} {rs} {} {}\n", show(&t, t.root), e, if c < 0 { "-1".to_string() } else { format!("shared:{c}") }, w.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" "))).unwrap(); }
            }
        }
        if th < 2 { println!("thread {th}: start {e0}, tries {it}, accepted {acc}, best {low}"); }
    }); });
    let g = glob.lock().unwrap().0; println!("best labels {g} -> {} states", g + 93);
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let _ = SCAN.set(Scan::load("input/Z191.tm"));
    let words: Vec<String> = std::fs::read_to_string(&a[1]).unwrap().split_whitespace().map(|s| s.to_string()).collect();
    let (secs, thr, seed, mode): (u64, usize, u64, usize) = (a[2].parse().unwrap(), a[3].parse().unwrap(), a[4].parse().unwrap(), a[5].parse().unwrap());
    let nr = words.len();
    let rows: Rows = words.iter().enumerate().map(|(i, w)| {
        let v: Vec<u16> = w.bytes().map(code).collect();
        let (p, q) = if i + 1 == nr { (0u16, 2u16) } else { (0, 1) };
        let sw: Vec<u16> = v.iter().map(|&x| if x == p { q } else if x == q { p } else { x }).collect();
        if mode == 1 || mode == 4 { vec![v, sw] } else { vec![v] }
    }).collect();
    let id: Vec<(u8, u8)> = (0..nr as u8).map(|i| (i, 0)).collect();
    let id: Vec<(u8, u8)> = a.get(6).map_or(id, |p| std::fs::read_to_string(p).unwrap().split_whitespace().next().unwrap().split(',').filter(|x| !x.is_empty()).map(|x| { let (i, v) = x.split_once('.').unwrap(); (i.parse().unwrap(), v.parse().unwrap()) }).collect());
    let layout = a.get(6).map(|p| std::fs::read_to_string(p).unwrap().split_whitespace().nth(1).unwrap().to_string());
    let start = |r: &mut Rng| -> T { loop { if let Some(mut t) = make(&rows, id.clone(), r, None) { if let Some(l) = &layout { parse(&mut t, l.as_bytes()); } return t; } } };
    if layout.is_some() && mode < 2 { let mut r = Rng(99); let t = start(&mut r); let mut e = Ev::new();
        let q = e.energy(&t, &mut r, 0); let q2 = e.energy(&t, &mut r, 20000);
        let mut px = exact::Px::new(&e, e.root, e.head, e.cmp); let t1 = Instant::now();
        if let Ok(f) = std::fs::read_to_string(std::env::var("PAIRS").unwrap_or_default()) {
            let find = |e: &Ev, s: &str| -> u16 { fn g(e: &Ev, s: &[u8], p: &mut usize) -> u16 { if s[*p] == b'(' { *p += 1; let a = g(e, s, p); let b = g(e, s, p); *p += 1; (6..e.ids.len()).find(|&i| e.ids[i] == [b, a]).unwrap() as u16 } else { *p += 1; code(s[*p - 1]) } } g(e, s.as_bytes(), &mut 0) };
            let ps: Vec<(u16, u16)> = f.lines().map(|l| { let (a, b) = l.split_once(' ').unwrap(); (find(&e, a), find(&e, b)) }).collect();
            for _ in 0..3 { let (q, sol) = px.solve(&mut r, 1, &ps); let miss: Vec<_> = f.lines().zip(&ps).filter(|(_, p)| !sol.st.contains(&[p.0, p.1])).map(|x| x.0).collect(); println!("seeded: {q}, missing {miss:?}"); }
        }
        for k in [1, 50, 3000, 20000] { let (q, _) = px.solve(&mut r, k, &e.pairs.clone()); println!("exact sharing, {k} rounds: {q} labels, {:.2}s", t1.elapsed().as_secs_f32()); }
        { let mut f = fast::Fx::new(); let t1 = Instant::now(); let v: Vec<i32> = (0..200).map(|_| f.energy(&e, &[], &mut r)).collect(); println!("fast: best {} worst {}, {:.2} ms each", v.iter().min().unwrap(), v.iter().max().unwrap(), t1.elapsed().as_secs_f32() * 5.0); }
        println!("layout: false markers {}, distinct nodes {}, quick energy {q}, polished {q2} -> {} states", e.wrong, e.ids.len() - 6, q2 + 93); }
    if mode >= 2 { return wired(&a[6], &rows, &start, secs, thr, seed, mode); }
    let fresh = layout.is_none(); let soft = std::env::var("SOFT").is_ok(); // SOFT: the starting tree may contain false markers
    let glob = Mutex::new((900i32, 0usize)); let pool: Mutex<Vec<T>> = Mutex::new(vec![]); let t0 = Instant::now(); let end = t0 + Duration::from_secs(secs);
    std::thread::scope(|sc| for th in 0..thr { let (rows, glob, start, pool) = (&rows, &glob, &start, &pool); sc.spawn(move || {
        let mut r = Rng((seed * 1000 + th as u64 + 1).wrapping_mul(0x9E3779B97F4A7C15)); for _ in 0..20 { r.n(2); }
        let (mut ev, mut fx) = (Ev::new(), fast::Fx::new()); let mut t = start(&mut r); let mut hp: Vec<(u64, u64)> = vec![];
        let mut score = |t: &T, ev: &mut Ev, hp: &[(u64, u64)], r: &mut Rng, cap: usize| -> Option<(i32, Vec<(u64, u64)>)> {
            ev.build(t); if ev.ids.len() > cap || !fresh && !soft && ev.wrong > 0 { return None; } ev.hashes();
            let pos: std::collections::HashMap<u64, u16> = ev.hs.iter().enumerate().map(|(i, &h)| (h, i as u16)).collect();
            let seeds: Vec<(u16, u16)> = hp.iter().filter_map(|p| Some((*pos.get(&p.0)?, *pos.get(&p.1)?))).collect();
            let q = fx.energy(ev, &seeds, r) + 2 * ev.wrong as i32; Some((q, fx.pairs.iter().map(|&(x, y)| (ev.hs[x as usize], ev.hs[y as usize])).collect())) };
        let (mut e, p) = score(&t, &mut ev, &hp, &mut r, 9999).unwrap(); hp = p; let mut tmp = Ev::new();
        let mut it = 0u64; let mut seen = std::collections::HashSet::new(); let mut low = 900; let mut exacts = 0u64;
        while it & 63 != 0 || Instant::now() < end {
            it += 1;
            let el = t0.elapsed().as_secs_f64(); let cool = [0.18, 0.22, 0.26, 0.30, 0.35, 0.42][th % 6];
            let temp = if fresh { let f = el / (secs as f64 * 0.7); if f < 1.0 { 1.5 * (cool / 1.5f64).powf(f) } else { cool } } else { cool };
            if it % 20_000 == 0 && r.n(2) == 0 { let g = pool.lock().unwrap(); if !g.is_empty() { t = g[r.n(g.len())].clone(); drop(g); let (a, p) = score(&t, &mut ev, &[], &mut r, 9999).unwrap(); e = a; hp = p; } }
            let m = r.n(100);
            let t2 = if m < 4 && mode == 1 {
                let mut o = t.ord.clone(); let k = nr - 1;
                match r.n(4) { 0 | 1 => { let i = r.n(nr); o[i].1 ^= 1; } 2 => { let (i, j) = (r.n(k), r.n(k)); o.swap(i, j); } _ => { let x = o.remove(r.n(k)); o.insert(r.n(k), x); } }
                match make(rows, o, &mut r, Some((&t, &ev))) { Some(x) => x, None => continue }
            } else { let mut x = t.clone(); if m < 45 { if !x.copy(&ev, &mut r) { continue; } } else { if !x.rotate(&mut r) { continue; } if r.n(3) == 0 { x.rotate(&mut r); } } x };
            let Some((e2, p2)) = score(&t2, &mut tmp, &hp, &mut r, ev.ids.len() + if fresh { 8 } else { 4 }) else { continue };
            if e2 <= e || r.f() < ((e - e2) as f64 / temp).exp() {
                t = t2; e = e2; hp = p2; std::mem::swap(&mut ev, &mut tmp);
                if ev.wrong > 0 { continue; } if e < low { low = e; }
                let b = glob.lock().unwrap().0;
                if e <= b + 1 && e <= low + 1 && (e <= b || r.n(4) == 0) { let s = show(&t, t.root); if seen.insert(s.clone()) {
                    let mut px = exact::Px::new(&ev, ev.root, ev.head, ev.cmp); exacts += 1;
                    let pos: std::collections::HashMap<u64, u16> = ev.hs.iter().enumerate().map(|(i, &h)| (h, i as u16)).collect();
                    let ps: Vec<(u16, u16)> = hp.iter().map(|p| (pos[&p.0], pos[&p.1])).collect();
                    let (q, _) = px.solve(&mut r, if e <= b { 40 } else { 15 }, &ps);
                    if q <= b { let mut g = glob.lock().unwrap();
                        if q < g.0 { g.0 = q; g.1 = 0; pool.lock().unwrap().clear(); println!("{:6.1}s thread {th}: exact labels {q} -> {} states, distinct nodes {}, fast {e}", t0.elapsed().as_secs_f32(), q + 93, ev.ids.len() - 6); }
                        if q <= g.0 { let mut p = pool.lock().unwrap(); if p.len() < 400 { p.push(t.clone()); } else { let i = r.n(400); p[i] = t.clone(); } }
                        if q <= g.0 && g.1 < 200 { g.1 += 1; let o: String = t.ord.iter().map(|x| format!("{}.{},", x.0, x.1)).collect();
                            let (en, hd, rs, w, cm) = px.wires();
                            std::fs::write(format!("out/L{}_m{mode}_s{seed}_{}.layout", q + 93, g.1), format!("{o} {s} {} {en} {hd} {rs} {} {}\n", q, if cm < 0 { "-1".to_string() } else { format!("shared:{cm}") }, w.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" "))).unwrap(); }
                    }
                } }
            }
        }
        if th == 0 { println!("thread 0 steps {it}, exact runs {exacts}, best fast {low}"); }
    }); });
    let g = glob.lock().unwrap().0; println!("best labels {g} -> {} states", g + 93);
}
