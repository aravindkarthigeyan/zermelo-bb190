//! Search for a smaller binary Turing machine that simulates a given one.
//! usage: zsearch TABLE EXTRAS SECONDS
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::*};
use std::sync::Mutex;
use std::time::Instant;

type V = u16; // write | right<<1 | next<<2
const C: i32 = 32; // head position inside a context word
const OLD: usize = 12;
const NEW: usize = 18;

fn read(p: &str) -> Vec<V> {
    std::fs::read_to_string(p).unwrap().lines().enumerate().map(|(i, l)| {
        let f: Vec<&str> = l.split_whitespace().collect();
        assert_eq!(f[0].parse::<usize>().unwrap() * 2 + f[1].parse::<usize>().unwrap(), i);
        f[2].parse::<V>().unwrap() | ((f[3] == "R") as V) << 1 | f[4].parse::<V>().unwrap() << 2
    }).collect()
}
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Cx { b: u64, k: u64 }
struct Ctx { c: Cx, old: Vec<(u16, i32, u64)> }

struct World { t: Vec<V>, n: usize, cx: Vec<Vec<Ctx>>, locked: Vec<bool>, inc: Vec<Vec<usize>>, free: Vec<Vec<V>> }

const BIAS: usize = 4000;
/// Run from blank to the start of the regular regime: state 127 at -10 with a virtual cursor.
fn boot(t: &[V], n: usize, addr: u64, mut see: impl FnMut(usize, usize, &[u8])) -> (usize, usize, Vec<u8>, usize) {
    let mut tape = vec![0u8; 2 * BIAS];
    let (mut q, mut h, mut k) = (0usize, BIAS, 0usize);
    loop {
        // Checkpoint: state 127, cell 39, window tail 1000101011, cells 50.. = 001, file spells R=9 and S=49.
        if q == 127 && h == BIAS - 10 && k > 400_000 {
            let w = &tape[BIAS - 49..=BIAS];
            let ad = w[..40].iter().fold(0u64, |a, &b| a << 1 | (1 - b as u64));
            if ad == addr && w[40..] == [1, 0, 0, 0, 1, 0, 1, 0, 1, 1] { return (q, h, tape, k); }
        }
        assert!(q < n && k < 600_000, "no checkpoint");
        see(q * 2 + tape[h] as usize, h, &tape);
        let v = t[q * 2 + tape[h] as usize];
        tape[h] = (v & 1) as u8;
        if v & 2 != 0 { h += 1 } else { h -= 1 }
        q = (v >> 2) as usize;
        k += 1;
    }
}
fn window(tape: &[u8]) -> u64 { (0..50).fold(0, |a, j| a | (tape[BIAS - 49 + j] as u64) << j) }

/// All phases from file return to file request. Slots O,T,R,B,C,L,S,W = 0..7.
fn phases(t: &[V], n: usize, start: (usize, usize, u64), mut see: impl FnMut(usize, i32, u64))
    -> HashMap<(usize, usize, u64), (usize, u64)> {
    let mut mask: HashMap<(usize, usize, u64), u8> = HashMap::new();
    let mut out = HashMap::new();
    let mut todo = VecDeque::new();
    mask.insert(start, 1 << 6 | 1 << 2 | 1 << 4 | 1 << 7);
    todo.push_back(start);
    while let Some(p) = todo.pop_front() {
        let m = mask[&p];
        let first = !out.contains_key(&p);
        if first {
            let (mut q, mut j, mut w) = (p.0, p.1 as i32, p.2);
            let mut k = 0;
            while q != n && j >= 0 {
                assert!(j < 50 && k < 5000, "window escape");
                see(q * 2 + (w >> j & 1) as usize, j, w);
                let v = t[q * 2 + (w >> j & 1) as usize];
                w = w & !(1 << j) | ((v & 1) as u64) << j;
                j += if v & 2 != 0 { 1 } else { -1 };
                q = (v >> 2) as usize;
                k += 1;
            }
            out.insert(p, (q, w));
        }
        let (q, w) = out[&p];
        if q == n { continue; }
        assert!((8..16).contains(&q) || (17..25).contains(&q), "bad request {q}");
        let mut go = |r: usize, m: u8| {
            let key = (r, 0usize, w);
            let e = mask.entry(key).or_insert(0);
            if !out.contains_key(&key) && *e == 0 || *e | m != *e { *e |= m; todo.push_back(key); }
        };
        if q < 16 { go(25, m | 1 << (q - 8)); } else {
            let s = q - 17;
            if m >> s & 1 == 1 { go(25, m); }
            go(26, m & !(1 << s));
        }
    }
    out
}

