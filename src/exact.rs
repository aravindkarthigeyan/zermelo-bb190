//! Exact state sharing for a fixed decoder tree. Every relayed edge is checked by running the
//! decoder on each distinct history (up to five previous bits) that can occur in the tree.
use crate::{Ev, Rng, NONE};
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ed { To(u16), Via(u16), Bad }
#[derive(Clone)]
pub struct Sol { pub st: Vec<[u16; 2]> }
/// A wiring: roles of every state and its two edges.
pub type Wiring = (Vec<[u16; 2]>, Vec<[Ed; 2]>, u16);
// // role read after a 0, role read after a 1
pub struct Px { ids: Vec<[u16; 2]>, ctx: Vec<[Vec<u8>; 2]>, at: Vec<[u16; 2]>, st: Vec<[u16; 2]>, ed: Vec<[Ed; 2]>, units: [Vec<u16>; 2], root: u16, head: u16, cmp: u16, cctx: Vec<u8>, pub rst: u16 }
const STAR: u16 = 60000; // star entered on the bit that was just read
const L: u16 = 6; // state numbers below six are leaves
impl Px {
    pub fn new(e: &Ev, root: u16, head: u16, cmp: u16) -> Px {
        let n = e.ids.len();
        let mut ctx = vec![[vec![], vec![]]; n];
        let mut cctx = vec![];
        // history: bit 0 is the most recent bit; five bits are known at both entries
        fn go(e: &Ev, c: &mut Vec<[Vec<u8>; 2]>, z: &mut Vec<u8>, x: u16, h: u8) {
            if x == 2 && !z.contains(&h) { z.push(h); } if x < 6 { return; } let s = (h & 1) as usize;
            if c[x as usize][s].contains(&h) { return; } c[x as usize][s].push(h);
            for b in 0..2 { go(e, c, z, e.ids[x as usize][b], (h << 1 | b as u8) & 31); }
        }
        go(e, &mut ctx, &mut cctx, root, 0b10010); go(e, &mut ctx, &mut cctx, head, 0b10101); if cmp != NONE { go(e, &mut ctx, &mut cctx, cmp, 0b01001); }
        let units = [0, 1].map(|s| (6..n as u16).filter(|&x| !ctx[x as usize][s].is_empty()).collect::<Vec<_>>());
        Px { ids: e.ids.clone(), ctx, at: vec![[NONE; 2]; n], st: vec![], ed: vec![], units, root, head, cmp, cctx, rst: NONE }
    }
    fn target(&self, x: u16, b: usize) -> u16 { let c = self.ids[x as usize][b]; if c < 6 { c } else { self.at[c as usize][b] } }
    fn run(&self, q: u16, h: u8, b: usize) -> u16 { self.walk(q, 0, h, b) }
    fn walk(&self, q: u16, p: usize, h: u8, b: usize) -> u16 {
        let (mut q, mut p) = (q, p); // p = how many cells back
        for _ in 0..26 {
            if q < L { // a leaf state entered early, on a cell that was already read
                if q < 2 && p == 1 && h & 1 == 1 && b == 1 { return 3; }              // A or B before 1,1 comes out as Z
                if q == 2 && p == 0 && b == 1 && self.rst != NONE { p = 1; q = self.rst; continue; } // C on a 1 moves back into the reset state
                return if q == 4 && p == 0 { STAR } else { NONE };
            }
            let bit = if p == 0 { b } else { if p > 5 { return NONE; } (h >> (p - 1) & 1) as usize };
            match self.ed[(q - L) as usize][bit] {
                Ed::To(t) => { if p == 0 { return t; } p -= 1; q = t; }
                Ed::Via(t) => { p += 1; q = t; }
                Ed::Bad => return NONE,
            }
        }
        NONE
    }
    fn good(&self, i: usize, b: usize) -> bool {
        (0..2).all(|s| { let x = self.st[i][s]; x == NONE || { let t = self.target(x, b); self.ctx[x as usize][s].iter().all(|&h| self.run(i as u16 + L, h, b) == t) } })
    }
    /// The reset state is entered one cell back on a 1. Coming from the launch (older bits 0,0,0,0,1) it must
    /// lead to a star on that 1; coming from a leaf C it must come out as Z.
    fn is_reset(&self, q: u16) -> bool { self.walk(q, 1, 0b10000, 1) == STAR && self.cctx.iter().all(|&h| self.walk(q, 1, h, 1) == 3) }
    fn reset(&mut self) -> bool {
        if self.rst != NONE && self.is_reset(self.rst) { return true; }
        let old = self.rst; for q in L..self.st.len() as u16 + L { self.rst = q; if self.is_reset(q) && self.valid() { return true; } }
        self.rst = old; false
    }
    /// Controller state 120 reads a 1 in two situations and may jump right into one decoder state for both:
    /// after 0,0,1,0,0 it must reach the node (B*), after 1,1,0,0,0 a star (or a node sending 1 to Z, one bit later).
    fn shared(&self) -> Option<u16> { if self.cmp == NONE { return None; } let t = self.at[self.cmp as usize][1];
        (L..self.st.len() as u16 + L).find(|&r| self.run1(r, 0b00100) == t && { let q = self.run1(r, 0b00011); q == 4 || q >= L && q < STAR && self.ed[(q - L) as usize][1] == Ed::To(3) }) }
    fn run1(&self, q: u16, h: u8) -> u16 { self.walk(q, 1, h, 1) }
    /// Recompute all edges, keeping old relay choices where they still work. Returns success.
    fn settle(&mut self, r: &mut Rng) -> bool {
        let n = self.st.len(); let mut todo = vec![]; let mut opt = vec![];
        for i in 0..n { for b in 0..2 {
            let [x, y] = self.st[i]; let (cx, cy) = (if x == NONE { NONE } else { self.ids[x as usize][b] }, if y == NONE { NONE } else { self.ids[y as usize][b] });
            if cx == NONE || cy == NONE || cx == cy { let c = if cx == NONE { cy } else { cx }; let d = Ed::To(if c < 6 { c } else { self.at[c as usize][b] }); if matches!(self.ed[i][b], Ed::Via(_)) { opt.push((i, b, d)); } else { self.ed[i][b] = d; } }
            else { if !matches!(self.ed[i][b], Ed::Via(_)) { self.ed[i][b] = Ed::Bad; } todo.push((i, b)); }
        } }
        for _ in 0..4 {
            let mut bad = 0;
            opt.retain(|&(i, b, d)| self.good(i, b) || { self.ed[i][b] = d; false }); // optional detours that broke become direct
            for &(i, b) in &todo {
                if self.ed[i][b] != Ed::Bad && self.good(i, b) { continue; }
                self.ed[i][b] = Ed::Bad; let s = r.n(n); let mut ok = false;
                for j in 0..n { let t = (j + s) % n; if t == i { continue; } self.ed[i][b] = Ed::Via(t as u16 + L); if self.good(i, b) { ok = true; break; } }
                if !ok { self.ed[i][b] = Ed::Bad; bad += 1; }
            }
            if bad == 0 && todo.iter().all(|&(i, b)| self.good(i, b)) && opt.iter().all(|&(i, b, _)| self.good(i, b)) { return true; }
        }
        false
    }
    fn load(&mut self, st: &[[u16; 2]], ed: Vec<[Ed; 2]>) { self.st = st.to_vec(); self.ed = ed; for a in self.at.iter_mut() { *a = [NONE; 2]; }
        for (i, s) in self.st.iter().enumerate() { for k in 0..2 { if s[k] != NONE { self.at[s[k] as usize][k] = i as u16 + L; } } } }
    /// Merge state i (role 0 only) with state j (role 1 only).
    fn merge(&mut self, i: usize, j: usize, r: &mut Rng, rs: bool) -> bool {
        let or = self.rst; let (os, oe) = (self.st.clone(), self.ed.clone()); let cs = self.shared().is_some();
        let last = self.st.len() - 1; let y = self.st[j][1];
        self.st[i][1] = y; self.ed[i] = [Ed::Bad; 2];
        self.st.swap_remove(j); self.ed.swap_remove(j);
        let (jj, ll) = (j as u16 + L, last as u16 + L); let ni = if i == last { jj } else { i as u16 + L };
        for e in self.ed.iter_mut() { for z in e.iter_mut() { if let Ed::Via(t) = z { if *t == jj { *t = ni } else if *t == ll { *t = jj } } } }
        if self.rst == jj { self.rst = ni } else if self.rst == ll { self.rst = jj }
        let (s, e) = (self.st.clone(), self.ed.clone()); self.load(&s, e);
        if self.settle(r) && (!rs || self.reset()) && (!cs || self.shared().is_some()) { return true; }
        self.load(&os, oe); self.rst = or; false
    }
    /// Number of (node, last bit) roles that states have to cover.
    pub fn roles(&self) -> usize { self.units[0].len() + self.units[1].len() }
    pub fn wiring(&self) -> Wiring { (self.st.clone(), self.ed.clone(), self.rst) }
    /// Every edge of every role does what the tree says, on every history that can occur.
    pub fn valid(&self) -> bool { (0..self.st.len()).all(|i| (0..2).all(|b| self.good(i, b))) && (0..2).all(|s| self.units[s].iter().all(|&x| self.at[x as usize][s] != NONE)) }
    /// Read a published wiring (signed labels) and find the role of each state by running it.
    pub fn import(&mut self, en: u16, hd: u16, rst: u16, sh: Option<u16>, w: &[i32]) -> bool {
        let n = w.len() / 2; self.st = vec![[NONE; 2]; n]; self.ed = (0..n).map(|i| [0, 1].map(|b| { let x = w[2 * i + b]; if x < 0 { Ed::Via(-x as u16) } else { Ed::To(x as u16) } })).collect();
        for a in self.at.iter_mut() { *a = [NONE; 2]; }
        self.rst = rst;
        let mut todo = vec![(self.root, en, 0b10010u8), (self.head, hd, 0b10101)]; if let Some(q) = sh { todo.push((self.cmp, self.run1(q, 0b00100), 0b01001)); } let mut seen = std::collections::HashSet::new();
        while let Some((x, q, h)) = todo.pop() {
            if x < 6 { if q != x { return false; } continue; }
            if q == NONE || q < L { return false; }
            let s = (h & 1) as usize; let (i, a) = ((q - L) as usize, self.at[x as usize][s]);
            if a != NONE && a != q || self.st[i][s] != NONE && self.st[i][s] != x { return false; }
            self.at[x as usize][s] = q; self.st[i][s] = x; if !seen.insert((x, h)) { continue; }
            for b in 0..2 { todo.push((self.ids[x as usize][b], self.run(q, h, b), (h << 1 | b as u8) & 31)); }
        }
        true
    }
    /// Adapt a wiring of a slightly different tree: `map` sends old nodes to new ones (NONE if gone).
    pub fn adapt(&mut self, w: &Wiring, map: &[u16], r: &mut Rng) -> Option<Wiring> {
        let (mut st, mut idx) = (vec![], vec![NONE; w.0.len()]); let mut has = vec![[false; 2]; self.ids.len()];
        for (i, s) in w.0.iter().enumerate() {
            let t = [0, 1].map(|k| { let x = if s[k] == NONE { NONE } else { map[s[k] as usize] }; if x == NONE || self.ctx[x as usize][k].is_empty() { NONE } else { x } });
            if t != [NONE; 2] { idx[i] = st.len() as u16 + L; for k in 0..2 { if t[k] != NONE { has[t[k] as usize][k] = true; } } st.push(t); } }
        let mut ed: Vec<[Ed; 2]> = w.1.iter().zip(&idx).filter(|x| *x.1 != NONE).map(|(e, _)| e.map(|x| match x { Ed::Via(t) if idx[(t - L) as usize] != NONE => Ed::Via(idx[(t - L) as usize]), _ => Ed::Bad })).collect();
        for k in 0..2 { for &x in &self.units[k] { if !has[x as usize][k] { let mut t = [NONE; 2]; t[k] = x; st.push(t); ed.push([Ed::Bad; 2]); } } }
        self.rst = if w.2 != NONE { idx[(w.2 - L) as usize] } else { NONE };
        for _ in 0..12 {
            self.load(&st, ed); if self.settle(r) { return if self.valid() { self.reset(); Some(self.wiring()) } else { None }; }
            st = self.st.clone(); ed = self.ed.clone(); let mut any = false;
            for i in 0..st.len() { if ed[i].contains(&Ed::Bad) && st[i][0] != NONE && st[i][1] != NONE { any = true; let y = st[i][1]; st[i][1] = NONE; ed[i] = [Ed::Bad; 2]; st.push([NONE, y]); ed.push([Ed::Bad; 2]); } }
            if !any { return None; }
        }
        None
    }
    pub fn solve(&mut self, r: &mut Rng, rounds: usize, seedp: &[(u16, u16)]) -> (i32, Sol) { self.solve_from(r, rounds, seedp, None) }
    /// Local search. Returns labels needed (including a missing reset state) and the assignment.
    pub fn solve_from(&mut self, r: &mut Rng, rounds: usize, seedp: &[(u16, u16)], init: Option<&Wiring>) -> (i32, Sol) {
        if let Some(w) = init { self.load(&w.0, w.1.clone()); self.rst = w.2; } else {
        let mut st: Vec<[u16; 2]> = vec![]; let mut used = vec![[false; 2]; self.ids.len()];
        for &x in &self.units[0] { let m = !self.ctx[x as usize][1].is_empty(); st.push([x, if m { x } else { NONE }]); used[x as usize] = [true, m]; }
        for &y in &self.units[1] { if !used[y as usize][1] { st.push([NONE, y]); } }
        let n = st.len(); self.load(&st, vec![[Ed::Bad; 2]; n]); assert!(self.settle(r)); }
        let rs = self.reset(); let pen = !rs as i32;
        for &(x, y) in seedp { let (i, j) = (self.at[x as usize][0], self.at[y as usize][1]); if i != NONE && j != NONE && i != j { let (i, j) = ((i - L) as usize, (j - L) as usize); if self.st[i][1] == NONE && self.st[j][0] == NONE { self.merge(i, j, r, rs); } } }
        let mut hot: std::collections::HashSet<(u16, u16)> = Default::default();
        let mut best = self.wiring(); let mut cur = best.clone(); let (mut bv, mut cv) = (0usize, 0usize);
        for k in 0..rounds {
            if k > 0 {
                let c = cur.clone(); self.load(&c.0, c.1); self.rst = c.2;
                for _ in 0..1 + r.n(3) {
                    let i = r.n(self.st.len()); let s = self.st[i];
                    if s[0] != NONE && s[1] != NONE && (s[0] != s[1] || r.n(3) == 0) {
                        // splitting only makes edges direct again, but relays through them may need repair
                        let sv = self.wiring();
                        self.st[i][1] = NONE; self.st.push([NONE, s[1]]); self.ed.push([Ed::Bad; 2]);
                        let (a, b) = (self.st.clone(), self.ed.clone()); self.load(&a, b);
                        if !self.settle(r) || rs && !self.reset() { self.load(&sv.0, sv.1); self.rst = sv.2; }
                        else if s[0] == s[1] {
                            let x = s[0] as usize; let mut o: Vec<u16> = self.st.iter().filter(|t| t[0] == NONE && t[1] != s[0]).map(|t| t[1]).collect();
                            for i in (1..o.len()).rev() { o.swap(i, r.n(i + 1)); }
                            for y in o { let (i, j) = ((self.at[x][0] - L) as usize, (self.at[y as usize][1] - L) as usize); if self.merge(i, j, r, rs) { break; } }
                            let mut o: Vec<u16> = self.st.iter().filter(|t| t[1] == NONE && t[0] != s[0]).map(|t| t[0]).collect();
                            for i in (1..o.len()).rev() { o.swap(i, r.n(i + 1)); }
                            for y in o { let (i, j) = ((self.at[y as usize][0] - L) as usize, (self.at[x][1] - L) as usize); if self.merge(i, j, r, rs) { break; } }
                        }
                    }
                }
            }
            if k > 0 { for _ in 0..r.n(4) { // toggle an optional detour
                let or = self.rst; let (i, b) = (r.n(self.st.len()), r.n(2)); let old = self.ed[i][b]; let c = self.st[i].map(|x| if x == NONE { NONE } else { self.ids[x as usize][b] });
                if c[0] != NONE && c[1] != NONE && c[0] != c[1] { continue; }
                if let Ed::Via(_) = old { self.ed[i][b] = Ed::Bad; }
                else { let n = self.st.len(); let o = r.n(n); let mut hit = false;
                    for j in 0..n { let t = (j + o) % n; if t == i { continue; } self.ed[i][b] = Ed::Via(t as u16 + L); if self.good(i, b) { hit = true; break; } }
                    if !hit { self.ed[i][b] = old; continue; } }
                let keep = { let mut e = self.ed.clone(); e[i][b] = old; e };
                if !self.settle(r) || pen == 0 && !self.reset() { let st = self.st.clone(); self.load(&st, keep); self.rst = or; }
            } }
            let full = k == 0 || k % 12 == 0;
            let mut c: Vec<(u16, u16)> = if full { let mut v = vec![]; for s in &self.st { if s[1] == NONE { for t in &self.st { if t[0] == NONE { v.push((s[0], t[1])); } } } } v } else { hot.iter().copied().collect() };
            c.sort(); for i in (1..c.len()).rev() { c.swap(i, r.n(i + 1)); }
            for (x, y) in c { let (i, j) = ((self.at[x as usize][0] - L) as usize, (self.at[y as usize][1] - L) as usize);
                if i != j && self.st[i][1] == NONE && self.st[j][0] == NONE && self.merge(i, j, r, rs) { hot.insert((x, y)); } }
            // nodes split earlier may always be rejoined
            for x in 6..self.ids.len() { let [a, b] = self.at[x]; if a != NONE && b != NONE && a != b { let (i, j) = ((a - L) as usize, (b - L) as usize); if self.st[i][1] == NONE && self.st[j][0] == NONE { self.merge(i, j, r, rs); } } }
            let v = self.st.len() + self.shared().is_none() as usize; if k == 0 { bv = v; cv = v; }
            if v <= cv || r.n(30) == 0 && v <= bv + 1 { cur = self.wiring(); cv = v; }
            if k == 0 || v < bv { bv = v; cv = v; best = cur.clone(); if best.0.len() < cur.0.len() { cur = best.clone(); } }
        }
        let b = best.clone(); self.load(&b.0, b.1); self.rst = b.2;
        (self.st.len() as i32 + pen + self.shared().is_none() as i32, Sol { st: self.st.clone() })
    }
    /// Layout wires: signed successor labels, two per state (read 0, read 1); negative = move right.
    pub fn wires(&self) -> (u16, u16, i32, Vec<i32>, i32) {
        let mut w: Vec<i32> = self.ed.iter().flat_map(|e| e.iter().map(|x| match x { Ed::To(t) => *t as i32, Ed::Via(t) => -(*t as i32), Ed::Bad => panic!() }).collect::<Vec<_>>()).collect();
        let mut reset = if self.rst == NONE { -1 } else { self.rst as i32 };
        if reset < 0 { // dedicated state: read 0 -> star; read 1 -> a state that sends 1 to Z
            let z = self.ed.iter().position(|e| e[1] == Ed::To(3)).expect("no state reads Z on 1") as i32 + 6;
            reset = w.len() as i32 / 2 + 6; w.push(4); w.push(z);
        }
        (self.at[self.root as usize][0], self.at[self.head as usize][1], reset, w, self.shared().map_or(-1, |x| x as i32))
    }
}
