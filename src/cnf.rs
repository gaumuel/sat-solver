use std::fmt;

/// A literal is a variable (positive) or its negation (negative).
/// Internally stored as a non-zero integer: positive for positive literals, negative for negative.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Literal(pub i32);

#[allow(dead_code)]
impl Literal {
    pub fn var(&self) -> usize {
        self.0.unsigned_abs() as usize
    }

    pub fn is_positive(&self) -> bool {
        self.0 > 0
    }

    pub fn negate(&self) -> Self {
        Literal(-self.0)
    }
}

impl fmt::Display for Literal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A clause is a disjunction of literals.
#[derive(Debug, Clone)]
pub struct Clause {
    pub literals: Vec<Literal>,
}

impl Clause {
    pub fn new(literals: Vec<Literal>) -> Self {
        Clause { literals }
    }
}

/// CNF formula: conjunction of clauses.
#[derive(Debug, Clone)]
pub struct Cnf {
    pub num_vars: usize,
    pub clauses: Vec<Clause>,
}

impl Cnf {
    pub fn new(num_vars: usize) -> Self {
        Cnf {
            num_vars,
            clauses: Vec::new(),
        }
    }

    pub fn add_clause(&mut self, literals: Vec<i32>) {
        self.clauses
            .push(Clause::new(literals.into_iter().map(Literal).collect()));
    }
}

/// Parse a DIMACS CNF file.
#[allow(dead_code)]
pub fn parse_dimacs(input: &str) -> Result<Cnf, String> {
    let mut num_vars = 0;
    let mut clauses = Vec::new();

    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('c') {
            continue;
        }
        if line.starts_with('p') {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() < 3 {
                return Err("Invalid problem line".into());
            }
            num_vars = parts[2].parse::<usize>().map_err(|e| e.to_string())?;
            continue;
        }
        let lits: Vec<i32> = line
            .split_whitespace()
            .filter_map(|s| s.parse::<i32>().ok())
            .collect();
        if !lits.is_empty() {
            // Remove trailing 0 (DIMACS terminator)
            let lits = if lits.last() == Some(&0) {
                &lits[..lits.len() - 1]
            } else {
                &lits[..]
            };
            if !lits.is_empty() {
                clauses.push(lits.to_vec());
            }
        }
    }

    let mut cnf = Cnf::new(num_vars);
    for clause in clauses {
        cnf.add_clause(clause);
    }
    Ok(cnf)
}