fn prepare(t: Vec<V>, addr: u64) -> World {
    let n = t.len() / 2;
    let mut sets: Vec<HashSet<Cx>> = vec![HashSet::new(); 2 * n];
    let (q, h, tape, k) = boot(&t, n, addr, |i, h, tape| {
        let b = (0..64).fold(0u64, |a, d| a | (tape[h + d - C as usize] as u64) << d);
        sets[i].insert(Cx { b, k: !0 });
    });
    let w = window(&tape);
    println!("states {n}; checkpoint after {k} steps, state {q}, cell {}, address {}", h + 49 - BIAS,
        (0..40).fold(0u64, |a, j| a << 1 | (1 - (w >> j & 1))));
    let ph = phases(&t, n, (q, h + 49 - BIAS, w), |i, j, w| {
        let s = C - j; // window cell c sits at bit c+s
        let full = (w | 1 << 52) as u128;
        let (b, known) = ((full << 32 >> (32 - s)), (!0u128 << 32 >> (32 - s)));
        sets[i].insert(Cx { b: b as u64, k: known as u64 });
    });
    println!("phases {}, distinct windows {}", ph.len(), ph.keys().map(|p| p.2).collect::<HashSet<_>>().len());
    // Transitions used by file operations, over many register files 1^p 00 prod 1^(v+1) 0.
    let mut locked = file_ops(&t, n);
    println!("file transitions {} max state {}", locked.iter().filter(|x| **x).count(),
        locked.iter().rposition(|x| *x).unwrap() / 2);
    for i in 0..2 * n { if (t[i] >> 2) as usize == n { locked[i] = true; } }
    let mut inc = vec![vec![]; n + 1];
    for i in 0..2 * n { inc[(t[i] >> 2) as usize].push(i); }
    let cx = sets.into_iter().enumerate().map(|(i, s)| s.into_iter().map(|c| {
        let (mut q, mut h, mut b, mut old) = ((i / 2) as u16, C, c.b, vec![]);
        for _ in 0..OLD {
            if q as usize == n || c.k >> h & 1 == 0 { break; }
            let v = t[q as usize * 2 + (b >> h & 1) as usize];
            b = b & !(1 << h) | ((v & 1) as u64) << h;
            h += if v & 2 != 0 { 1 } else { -1 };
            q = v >> 2;
            if q as usize != n { old.push((q, h, b)); }
        }
        Ctx { c, old }
    }).collect::<Vec<_>>()).collect::<Vec<_>>();
    println!("contexts {}", cx.iter().map(|v: &Vec<Ctx>| v.len()).sum::<usize>());
    World { t, n, cx, locked, inc, free: vec![] }
}

/// Checks the register-file contract (cell 0 holds a one) and records the transitions used.
fn file_ops(t: &[V], n: usize) -> Vec<bool> {
    let mut used = vec![false; 2 * n];
    let mut seed = 12345u64;
    let mut rnd = |m: u64| { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; seed % m };
    let build = |p: usize, r: &[usize]| { let mut v = vec![1u8; p]; v.extend([0, 0]);
        for &x in r { v.extend(vec![1u8; x + 1]); v.push(0); } v.resize(400, 0); v };
    for _ in 0..40000 {
        let p = 1 + rnd(5) as usize;
        let r: Vec<usize> = (0..8).map(|_| [0, 0, 1, 2, 5][rnd(5) as usize]).collect();
        for g in (8..16).chain(17..25) {
            let (up, s) = (g < 16, if g < 16 { g - 8 } else { g - 17 });
            let mut tape = build(p, &r); // tape[i] is cell -1-i
            let (mut q, mut i, mut k) = (g, 0i32, 0);
            while i >= 0 {
                assert!(q < n && k < 5000, "file op ran away");
                let e = q * 2 + tape[i as usize] as usize;
                used[e] = true;
                let v = t[e];
                tape[i as usize] = (v & 1) as u8;
                i += if v & 2 != 0 { -1 } else { 1 };
                q = (v >> 2) as usize; k += 1;
            }
            let mut r2 = r.clone();
            let ok = up || r[s] > 0;
            if up { r2[s] += 1 } else if ok { r2[s] -= 1 }
            assert_eq!(q, if ok { 25 } else { 26 }, "file return");
            assert_eq!(tape, build(if ok { p + 1 } else { p }, &r2), "file contents");
        }
    }
    used
}

const HOLE: V = V::MAX;

struct S<'a> { w: &'a World, t: Vec<V>, del: usize, ext: Vec<usize>, hint: Vec<usize>, end: Instant,
    found: &'a Mutex<HashSet<Vec<(usize, V)>>>, stop: &'a AtomicBool, vis: Vec<usize>, nodes: u64 }
