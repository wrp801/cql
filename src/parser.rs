//! Lightweight structure on top of the token stream: a paren tree, statements,
//! and top-level clauses. This is intentionally not a full SQL grammar.

use crate::token::{is_join, Kind, Token};

#[derive(Debug, Clone)]
pub enum Node {
    Tok(Token),
    Paren { children: Vec<Node>, closed: bool },
}

impl Node {
    pub fn tok(&self) -> Option<&Token> {
        match self {
            Node::Tok(t) => Some(t),
            _ => None,
        }
    }

    pub fn is_kw(&self, w: &str) -> bool {
        self.tok().is_some_and(|t| t.is_kw(w))
    }

    pub fn is_kind(&self, k: Kind) -> bool {
        self.tok().is_some_and(|t| t.kind == k)
    }

    pub fn is_comment(&self) -> bool {
        self.tok().is_some_and(|t| t.is_comment())
    }
}

pub fn build_tree(tokens: Vec<Token>) -> Vec<Node> {
    let mut stack: Vec<Vec<Node>> = vec![Vec::new()];
    for t in tokens {
        match t.kind {
            Kind::LParen => stack.push(Vec::new()),
            Kind::RParen if stack.len() > 1 => {
                let children = stack.pop().unwrap();
                stack.last_mut().unwrap().push(Node::Paren {
                    children,
                    closed: true,
                });
            }
            _ => stack.last_mut().unwrap().push(Node::Tok(t)),
        }
    }
    while stack.len() > 1 {
        let children = stack.pop().unwrap();
        stack.last_mut().unwrap().push(Node::Paren {
            children,
            closed: false,
        });
    }
    stack.pop().unwrap()
}

/// First node that is not a comment or Jinja statement tag.
pub fn first_significant(nodes: &[Node]) -> Option<&Node> {
    nodes
        .iter()
        .find(|n| !n.is_comment() && !n.is_kind(Kind::JinjaStmt))
}

/// A paren group whose content is a query.
pub fn is_subquery(children: &[Node]) -> bool {
    first_significant(children).is_some_and(|n| n.is_kw("SELECT") || n.is_kw("WITH"))
}

pub enum Terminator {
    None,
    Semi,
    Go,
}

pub struct Statement {
    pub nodes: Vec<Node>,
    pub term: Terminator,
}

