use crate::cnf::{Cnf, Clause, Literal};

/// A literal: variable index + sign
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Lit(u32);

impl Lit {
    fn new(var: usize, sign: bool) -> Self {
        Lit(((var << 1) | if sign { 1 } else { 0 }) as u32)
    }

    fn var(&self) -> usize {
        (self.0 >> 1) as usize
    }

    fn sign(&self) -> bool {
        self.0 & 1 == 1
    }

    fn negate(&self) -> Self {
        Lit(self.0 ^ 1)
    }

    fn to_dimacs(&self) -> i32 {
        if self.sign() {
            -(self.var() as i32)
        } else {
            self.var() as i32
        }
    }

    fn from_dimacs(d: i32) -> Self {
        if d > 0 {
            Lit::new(d as usize, false)
        } else {
            Lit::new((-d) as usize, true)
        }
    }

    fn index(&self) -> usize {
        self.0 as usize
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LBool {
    True,
    False,
    Undef,
}

impl LBool {
    fn from_sign(sign: bool) -> Self {
        if sign { LBool::False } else { LBool::True }
    }
}

struct Watcher {
    cref: usize,
    blocker: Lit,
}

pub struct Solver {
    n_vars: usize,
    assigns: Vec<LBool>,
    vardata_reason: Vec<Option<usize>>,
    vardata_level: Vec<usize>,
    trail: Vec<Lit>,
    trail_lim: Vec<usize>,
    qhead: usize,
    clauses: Vec<Clause>,
    learnts: Vec<Clause>,
    watches: Vec<Vec<Watcher>>,
    seen: Vec<bool>,
    level: usize,
    ok: bool,
}

impl Solver {
    pub fn new(cnf: &Cnf) -> Self {
        let n = cnf.num_vars;
        let mut s = Solver {
            n_vars: n,
            assigns: vec![LBool::Undef; n + 2],
            vardata_reason: vec![None; n + 2],
            vardata_level: vec![0; n + 2],
            trail: Vec::new(),
            trail_lim: Vec::new(),
            qhead: 0,
            clauses: cnf.clauses.clone(),
            learnts: Vec::new(),
            watches: (0..2 * (n + 2)).map(|_| Vec::new()).collect(),
            seen: vec![false; n + 2],
            level: 0,
            ok: true,
        };
        for idx in 0..s.clauses.len() {
            s.attach_clause(idx);
        }
        s.propagate_units();
        s
    }

    fn attach_clause(&mut self, idx: usize) {
        let c = &self.clauses[idx];
        if c.literals.len() >= 2 {
            let l0 = Lit::from_dimacs(c.literals[0].0);
            let l1 = Lit::from_dimacs(c.literals[1].0);
            self.watches[l0.negate().index()].push(Watcher {
                cref: idx,
                blocker: l1,
            });
            self.watches[l1.negate().index()].push(Watcher {
                cref: idx,
                blocker: l0,
            });
        } else if c.literals.len() == 1 {
            let l0 = Lit::from_dimacs(c.literals[0].0);
            self.watches[l0.negate().index()].push(Watcher {
                cref: idx,
                blocker: l0,
            });
        }
    }

    fn attach_learnt(&mut self, idx: usize) {
        let c = &self.learnts[idx];
        let global = self.clauses.len() + idx;
        if c.literals.len() >= 2 {
            let l0 = Lit::from_dimacs(c.literals[0].0);
            let l1 = Lit::from_dimacs(c.literals[1].0);
            self.watches[l0.negate().index()].push(Watcher {
                cref: global,
                blocker: l1,
            });
            self.watches[l1.negate().index()].push(Watcher {
                cref: global,
                blocker: l0,
            });
        }
    }

    fn clause_ref(&self, cref: usize) -> &Clause {
        if cref < self.clauses.len() {
            &self.clauses[cref]
        } else {
            &self.learnts[cref - self.clauses.len()]
        }
    }

    fn clause_mut(&mut self, cref: usize) -> &mut Clause {
        if cref < self.clauses.len() {
            &mut self.clauses[cref]
        } else {
            &mut self.learnts[cref - self.clauses.len()]
        }
    }

    fn value_lit(&self, l: Lit) -> LBool {
        match self.assigns[l.var()] {
            LBool::True => {
                if l.sign() { LBool::False } else { LBool::True }
            }
            LBool::False => {
                if l.sign() { LBool::True } else { LBool::False }
            }
            LBool::Undef => LBool::Undef,
        }
    }

    pub fn solve(&mut self) -> Option<Vec<bool>> {
        if !self.ok {
            return None;
        }
        loop {
            match self.propagate() {
                Some(confl) => {
                    if self.level == 0 {
                        return None;
                    }
                    let (learnt, bt_level) = self.analyze(confl);
                    if learnt.is_empty() {
                        return None;
                    }
                    self.cancel_until(bt_level);
                    if learnt.len() == 1 {
                        self.unchecked_enqueue(learnt[0], None);
                    } else {
                        let idx = self.learnts.len();
                        self.learnts.push(Clause {
                            literals: learnt.iter().map(|l| Literal(l.to_dimacs())).collect(),
                        });
                        self.attach_learnt(idx);
                        self.unchecked_enqueue(learnt[0], Some(self.clauses.len() + idx));
                    }
                }
                None => {
                    if self.trail.len() == self.n_vars {
                        return Some(self.model());
                    }
                    self.new_decision_level();
                    self.pick_branch_lit();
                }
            }
        }
    }

    fn propagate_units(&mut self) {
        for idx in 0..self.clauses.len() {
            let c = &self.clauses[idx];
            if c.literals.len() == 1 {
                let l = Lit::from_dimacs(c.literals[0].0);
                if self.value_lit(l) == LBool::Undef {
                    self.unchecked_enqueue(l, Some(idx));
                } else if self.value_lit(l) == LBool::False {
                    self.ok = false;
                    return;
                }
            }
        }
        if let Some(_) = self.propagate() {
            self.ok = false;
        }
    }

    fn propagate(&mut self) -> Option<usize> {
        while self.qhead < self.trail.len() {
            let p = self.trail[self.qhead];
            self.qhead += 1;

            let ws_idx = p.index();
            let mut i = 0;
            while i < self.watches[ws_idx].len() {
                let blocker = self.watches[ws_idx][i].blocker;
                if self.value_lit(blocker) == LBool::True {
                    i += 1;
                    continue;
                }

                let cref = self.watches[ws_idx][i].cref;
                let c = self.clause_ref(cref);
                let false_lit = p.negate();

                if c.literals.len() == 1 {
                    let l0 = Lit::from_dimacs(c.literals[0].0);
                    if l0 == false_lit {
                        return Some(cref);
                    }
                    i += 1;
                    continue;
                }

                let l0 = Lit::from_dimacs(c.literals[0].0);
                if l0 == false_lit {
                    let cm = self.clause_mut(cref);
                    cm.literals.swap(0, 1);
                }

                let first = Lit::from_dimacs(self.clause_ref(cref).literals[0].0);

                if self.value_lit(first) == LBool::True {
                    self.watches[ws_idx][i].blocker = first;
                    i += 1;
                    continue;
                }

                let c = self.clause_ref(cref);
                let mut found = false;
                for k in 2..c.literals.len() {
                    let candidate = Lit::from_dimacs(c.literals[k].0);
                    if self.value_lit(candidate) != LBool::False {
                        let cm = self.clause_mut(cref);
                        cm.literals.swap(1, k);

                        let new_first = Lit::from_dimacs(cm.literals[0].0);
                        let new_second = Lit::from_dimacs(cm.literals[1].0);

                        self.watches[new_second.negate().index()].push(Watcher {
                            cref,
                            blocker: new_first,
                        });

                        let last = self.watches[ws_idx].len() - 1;
                        self.watches[ws_idx].swap(i, last);
                        self.watches[ws_idx].pop();
                        found = true;
                        break;
                    }
                }

                if !found {
                    if self.value_lit(first) == LBool::False {
                        return Some(cref);
                    }
                    self.unchecked_enqueue(first, Some(cref));
                    self.watches[ws_idx][i].blocker = first;
                    i += 1;
                }
            }
        }
        None
    }

    fn unchecked_enqueue(&mut self, l: Lit, reason: Option<usize>) {
        self.assigns[l.var()] = LBool::from_sign(l.sign());
        self.vardata_reason[l.var()] = reason;
        self.vardata_level[l.var()] = self.level;
        self.trail.push(l);
    }

    fn new_decision_level(&mut self) {
        self.trail_lim.push(self.trail.len());
        self.level += 1;
    }

    fn pick_branch_lit(&mut self) {
        for v in 1..=self.n_vars {
            if self.assigns[v] == LBool::Undef {
                self.unchecked_enqueue(Lit::new(v, false), None);
                return;
            }
        }
    }

    fn cancel_until(&mut self, level: usize) {
        while self.trail.len() > self.trail_lim.get(level).copied().unwrap_or(0) {
            let l = self.trail.pop().unwrap();
            self.assigns[l.var()] = LBool::Undef;
            self.vardata_reason[l.var()] = None;
        }
        while self.trail_lim.len() > level {
            self.trail_lim.pop();
        }
        self.level = level;
        self.qhead = self.trail.len().min(self.qhead);
    }

    fn analyze(&mut self, confl: usize) -> (Vec<Lit>, usize) {
        let mut out_learnt: Vec<Lit> = Vec::new();
        let mut path_c: usize = 0;
        let mut p: Option<Lit> = None;
        let mut index;

        out_learnt.push(Lit::new(0, false));

        let mut current_confl = confl;

        loop {
            let c = self.clause_ref(current_confl);
            let lits: Vec<i32> = c.literals.iter().map(|l| l.0).collect();

            let start_j = if p.is_none() { 0 } else { 1 };
            for j in start_j..lits.len() {
                let q = Lit::from_dimacs(lits[j]);
                if self.vardata_level[q.var()] > 0 && !self.seen[q.var()] {
                    self.seen[q.var()] = true;
                    if self.vardata_level[q.var()] >= self.level {
                        path_c += 1;
                    } else {
                        out_learnt.push(q);
                    }
                }
            }

            index = self.trail.len();
            loop {
                index -= 1;
                let trail_lit = self.trail[index];
                if self.seen[trail_lit.var()] {
                    p = Some(trail_lit);
                    break;
                }
            }

            let p_var = p.unwrap().var();
            self.seen[p_var] = false;
            path_c -= 1;

            if path_c == 0 {
                break;
            }

            if let Some(reason) = self.vardata_reason[p_var] {
                current_confl = reason;
            } else {
                break;
            }
        }

        out_learnt[0] = p.unwrap().negate();

        let bt_level = if out_learnt.len() == 1 {
            0
        } else {
            let mut max_idx = 1;
            for i in 2..out_learnt.len() {
                if self.vardata_level[out_learnt[i].var()]
                    > self.vardata_level[out_learnt[max_idx].var()]
                {
                    max_idx = i;
                }
            }
            out_learnt.swap(1, max_idx);
            self.vardata_level[out_learnt[1].var()]
        };

        for l in &out_learnt {
            self.seen[l.var()] = false;
        }

        (out_learnt, bt_level)
    }

    fn model(&self) -> Vec<bool> {
        let mut result = vec![false; self.n_vars + 1];
        for v in 1..=self.n_vars {
            result[v] = self.assigns[v] == LBool::True;
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cnf::Cnf;

    fn solve_cnf(num_vars: usize, clauses: Vec<Vec<i32>>) -> Option<Vec<bool>> {
        let mut cnf = Cnf::new(num_vars);
        for clause in clauses {
            cnf.add_clause(clause);
        }
        let mut solver = Solver::new(&cnf);
        solver.solve()
    }

    #[test]
    fn test_simple_sat() {
        let result = solve_cnf(2, vec![vec![1, 2], vec![-1]]);
        assert!(result.is_some());
        let m = result.unwrap();
        assert!(!m[1]);
        assert!(m[2]);
    }

    #[test]
    fn test_unsat() {
        let result = solve_cnf(1, vec![vec![1], vec![-1]]);
        assert!(result.is_none());
    }

    #[test]
    fn test_single_clause() {
        let result = solve_cnf(3, vec![vec![1, 2, 3]]);
        assert!(result.is_some());
    }

    #[test]
    fn test_unit_propagation() {
        let result = solve_cnf(2, vec![vec![1], vec![-1, 2]]);
        assert!(result.is_some());
        let m = result.unwrap();
        assert!(m[1]);
        assert!(m[2]);
    }

    #[test]
    fn test_three_vars() {
        let result = solve_cnf(3, vec![vec![1, 2], vec![-2, 3], vec![-1], vec![-3]]);
        assert!(result.is_none());
    }

    #[test]
    fn test_easy_sat() {
        let result = solve_cnf(2, vec![vec![1, 2], vec![-1, -2]]);
        assert!(result.is_some());
    }
}