impl<'a> S<'a> {
    /// New path from an old call must meet the old trajectory again.
    fn test(&mut self, i: usize, c: usize) -> bool {
        let w = self.w;
        let c = &w.cx[i][c];
        self.vis.clear();
        let (mut q, mut h, mut b) = (i / 2, C, c.c.b);
        for _ in 0..NEW {
            if c.c.k >> h & 1 == 0 { return false; }
            let e = q * 2 + (b >> h & 1) as usize;
            let v = self.t[e];
            if v == HOLE { return false; }
            if !self.vis.contains(&e) { self.vis.push(e); }
            b = b & !(1 << h) | ((v & 1) as u64) << h;
            h += if v & 2 != 0 { 1 } else { -1 };
            q = (v >> 2) as usize;
            if q == w.n { return false; }
            if c.old.iter().any(|o| o.0 as usize == q && o.1 == h && o.2 == b) { return true; }
        }
        false
    }
    /// First failing context, trying the most recent failure first.
    fn bad(&mut self, i: usize) -> Option<usize> {
        let hint = self.hint[i];
        for z in 0..self.w.cx[i].len() {
            let c = if z == 0 { hint } else if z <= hint { z - 1 } else { z };
            if !self.test(i, c) { self.hint[i] = c; return Some(c); }
        }
        None
    }
    fn late(&mut self) -> bool {
        if Instant::now() > self.end { self.stop.store(true, Relaxed); }
        self.stop.load(Relaxed)
    }
    fn usable(&self, e: usize) -> bool {
        !self.w.locked[e] && !self.ext.contains(&e) && (self.w.t[e] >> 2) as usize != self.del && e / 2 != self.del
    }
    fn vals(&self) -> impl Iterator<Item = V> { let d = self.del as V; (0..(4 * self.w.n) as V).filter(move |v| v >> 2 != d) }
    fn rec(&mut self, left: usize) {
        self.nodes += 1;
        if self.nodes & 63 == 0 && self.late() { return; }
        for a in (0..self.ext.len()).rev() {
            let i = self.ext[a];
            if let Some(c) = self.bad(i) {
                if left == 0 { return; }
                self.fix(i, c, left, None, &mut HashSet::new());
                return;
            }
        }
        let inc: Vec<usize> = self.w.inc[self.del].iter().copied().filter(|e| e / 2 != self.del).collect();
        let mut fixed = vec![];
        for &i in &inc {
            let mut fails = vec![];
            let mut good = false;
            for v in self.vals() {
                self.t[i] = v;
                match self.bad(i) { None => { good = true; break; } Some(c) => fails.push((v, c, self.vis.clone())) }
            }
            if good { fixed.push(i); continue; }
            if left > 0 {
                let mut seen = HashSet::new();
                for &j in &fixed { self.t[j] = HOLE; }
                for (v, c, vis) in fails {
                    if self.late() { break; }
                    self.vis = vis;
                    self.t[i] = v;
                    self.fix(i, c, left, Some(v), &mut seen);
                }
            }
            for &j in &inc { self.t[j] = HOLE; }
            return;
        }
        self.report(&inc);
        for &j in &inc { self.t[j] = HOLE; }
    }
    /// Repair one failing context by one rewire, or by a harmless detour followed by a rewire.
    /// `inc` is the trial value when `i` enters the deleted state; it is re-derived later.
    fn fix(&mut self, i: usize, c: usize, left: usize, inc: Option<V>, seen: &mut HashSet<Vec<(usize, V)>>) {
        let w = self.w;
        for f in self.vis.clone() { if self.usable(f) {
            let keep = self.t[f];
            for y in self.vals() { if y != keep {
                self.t[f] = y;
                if self.test(i, c) {
                    if seen.insert(vec![(f, y)]) {
                        if inc.is_some() { self.t[i] = HOLE; }
                        self.ext.push(f); self.rec(left - 1); self.ext.pop();
                        if let Some(v) = inc { self.t[i] = v; }
                    }
                } else if left >= 2 && w.free[f].contains(&y) {
                    self.ext.push(f);
                    for g in self.vis.clone() { if self.usable(g) {
                        let k2 = self.t[g];
                        for z in self.vals() { if z != k2 {
                            self.t[g] = z;
                            if self.test(i, c) {
                                let mut key = vec![(f, y), (g, z)]; key.sort();
                                if seen.insert(key) {
                                    if inc.is_some() { self.t[i] = HOLE; }
                                    self.ext.push(g); self.rec(left - 2); self.ext.pop();
                                    if let Some(v) = inc { self.t[i] = v; }
                                }
                            }
                        } }
                        self.t[g] = k2;
                    } }
                    self.ext.pop();
                    if self.late() { self.t[f] = keep; return; }
                }
            } }
            self.t[f] = keep;
        } }
    }
    fn report(&mut self, inc: &[usize]) {
        let mut m: Vec<(usize, V)> = self.ext.iter().chain(inc).map(|&e| (e, self.t[e])).collect();
        m.sort();
        let mut f = self.found.lock().unwrap();
        if f.len() < 200 && f.insert(m.clone()) {
            println!("FOUND delete {} : {}", self.del, m.iter().map(|&(e, v)|
                format!("({},{})->{}{}{}", e / 2, e % 2, v & 1, if v & 2 != 0 { 'R' } else { 'L' }, v >> 2)).collect::<Vec<_>>().join(" "));
            let d = self.del as V;
            let mut t = self.t.clone();
            t.drain(2 * self.del..2 * self.del + 2);
            let s: String = t.iter().enumerate().map(|(i, &v)| { let u = v >> 2;
                format!("{} {} {} {} {}\n", i / 2, i % 2, v & 1, if v & 2 != 0 { 'R' } else { 'L' }, if u > d { u - 1 } else { u }) }).collect();
            std::fs::write(format!("out/s{}_{}.tm", self.w.n - 1, f.len()), s).unwrap();
        }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut w = prepare(read(&a[1]), a.get(4).map_or(342, |x| x.parse().unwrap()));
    // Single rewires that already preserve every call of their own transition.
    let (dm, ds) = (Mutex::new(HashSet::new()), AtomicBool::new(false));
    let far = Instant::now() + std::time::Duration::from_secs(9999);
    let ctr = AtomicUsize::new(0);
    let free = Mutex::new(vec![vec![]; 2 * w.n]);
    std::thread::scope(|sc| for _ in 0..24 { sc.spawn(|| loop {
        let f = ctr.fetch_add(1, SeqCst);
        if f >= 2 * w.n { break; }
        if w.locked[f] { continue; }
        let mut s = S { w: &w, t: w.t.clone(), del: usize::MAX, ext: vec![], hint: vec![0; 2 * w.n], end: far, found: &dm, stop: &ds, vis: vec![], nodes: 0 };
        let mut l = vec![];
        for y in 0..(4 * w.n) as V { if y != w.t[f] { s.t[f] = y; if s.bad(f).is_none() { l.push(y); } } }
        free.lock().unwrap()[f] = l;
    }); });
    let free = free.into_inner().unwrap();
    println!("harmless detours {}", free.iter().map(|l| l.len()).sum::<usize>());
    w.free = free;
    let ex: usize = a[2].parse().unwrap();
    let secs: u64 = a[3].parse().unwrap();
    let mut jobs: Vec<usize> = (27..w.n).filter(|&d| d != 44 && d != 127 && !w.locked[2 * d] && !w.locked[2 * d + 1]
        && !w.inc[d].iter().any(|&e| w.locked[e])).collect();
    if let Some(d) = a.get(5) { let d: usize = d.parse().unwrap(); jobs.retain(|&x| x == d); }
    // Few incoming arrows and few contexts first.
    jobs.sort_by_key(|&d| w.inc[d].iter().map(|&e| w.cx[e].len()).sum::<usize>());
    let unused = (0..2 * w.n).filter(|&e| w.cx[e].is_empty() && !w.locked[e]).count();
    println!("deletable {}; transitions never used {}", jobs.len(), unused);
    let (next, stop, found, done) = (AtomicUsize::new(0), AtomicBool::new(false), Mutex::new(HashSet::new()), AtomicUsize::new(0));
    let t0 = Instant::now();
    let end = t0 + std::time::Duration::from_secs(secs);
    std::thread::scope(|s| for _ in 0..24 { s.spawn(|| loop {
        let j = next.fetch_add(1, SeqCst);
        if j >= jobs.len() || stop.load(Relaxed) { break; }
        let d = jobs[j];
        let mut t = w.t.clone();
        for &i in &w.inc[d] { t[i] = HOLE; }
        t[2 * d] = HOLE; t[2 * d + 1] = HOLE;
        S { w: &w, t, del: d, ext: vec![], hint: vec![0; 2 * w.n], end, found: &found, stop: &stop, vis: vec![], nodes: 0 }.rec(ex);
        if !stop.load(Relaxed) { let k = done.fetch_add(1, SeqCst) + 1; if ex > 1 { println!("done {k}/{} state {d} at {:.0}s", jobs.len(), t0.elapsed().as_secs_f32()); } }
    }); });
    println!("finished {}/{} found {} in {:.1}s", done.load(SeqCst), jobs.len(), found.lock().unwrap().len(), t0.elapsed().as_secs_f32());
}