pub fn split_statements(nodes: Vec<Node>) -> Vec<Statement> {
    let mut out = Vec::new();
    let mut cur = Vec::new();
    for n in nodes {
        let term = match &n {
            Node::Tok(t) if t.kind == Kind::Semi => Some(Terminator::Semi),
            Node::Tok(t) if t.is_kw("GO") => Some(Terminator::Go),
            _ => None,
        };
        match term {
            Some(term) => out.push(Statement {
                nodes: std::mem::take(&mut cur),
                term,
            }),
            None => cur.push(n),
        }
    }
    if !cur.is_empty() {
        out.push(Statement {
            nodes: cur,
            term: Terminator::None,
        });
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClauseKind {
    Preamble,
    Select,
    Into,
    From,
    Join,
    On,
    Where,
    GroupBy,
    Having,
    OrderBy,
    SetOp,
    InsertInto,
    Values,
    Update,
    SetList,
    Exec,
    Generic,
}

pub struct Clause {
    pub kind: ClauseKind,
    /// Own-line comments that preceded the clause keyword.
    pub comments: Vec<Node>,
    pub keyword: Option<Token>,
    pub body: Vec<Node>,
}

fn starter(t: &Token, current: ClauseKind) -> Option<ClauseKind> {
    if t.kind != Kind::Keyword {
        return None;
    }
    let u = t.upper();
    let kind = match u.as_str() {
        "SELECT" => ClauseKind::Select,
        "INTO" if current == ClauseKind::Select => ClauseKind::Into,
        "FROM" => ClauseKind::From,
        "ON" if current == ClauseKind::Join => ClauseKind::On,
        "WHERE" => ClauseKind::Where,
        "GROUP BY" => ClauseKind::GroupBy,
        "HAVING" => ClauseKind::Having,
        "ORDER BY" => ClauseKind::OrderBy,
        "UNION" | "UNION ALL" | "EXCEPT" | "INTERSECT" => ClauseKind::SetOp,
        "INSERT INTO" | "INSERT" => ClauseKind::InsertInto,
        "VALUES" => ClauseKind::Values,
        "UPDATE" => ClauseKind::Update,
        "SET" if current == ClauseKind::Update => ClauseKind::SetList,
        "EXEC" | "EXECUTE" => ClauseKind::Exec,
        "SET"
        | "DELETE"
        | "DELETE FROM"
        | "DECLARE"
        | "BEGIN TRANSACTION"
        | "BEGIN TRAN"
        | "COMMIT"
        | "COMMIT TRANSACTION"
        | "COMMIT TRAN"
        | "ROLLBACK"
        | "ROLLBACK TRANSACTION"
        | "ROLLBACK TRAN"
        | "BEGIN TRY"
        | "END TRY"
        | "BEGIN CATCH"
        | "END CATCH"
        | "BEGIN"
        | "END"
        | "CREATE"
        | "ALTER"
        | "DROP"
        | "TRUNCATE"
        | "PRINT"
        | "MERGE"
        | "RETURN"
        | "THROW" => ClauseKind::Generic,
        _ if is_join(&u) => ClauseKind::Join,
        _ => return None,
    };
    Some(kind)
}

/// Split a statement's top-level nodes into clauses.
pub fn split_clauses(nodes: &[Node]) -> Vec<Clause> {
    let mut clauses: Vec<Clause> = vec![Clause {
        kind: ClauseKind::Preamble,
        comments: Vec::new(),
        keyword: None,
        body: Vec::new(),
    }];
    let mut case_depth = 0usize;
    for n in nodes {
        if let Node::Tok(t) = n {
            if t.is_kw("CASE") {
                case_depth += 1;
            } else if t.is_kw("END") && case_depth > 0 {
                case_depth -= 1;
                clauses.last_mut().unwrap().body.push(n.clone());
                continue;
            }
            if case_depth == 0 {
                let current = clauses.last().unwrap().kind;
                if let Some(kind) = starter(t, current) {
                    // Own-line comments at the end of the previous clause belong to this one.
                    let prev = &mut clauses.last_mut().unwrap().body;
                    let mut split = prev.len();
                    while split > 0
                        && prev[split - 1]
                            .tok()
                            .is_some_and(|t| t.is_comment() && t.nl_before)
                    {
                        split -= 1;
                    }
                    let comments = prev.split_off(split);
                    clauses.push(Clause {
                        kind,
                        comments,
                        keyword: Some(t.clone()),
                        body: Vec::new(),
                    });
                    continue;
                }
            }
        }
        clauses.last_mut().unwrap().body.push(n.clone());
    }
    if clauses[0].body.is_empty() {
        clauses.remove(0);
    }
    clauses
}

/// Split on top-level commas, dropping empty items (dangling commas).
pub fn split_commas(nodes: &[Node]) -> Vec<Vec<Node>> {
    let mut items: Vec<Vec<Node>> = vec![Vec::new()];
    for n in nodes {
        if n.is_kind(Kind::Comma) {
            items.push(Vec::new());
        } else {
            items.last_mut().unwrap().push(n.clone());
        }
    }
    // A trailing comment right after a comma belongs to the previous item.
    for i in 1..items.len() {
        while items[i]
            .first()
            .and_then(|n| n.tok())
            .is_some_and(|t| t.kind == Kind::LineComment && !t.nl_before)
        {
            let c = items[i].remove(0);
            items[i - 1].push(c);
        }
    }
    let mut out: Vec<Vec<Node>> = Vec::new();
    for item in items {
        if item.iter().all(|n| n.is_comment()) {
            // Comment-only fragment: keep it attached to the previous item.
            match out.last_mut() {
                Some(prev) => prev.extend(item),
                None if !item.is_empty() => out.push(item),
                None => {}
            }
        } else {
            out.push(item);
        }
    }
    out
}

/// Split a condition list on top-level AND/OR (respecting BETWEEN ... AND).
pub fn split_conditions(nodes: &[Node]) -> Vec<Vec<Node>> {
    let mut out: Vec<Vec<Node>> = vec![Vec::new()];
    let mut between = false;
    let mut case_depth = 0usize;
    for n in nodes {
        if n.is_kw("CASE") {
            case_depth += 1;
        } else if n.is_kw("END") && case_depth > 0 {
            case_depth -= 1;
        } else if case_depth == 0 && n.is_kw("BETWEEN") {
            between = true;
        } else if case_depth == 0 && (n.is_kw("AND") || n.is_kw("OR")) {
            if n.is_kw("AND") && between {
                between = false;
            } else if !out.last().unwrap().is_empty() {
                out.push(Vec::new());
            }
        }
        out.last_mut().unwrap().push(n.clone());
    }
    out.retain(|c| !c.is_empty());
    out
}

/// Split an item into (leading own-line comments, body, trailing comments).
pub fn split_comments(item: &[Node]) -> (&[Node], &[Node], &[Node]) {
    let mut start = 0;
    while start < item.len() && item[start].is_comment() {
        start += 1;
    }
    let mut end = item.len();
    while end > start && item[end - 1].is_comment() {
        end -= 1;
    }
    (&item[..start], &item[start..end], &item[end..])
}
