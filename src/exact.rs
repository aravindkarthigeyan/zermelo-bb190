//! Exact state sharing for a fixed decoder tree. Every relayed edge is checked by running the
//! decoder on each distinct history (up to five previous bits) that can occur in the tree.
use crate::{Ev, Rng, NONE};
#[derive(Clone, Copy, PartialEq)]
enum Ed { To(u16), Via(u16), Bad }
#[derive(Clone)]
pub struct Sol { pub st: Vec<[u16; 2]> } // role read after a 0, role read after a 1
pub struct Px { ids: Vec<[u16; 2]>, ctx: Vec<[Vec<u8>; 2]>, at: Vec<[u16; 2]>, st: Vec<[u16; 2]>, ed: Vec<[Ed; 2]>, units: [Vec<u16>; 2], root: u16, head: u16 }
const L: u16 = 6; // state numbers below six are leaves
impl Px {
    pub fn new(e: &Ev, root: u16, head: u16) -> Px {
        let n = e.ids.len();
        let mut ctx = vec![[vec![], vec![]]; n];
        // history: bit 0 is the most recent bit; five bits are known at both entries
        fn go(e: &Ev, c: &mut Vec<[Vec<u8>; 2]>, x: u16, h: u8) {
            if x < 6 { return; } let s = (h & 1) as usize;
            if c[x as usize][s].contains(&h) { return; } c[x as usize][s].push(h);
            for b in 0..2 { go(e, c, e.ids[x as usize][b], (h << 1 | b as u8) & 31); }
        }
        go(e, &mut ctx, root, 0b10010); go(e, &mut ctx, head, 0b10101);
        let units = [0, 1].map(|s| (6..n as u16).filter(|&x| !ctx[x as usize][s].is_empty()).collect::<Vec<_>>());
        Px { ids: e.ids.clone(), ctx, at: vec![[NONE; 2]; n], st: vec![], ed: vec![], units, root, head }
    }
    fn target(&self, x: u16, b: usize) -> u16 { let c = self.ids[x as usize][b]; if c < 6 { c } else { self.at[c as usize][b] } }
    fn run(&self, q: u16, h: u8, b: usize) -> u16 {
        let (mut q, mut p) = (q, 0usize); // p = how many cells back
        for _ in 0..26 {
            if q < L { return NONE; }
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
    fn reset(&self) -> bool { self.ed.iter().any(|e| e[0] == Ed::To(4) && matches!(e[1], Ed::To(t) if t >= L && self.ed[(t - L) as usize][1] == Ed::To(3))) }
    /// Recompute all edges, keeping old relay choices where they still work. Returns success.
    fn settle(&mut self, r: &mut Rng) -> bool {
        let n = self.st.len(); let mut todo = vec![];
        for i in 0..n { for b in 0..2 {
            let [x, y] = self.st[i]; let (cx, cy) = (if x == NONE { NONE } else { self.ids[x as usize][b] }, if y == NONE { NONE } else { self.ids[y as usize][b] });
            if cx == NONE || cy == NONE || cx == cy { let c = if cx == NONE { cy } else { cx }; self.ed[i][b] = Ed::To(if c < 6 { c } else { self.at[c as usize][b] }); }
            else { if !matches!(self.ed[i][b], Ed::Via(_)) { self.ed[i][b] = Ed::Bad; } todo.push((i, b)); }
        } }
        for _ in 0..4 {
            let mut bad = 0;
            for &(i, b) in &todo {
                if self.ed[i][b] != Ed::Bad && self.good(i, b) { continue; }
                self.ed[i][b] = Ed::Bad; let s = r.n(n); let mut ok = false;
                for j in 0..n { let t = (j + s) % n; if t == i { continue; } self.ed[i][b] = Ed::Via(t as u16 + L); if self.good(i, b) { ok = true; break; } }
                if !ok { self.ed[i][b] = Ed::Bad; bad += 1; }
            }
            if bad == 0 && todo.iter().all(|&(i, b)| self.good(i, b)) { return true; }
        }
        false
    }
    fn load(&mut self, st: &[[u16; 2]], ed: Vec<[Ed; 2]>) { self.st = st.to_vec(); self.ed = ed; for a in self.at.iter_mut() { *a = [NONE; 2]; }
        for (i, s) in self.st.iter().enumerate() { for k in 0..2 { if s[k] != NONE { self.at[s[k] as usize][k] = i as u16 + L; } } } }
    /// Merge state i (role 0 only) with state j (role 1 only).
    fn merge(&mut self, i: usize, j: usize, r: &mut Rng, rs: bool) -> bool {
        let (os, oe) = (self.st.clone(), self.ed.clone());
        let last = self.st.len() - 1; let y = self.st[j][1];
        self.st[i][1] = y; self.ed[i] = [Ed::Bad; 2];
        self.st.swap_remove(j); self.ed.swap_remove(j);
        let (jj, ll) = (j as u16 + L, last as u16 + L); let ni = if i == last { jj } else { i as u16 + L };
        for e in self.ed.iter_mut() { for z in e.iter_mut() { if let Ed::Via(t) = z { if *t == jj { *t = ni } else if *t == ll { *t = jj } } } }
        let (s, e) = (self.st.clone(), self.ed.clone()); self.load(&s, e);
        if self.settle(r) && (!rs || self.reset()) { return true; }
        self.load(&os, oe); false
    }
    /// Local search. Returns labels needed (including a missing reset state) and the assignment.
    pub fn solve(&mut self, r: &mut Rng, rounds: usize, seedp: &[(u16, u16)]) -> (i32, Sol) {
        let mut st: Vec<[u16; 2]> = vec![]; let mut used = vec![[false; 2]; self.ids.len()];
        for &x in &self.units[0] { let m = !self.ctx[x as usize][1].is_empty(); st.push([x, if m { x } else { NONE }]); used[x as usize] = [true, m]; }
        for &y in &self.units[1] { if !used[y as usize][1] { st.push([NONE, y]); } }
        let n = st.len(); self.load(&st, vec![[Ed::Bad; 2]; n]); assert!(self.settle(r));
        let rs = self.reset(); let pen = !rs as i32;
        for &(x, y) in seedp { let (i, j) = (self.at[x as usize][0], self.at[y as usize][1]); if i != NONE && j != NONE && i != j { let (i, j) = ((i - L) as usize, (j - L) as usize); if self.st[i][1] == NONE && self.st[j][0] == NONE { self.merge(i, j, r, rs); } } }
        let mut hot: std::collections::HashSet<(u16, u16)> = Default::default();
        let mut best = (self.st.clone(), self.ed.clone()); let mut cur = best.clone();
        for k in 0..rounds {
            if k > 0 {
                let c = cur.clone(); self.load(&c.0, c.1);
                for _ in 0..1 + r.n(3) {
                    let i = r.n(self.st.len()); let s = self.st[i];
                    if s[0] != NONE && s[1] != NONE && (s[0] != s[1] || r.n(3) == 0) {
                        // splitting only makes edges direct again, but relays through them may need repair
                        let sv = (self.st.clone(), self.ed.clone());
                        self.st[i][1] = NONE; self.st.push([NONE, s[1]]); self.ed.push([Ed::Bad; 2]);
                        let (a, b) = (self.st.clone(), self.ed.clone()); self.load(&a, b);
                        if !self.settle(r) { self.load(&sv.0, sv.1); }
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
            let full = k == 0 || k % 40 == 0;
            let mut c: Vec<(u16, u16)> = if full { let mut v = vec![]; for s in &self.st { if s[1] == NONE { for t in &self.st { if t[0] == NONE { v.push((s[0], t[1])); } } } } v } else { hot.iter().copied().collect() };
            c.sort(); for i in (1..c.len()).rev() { c.swap(i, r.n(i + 1)); }
            for (x, y) in c { let (i, j) = ((self.at[x as usize][0] - L) as usize, (self.at[y as usize][1] - L) as usize);
                if i != j && self.st[i][1] == NONE && self.st[j][0] == NONE && self.merge(i, j, r, rs) { hot.insert((x, y)); } }
            // nodes split earlier may always be rejoined
            for x in 6..self.ids.len() { let [a, b] = self.at[x]; if a != NONE && b != NONE && a != b { let (i, j) = ((a - L) as usize, (b - L) as usize); if self.st[i][1] == NONE && self.st[j][0] == NONE { self.merge(i, j, r, rs); } } }
            if self.st.len() <= cur.0.len() || r.n(30) == 0 && self.st.len() <= best.0.len() + 1 { cur = (self.st.clone(), self.ed.clone()); }
            if self.st.len() < best.0.len() { best = cur.clone(); if best.0.len() < cur.0.len() { cur = best.clone(); } }
        }
        let b = best.clone(); self.load(&b.0, b.1);
        (self.st.len() as i32 + pen, Sol { st: self.st.clone() })
    }
    /// Layout wires: signed successor labels, two per state (read 0, read 1); negative = move right.
    pub fn wires(&self) -> (u16, u16, i32, Vec<i32>) {
        let mut w: Vec<i32> = self.ed.iter().flat_map(|e| e.iter().map(|x| match x { Ed::To(t) => *t as i32, Ed::Via(t) => -(*t as i32), Ed::Bad => panic!() }).collect::<Vec<_>>()).collect();
        let mut reset = self.ed.iter().position(|e| e[0] == Ed::To(4) && matches!(e[1], Ed::To(t) if t >= L && self.ed[(t - L) as usize][1] == Ed::To(3))).map_or(-1, |x| x as i32 + 6);
        if reset < 0 { // dedicated state: read 0 -> star; read 1 -> a state that sends 1 to Z
            let z = self.ed.iter().position(|e| e[1] == Ed::To(3)).expect("no state reads Z on 1") as i32 + 6;
            reset = w.len() as i32 / 2 + 6; w.push(4); w.push(z);
        }
        (self.at[self.root as usize][0], self.at[self.head as usize][1], reset, w)
    }
}
