//! Fast version of exact sharing, used as the search objective. Same rules as exact.rs, without splitting mixed nodes.
use crate::{Ev, Rng, NONE};
const VIA: u16 = 0x8000; const BAD: u16 = 0x7fff;
type B = [u64; 4];
#[derive(Clone, Copy)] struct S { st: [u16; 2], ed: [u16; 2] }
pub struct Fx { cmp: u16, cs: bool, ids: Vec<[u16; 2]>, ctx: [Vec<u32>; 2], n: usize, at: [Vec<u16>; 2], s: Vec<S>, live: B, via: Vec<(u16, u8)>,
    bucket: Vec<B>, odd: [[Vec<u16>; 2]; 2], memo: Vec<[Option<B>; 2]>, pub pairs: Vec<(u16, u16)>, rsn: Vec<(u16, u16)>, sv: (Vec<S>, [Vec<u16>; 2], B, Vec<(u16, u8)>) }
fn and(a: &B, b: &B) -> B { [a[0] & b[0], a[1] & b[1], a[2] & b[2], a[3] & b[3]] }
fn any(a: &B) -> bool { a[0] | a[1] | a[2] | a[3] != 0 }
// state ids equal node ids (6..), at most 255
impl Fx {
    pub fn new() -> Fx { Fx { cmp: 0, cs: false, ids: vec![], ctx: [vec![], vec![]], n: 0, at: [vec![], vec![]], s: vec![], live: [0; 4], via: vec![], bucket: vec![], odd: Default::default(), memo: vec![], pairs: vec![], rsn: vec![], sv: Default::default() } }
    fn ctxs(&mut self, x: u16, h: u32) { if x < 6 { return; } let s = (h & 1) as usize; if self.ctx[s][x as usize] >> h & 1 == 1 { return; } self.ctx[s][x as usize] |= 1 << h;
        for b in 0..2 { self.ctxs(self.ids[x as usize][b], (h << 1 | b as u32) & 31); } }
    fn target(&self, x: u16, b: usize) -> u16 { let c = self.ids[x as usize][b]; if c < 6 { c } else { self.at[b][c as usize] } }
    #[inline] fn run(&self, mut q: u16, mut p: usize, h: u32, b: usize) -> u16 {
        for _ in 0..24 { if q < 6 { return NONE; }
            let bit = if p == 0 { b } else { if p > 5 { return NONE; } (h >> (p - 1) & 1) as usize };
            let e = self.s[q as usize].ed[bit]; if e == BAD { return NONE; }
            if e & VIA == 0 { if p == 0 { return e; } p -= 1; q = e; } else { p += 1; q = e ^ VIA; } }
        NONE }
    fn all(&self, x: u16, s: usize, r: u16, b: usize) -> bool { let t = self.target(x, b); let mut c = self.ctx[s][x as usize]; while c != 0 { let h = c.trailing_zeros(); c &= c - 1; if self.run(r, 1, h, b) != t { return false; } } true }
    fn good(&self, i: u16, b: usize) -> bool { let S { st, ed } = self.s[i as usize]; let e = ed[b]; if e == BAD { return false; } if e & VIA == 0 { return true; }
        (0..2).all(|s| st[s] == NONE || self.all(st[s], s, e ^ VIA, b)) }
    fn edges(&mut self) { self.via.clear();
        for i in 6..self.n { if self.live[i / 64] >> (i % 64) & 1 == 0 { continue; } let [x, y] = self.s[i].st;
            for b in 0..2 { let c = if x == NONE { self.ids[y as usize][b] } else { self.ids[x as usize][b] };
                if x == NONE || y == NONE || self.ids[y as usize][b] == c { self.s[i].ed[b] = if c < 6 { c } else { self.at[b][c as usize] }; }
                else { if self.s[i].ed[b] & VIA == 0 { self.s[i].ed[b] = BAD; } self.via.push((i as u16, b as u8)); } } } }
    fn tables(&mut self) {
        self.bucket.clear(); self.bucket.resize(4 * self.n, [0; 4]); self.memo.clear(); self.memo.resize(2 * self.n, [None; 2]);
        for s in 0..2 { for b in 0..2 { self.odd[s][b].clear(); } }
        for i in 6..self.n { if self.live[i / 64] >> (i % 64) & 1 == 0 { continue; }
            for s in 0..2 { let e = self.s[i].ed[s];
                if e & VIA != 0 { self.odd[s][0].push(i as u16); self.odd[s][1].push(i as u16); continue; } if e < 6 || e == BAD { continue; }
                for b in 0..2 { let f = self.s[e as usize].ed[b]; if f & VIA != 0 { self.odd[s][b].push(i as u16); } else if f != BAD { self.bucket[(f as usize * 2 + s) * 2 + b][i / 64] |= 1 << (i % 64); } } } } }
    fn okset(&mut self, x: u16, s: usize, b: usize) -> B {
        if let Some(r) = self.memo[x as usize * 2 + s][b] { return r; }
        let mut r = self.bucket[(self.target(x, b) as usize * 2 + s) * 2 + b];
        for k in 0..self.odd[s][b].len() { let q = self.odd[s][b][k]; if self.all(x, s, q, b) { r[q as usize / 64] |= 1 << (q % 64); } }
        self.memo[x as usize * 2 + s][b] = Some(r); r }
    fn reset(&self) -> bool { self.rsn.iter().any(|&(w, _)| (0..2).any(|s| { let q = self.at[s][w as usize]; q != NONE && { let e = self.s[q as usize].ed; e[0] == 4 && e[1] & VIA == 0 && e[1] >= 6 && e[1] != BAD && self.s[e[1] as usize].ed[1] == 3 } })) }
    fn shared(&self) -> bool { let t = self.at[1][self.cmp as usize]; (6..self.n).any(|i| self.live[i / 64] >> (i % 64) & 1 == 1 && self.run(i as u16, 1, 0b00100, 1) == t && { let q = self.run(i as u16, 1, 0b00011, 1); q == 4 || q != NONE && q >= 6 && self.s[q as usize].ed[1] == 3 }) }
    fn merge(&mut self, x: u16, y: u16, r: &mut Rng, rs: bool) -> bool {
        let (i, j) = (self.at[0][x as usize], self.at[1][y as usize]); let cs = self.cs;
        self.sv.0.clone_from(&self.s); self.sv.1[0].clone_from(&self.at[0]); self.sv.1[1].clone_from(&self.at[1]); self.sv.2 = self.live; self.sv.3.clone_from(&self.via);
        for k in 0..self.via.len() { let (q, b) = self.via[k]; let e = &mut self.s[q as usize].ed[b as usize]; if *e == VIA | j { *e = VIA | i; } }
        self.s[i as usize].st[1] = y; self.at[1][y as usize] = i; self.live[j as usize / 64] &= !(1 << (j % 64));
        self.edges();
        let mut ok = false;
        for _ in 0..3 { let mut bad = false; let mut fail = false;
            for k in 0..self.via.len() { let (q, b) = self.via[k]; let b = b as usize; if self.good(q, b) { continue; } bad = true;
                let mut done = false;
                if q == i { // use the sets computed before the merge
                    let mut c = and(&self.memo[x as usize * 2][b].unwrap_or([!0; 4]), &self.memo[y as usize * 2 + 1][b].unwrap_or([!0; 4]));
                    if self.live[j as usize / 64] >> (j % 64) & 1 == 0 && c[j as usize / 64] >> (j % 64) & 1 == 1 { c[i as usize / 64] |= 1 << (i % 64); }
                    c = and(&c, &self.live); let o = r.n(4);
                    'f: for w in 0..4 { let w = (w + o) % 4; while c[w] != 0 { let t = (w * 64) as u16 + c[w].trailing_zeros() as u16; c[w] &= c[w] - 1; if t < 6 || t == q { continue; } self.s[q as usize].ed[b] = VIA | t; if self.good(q, b) { done = true; break 'f; } } }
                }
                if !done { let o = r.n(self.n - 6); for t in 0..self.n - 6 { let t = 6 + (t + o) % (self.n - 6); if self.live[t / 64] >> (t % 64) & 1 == 0 || t as u16 == q { continue; } self.s[q as usize].ed[b] = VIA | t as u16; if self.good(q, b) { done = true; break; } } }
                if !done { self.s[q as usize].ed[b] = BAD; fail = true; break; } }
            if fail { break; } if !bad { ok = true; break; } }
        if ok && (!rs || self.reset()) && { let c = self.shared(); let k = !cs || c; if k { self.cs = c; } k } { self.pairs.push((x, y)); return true; }
        std::mem::swap(&mut self.s, &mut self.sv.0); std::mem::swap(&mut self.at, &mut self.sv.1); self.live = self.sv.2; std::mem::swap(&mut self.via, &mut self.sv.3); false }
    /// Returns labels needed; `seeds` are pairs tried first.
    pub fn energy(&mut self, e: &Ev, seeds: &[(u16, u16)], r: &mut Rng) -> i32 {
        self.ids.clone_from(&e.ids); let n = self.ids.len(); self.n = n; if n > 250 { return n as i32; }
        for s in 0..2 { self.ctx[s].clear(); self.ctx[s].resize(n, 0); self.at[s].clear(); self.at[s].resize(n, NONE); }
        self.ctxs(e.root, 0b10010); self.ctxs(e.head, 0b10101); self.ctxs(e.cmp, 0b01001); self.pairs.clear(); self.live = [0; 4]; self.rsn.clone_from(&e.rsn);
        self.s.clear(); self.s.resize(n, S { st: [NONE; 2], ed: [BAD; 2] });
        for i in 6..n { self.live[i / 64] |= 1 << (i % 64); for s in 0..2 { if self.ctx[s][i] != 0 { self.s[i].st[s] = i as u16; self.at[s][i] = i as u16; } } }
        self.cmp = e.cmp; self.edges(); let rs = self.reset(); self.cs = self.shared(); self.tables();
        let solo = |f: &Fx, x: u16, s: usize| { let q = f.at[s][x as usize]; q != NONE && f.s[q as usize].st[1 - s] == NONE };
        for &(x, y) in seeds { if solo(self, x, 0) && solo(self, y, 1) && self.merge(x, y, r, rs) { self.memo[x as usize * 2] = [None; 2]; } }
        self.tables();
        let a: Vec<u16> = (6..n as u16).filter(|&x| solo(self, x, 0)).collect(); let c: Vec<u16> = (6..n as u16).filter(|&x| solo(self, x, 1)).collect();
        for round in 0..2 { let mut hit = false; let (oa, oc) = (r.n(a.len().max(1)), r.n(c.len().max(1)));
            for i in 0..a.len() { let x = a[(i + oa) % a.len()]; for j in 0..c.len() { if !solo(self, x, 0) { break; } let y = c[(j + oc) % c.len()]; if !solo(self, y, 1) { continue; }
                let mut ok = true; let mut k = 0;
                for b in 0..2 { if self.ids[x as usize][b] != self.ids[y as usize][b] { k += 1; let u = self.okset(x, 0, b); if !any(&u) { ok = false; break; } let v = self.okset(y, 1, b); if !any(&and(&u, &v)) { ok = false; break; } } }
                if ok && (round > 0 || k == 1) && self.merge(x, y, r, rs) { hit = true; self.tables(); } } }
            if round > 0 && !hit { break; } }
        let c: i32 = self.live.iter().map(|x| x.count_ones() as i32).sum(); c + !rs as i32 + !self.cs as i32 }
}
