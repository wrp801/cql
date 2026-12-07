use crate::config::{Case, Commas, FormatConfig, Layout};
use crate::parser::{
    first_significant, is_subquery, split_clauses, split_commas, split_comments, split_conditions,
    split_statements, ClauseKind, Node, Terminator,
};
use crate::token::{jinja_role, JinjaRole, Kind, Token};

/// What was last written on the current line (drives spacing).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Prev {
    Start,
    Operand,
    Keyword,
    Func,
    Open,
    Dot,
    Comma,
    Op,
    Unary,
    LeadComma,
}

/// Class of the token about to be written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cls {
    Word,
    Open,
    Close,
    Comma,
    Semi,
    Dot,
    Op,
}

pub struct Printer<'a> {
    cfg: &'a FormatConfig,
    out: String,
    cur: String,
    /// Logical indent of the current line (excluding Jinja block depth).
    cur_indent: usize,
    /// Physical indent of the current line, fixed when its first text is written.
    cur_phys: usize,
    prev: Prev,
    prev_jinja: bool,
    jinja_depth: usize,
    /// The next write must start a new line (after a line comment or Jinja tag).
    force_break: bool,
}

impl<'a> Printer<'a> {
    pub fn new(cfg: &'a FormatConfig) -> Self {
        Printer {
            cfg,
            out: String::new(),
            cur: String::new(),
            cur_indent: 0,
            cur_phys: 0,
            prev: Prev::Start,
            prev_jinja: false,
            jinja_depth: 0,
            force_break: false,
        }
    }

    pub fn finish(mut self) -> String {
        self.flush();
        let trimmed = self.out.trim_end();
        if trimmed.is_empty() {
            String::new()
        } else {
            format!("{trimmed}\n")
        }
    }

    // ---------------------------------------------------------------- output

    fn flush(&mut self) {
        let line = self.cur.trim_end();
        if !line.is_empty() {
            self.out
                .push_str(&" ".repeat(self.cur_phys * self.cfg.tab_size));
            self.out.push_str(line);
            self.out.push('\n');
        }
        self.cur.clear();
    }

    fn newline(&mut self, indent: usize) {
        self.flush();
        self.cur_indent = indent;
        self.prev = Prev::Start;
        self.prev_jinja = false;
        self.force_break = false;
    }

    fn needs_space(&self, cls: Cls, ws_before: bool, is_jinja: bool) -> bool {
        if (is_jinja || self.prev_jinja) && !ws_before {
            return false;
        }
        if matches!(cls, Cls::Close | Cls::Comma | Cls::Semi | Cls::Dot) {
            return false;
        }
        if matches!(
            self.prev,
            Prev::Start | Prev::Open | Prev::Dot | Prev::Unary | Prev::LeadComma
        ) {
            return false;
        }
        !(cls == Cls::Open && self.prev == Prev::Func)
    }

    fn emit(&mut self, text: &str, cls: Cls, prev: Prev, ws_before: bool, is_jinja: bool) {
        if self.force_break {
            self.newline(self.cur_indent);
        }
        if self.cur.is_empty() {
            self.cur_phys = self.cur_indent + self.jinja_depth;
        } else if self.needs_space(cls, ws_before, is_jinja)
            // `- -1` must not become `--1`, which is a comment
            || (self.cur.ends_with('-') && text.starts_with('-'))
        {
            self.cur.push(' ');
        }
        self.cur.push_str(text);
        self.prev = prev;
        self.prev_jinja = is_jinja;
    }

    /// Append directly to the current line (used for trailing commas).
    fn glue(&mut self, text: &str) {
        if self.cur.is_empty() {
            self.emit(text, Cls::Comma, Prev::Comma, false, false);
        } else {
            self.cur.push_str(text);
            self.prev = Prev::Comma;
            self.prev_jinja = false;
        }
    }

    fn kw(&self, text: &str) -> String {
        match self.cfg.case {
            Case::Lower => text.to_lowercase(),
            Case::Upper => text.to_uppercase(),
        }
    }

    fn leading(&self) -> bool {
        self.cfg.commas == Commas::Leading
    }

    fn write_token(&mut self, t: &Token) {
        let ws = t.ws_before;
        match t.kind {
            Kind::Keyword => {
                let s = self.kw(&t.text);
                self.emit(&s, Cls::Word, Prev::Keyword, ws, false);
            }
            Kind::Function => {
                let s = self.kw(&t.text);
                self.emit(&s, Cls::Word, Prev::Func, ws, false);
            }
            Kind::Call => self.emit(&t.text, Cls::Word, Prev::Func, ws, false),
            Kind::Ident | Kind::Number | Kind::Str => {
                self.emit(&t.text, Cls::Word, Prev::Operand, ws, false)
            }
            Kind::JinjaExpr => self.emit(&t.text, Cls::Word, Prev::Operand, ws, true),
            Kind::Star => {
                if self.prev == Prev::Operand {
                    self.emit("*", Cls::Op, Prev::Op, ws, false);
                } else {
                    self.emit("*", Cls::Word, Prev::Operand, ws, false);
                }
            }
            Kind::Op => {
                let unary = (t.text == "-" || t.text == "+") && self.prev != Prev::Operand;
                let prev = if unary { Prev::Unary } else { Prev::Op };
                self.emit(&t.text, Cls::Op, prev, ws, false);
            }
            Kind::Comma => self.emit(",", Cls::Comma, Prev::Comma, ws, false),
            Kind::Semi => self.emit(";", Cls::Semi, Prev::Operand, ws, false),
            Kind::Dot => self.emit(".", Cls::Dot, Prev::Dot, ws, false),
            Kind::LParen => self.emit("(", Cls::Open, Prev::Open, ws, false),
            Kind::RParen => self.emit(")", Cls::Close, Prev::Operand, ws, false),
            Kind::LineComment | Kind::BlockComment | Kind::JinjaComment => self.write_comment(t),
            Kind::JinjaStmt => self.write_jinja_stmt(t),
        }
    }

    fn write_comment(&mut self, t: &Token) {
        if t.nl_before && !self.cur.is_empty() {
            self.newline(self.cur_indent);
        }
        self.emit(&t.text, Cls::Word, Prev::Operand, true, false);
        if t.kind == Kind::LineComment || t.nl_before {
            self.force_break = true;
        }
    }

    fn write_jinja_stmt(&mut self, t: &Token) {
        if !self.cur.is_empty() || self.force_break {
            self.newline(self.cur_indent);
        }
        let role = jinja_role(&t.text);
        if matches!(role, JinjaRole::Close | JinjaRole::Mid) {
            self.jinja_depth = self.jinja_depth.saturating_sub(1);
        }
        self.emit(&t.text, Cls::Word, Prev::Operand, true, false);
        if matches!(role, JinjaRole::Open | JinjaRole::Mid) {
            self.jinja_depth += 1;
        }
        self.force_break = true;
    }

    // ----------------------------------------------------------- expressions

    /// Print nodes on the current line(s). `case_multi` lays out top-level CASE
    /// expressions over several lines; inside function parens they stay inline.
    fn print_inline(&mut self, nodes: &[Node], case_multi: bool) {
        let mut i = 0;
        while i < nodes.len() {
            match &nodes[i] {
                Node::Paren { children, closed } => self.write_paren(children, *closed),
                Node::Tok(t) => {
                    if case_multi && t.is_kw("CASE") {
                        if let Some(end) = find_case_end(nodes, i) {
                            self.print_case(&nodes[i..=end]);
                            i = end + 1;
                            continue;
                        }
                    }
                    self.write_token(t);
                }
            }
            i += 1;
        }
    }

    fn write_paren(&mut self, children: &[Node], closed: bool) {
        self.emit("(", Cls::Open, Prev::Open, true, false);
        if is_subquery(children) {
            let base = self.cur_indent;
            self.newline(base + 1);
            self.print_query(children, base + 1);
            self.newline(base);
        } else {
            self.print_inline(children, false);
        }
        if closed {
            self.emit(")", Cls::Close, Prev::Operand, false, false);
        }
    }

    fn print_case(&mut self, nodes: &[Node]) {
        let ind = self.cur_indent;
        let body = &nodes[1..nodes.len() - 1];
        let mut segs: Vec<&[Node]> = Vec::new();
        let mut depth = 0usize;
        let mut start = 0;
        for (i, n) in body.iter().enumerate() {
            if n.is_kw("CASE") {
                depth += 1;
            } else if n.is_kw("END") && depth > 0 {
                depth -= 1;
            } else if depth == 0 && (n.is_kw("WHEN") || n.is_kw("ELSE")) {
                segs.push(&body[start..i]);
                start = i;
            }
        }
        segs.push(&body[start..]);

        self.print_inline(&nodes[..1], false);
        self.print_inline(segs[0], true); // simple-case operand
        for seg in &segs[1..] {
            self.newline(ind + 1);
            self.print_inline(seg, true);
        }
        self.newline(ind);
        self.print_inline(&nodes[nodes.len() - 1..], false);
    }

    /// One item per line at `ind`, honoring the comma style.
    fn print_list(&mut self, nodes: &[Node], ind: usize) {
        let items = split_commas(nodes);
        let n = items.len();
        for (k, item) in items.iter().enumerate() {
            let (lead, body, trail) = split_comments(item);
            for c in lead {
                self.newline(ind);
                self.print_inline(std::slice::from_ref(c), false);
            }
            self.newline(ind);
            if k > 0 && self.leading() && !body.is_empty() {
                self.emit(",", Cls::Comma, Prev::LeadComma, false, false);
            }
            self.print_inline(body, true);
            if k + 1 < n && !self.leading() {
                self.glue(",");
            }
            self.print_inline(trail, false);
        }
    }

    /// All items on the current line, `a, b, c`.
    fn print_inline_list(&mut self, nodes: &[Node]) {
        for (k, item) in split_commas(nodes).iter().enumerate() {
            if k > 0 {
                self.emit(",", Cls::Comma, Prev::Comma, false, false);
            }
            self.print_inline(item, true);
        }
    }

    /// AND/OR conditions, one per line at `ind`. With `first_inline` the first
    /// condition stays on the current (keyword) line.
    fn print_conditions(&mut self, nodes: &[Node], ind: usize, first_inline: bool) {
        for (k, cond) in split_conditions(nodes).iter().enumerate() {
            if !(k == 0 && first_inline) {
                self.newline(ind);
            }
            self.print_inline(cond, true);
        }
    }

    // ------------------------------------------------------------ statements

    pub fn print_statements(&mut self, nodes: &[Node]) {
        for st in split_statements(nodes.to_vec()) {
            if !st.nodes.is_empty() {
                self.print_query(&st.nodes, 0);
            }
            match st.term {
                Terminator::None => {}
                Terminator::Semi => self.emit(";", Cls::Semi, Prev::Operand, false, false),
                Terminator::Go => {
                    self.newline(0);
                    let s = self.kw("go");
                    self.emit(&s, Cls::Word, Prev::Keyword, true, false);
                    self.newline(0);
                }
            }
        }
    }

    fn print_query(&mut self, nodes: &[Node], ind: usize) {
        let mut rest = nodes;
        if first_significant(nodes).is_some_and(|n| n.is_kw("WITH")) {
            let with_idx = nodes.iter().position(|n| n.is_kw("WITH")).unwrap();
            let end = (with_idx + 1..nodes.len())
                .find(|&i| {
                    nodes[i].tok().is_some_and(|t| {
                        t.kind == Kind::Keyword
                            && matches!(
                                t.upper().as_str(),
                                "SELECT"
                                    | "INSERT"
                                    | "INSERT INTO"
                                    | "UPDATE"
                                    | "DELETE"
                                    | "DELETE FROM"
                                    | "MERGE"
                            )
                    })
                })
                .unwrap_or(nodes.len());
            self.newline(ind);
            self.print_inline(&nodes[..=with_idx], false);
            let items = split_commas(&nodes[with_idx + 1..end]);
            let n = items.len();
            for (k, item) in items.iter().enumerate() {
                let (lead, body, trail) = split_comments(item);
                for c in lead {
                    self.newline(ind);
                    self.print_inline(std::slice::from_ref(c), false);
                }
                if k > 0 || !lead.is_empty() {
                    self.newline(ind);
                }
                self.print_inline(body, true);
                if k + 1 < n {
                    self.glue(",");
                }
                self.print_inline(trail, false);
            }
            rest = &nodes[end..];
        }
        self.print_clauses(rest, ind);
    }

    fn print_clauses(&mut self, nodes: &[Node], ind: usize) {
        let mut star_pending = false;
        for cl in split_clauses(nodes) {
            let inline_from = star_pending && cl.kind == ClauseKind::From && cl.comments.is_empty();
            star_pending = false;
            for c in &cl.comments {
                self.newline(ind);
                self.print_inline(std::slice::from_ref(c), false);
            }
            let spaced_joins = self.cfg.joins == Layout::Spaced;
            match cl.kind {
                ClauseKind::On if spaced_joins => self.newline(ind + 1),
                ClauseKind::On if cl.comments.is_empty() => {}
                _ if inline_from => {}
                _ => self.newline(ind),
            }
            if let Some(kw) = &cl.keyword {
                self.write_token(kw);
            }
            let body = cl.body.as_slice();
            match cl.kind {
                ClauseKind::Select => star_pending = self.print_select(body, ind),
                ClauseKind::On if spaced_joins => self.print_conditions(body, ind + 1, true),
                ClauseKind::Where | ClauseKind::Having => {
                    let inline = self.cfg.operators == Layout::Inline;
                    self.print_conditions(body, ind + 1, inline);
                }
                ClauseKind::GroupBy | ClauseKind::OrderBy | ClauseKind::SetList => {
                    if cl.kind != ClauseKind::SetList && self.cfg.operators == Layout::Inline {
                        self.print_inline_list(body);
                    } else {
                        self.print_list(body, ind + 1);
                    }
                }
                ClauseKind::InsertInto => self.print_insert(body, ind),
                ClauseKind::Values => {
                    if split_commas(body).len() <= 1 {
                        self.print_inline(body, true);
                    } else {
                        self.print_list(body, ind + 1);
                    }
                }
                ClauseKind::Exec => self.print_exec(body, ind),
                _ => self.print_inline(body, true),
            }
        }
    }

    /// Returns true when the select list was a lone star printed inline.
    fn print_select(&mut self, body: &[Node], ind: usize) -> bool {
        let mut i = 0;
        // distinct / all / top n [percent] [with ties] stay on the select line
        while i < body.len() {
            let n = &body[i];
            if n.is_kw("DISTINCT") || n.is_kw("ALL") || n.is_kw("PERCENT") {
                self.print_inline(&body[i..=i], false);
                i += 1;
            } else if n.is_kw("TOP") {
                let end = (i + 2).min(body.len());
                self.print_inline(&body[i..end], false);
                i = end;
            } else if n.is_kw("WITH") && body.get(i + 1).is_some_and(|n| n.is_kw("TIES")) {
                self.print_inline(&body[i..i + 2], false);
                i += 2;
            } else {
                break;
            }
        }
        let rest = &body[i..];
        if rest.is_empty() {
            return false;
        }
        let items = split_commas(rest);
        if items.len() == 1 && is_star_item(&items[0]) {
            self.print_inline(rest, true);
            return true;
        }
        self.print_list(rest, ind + 1);
        false
    }

    fn print_insert(&mut self, body: &[Node], ind: usize) {
        let p = body.iter().position(|n| matches!(n, Node::Paren { .. }));
        match p.map(|p| (p, &body[p])) {
            Some((p, Node::Paren { children, closed })) if !is_subquery(children) => {
                self.print_inline(&body[..p], true);
                // Force a space even after an identifier lexed as a call: `users (`.
                if self.prev == Prev::Func {
                    self.prev = Prev::Operand;
                }
                self.emit("(", Cls::Open, Prev::Open, true, false);
                self.print_list(children, ind + 1);
                self.newline(ind);
                if *closed {
                    self.emit(")", Cls::Close, Prev::Operand, false, false);
                }
                self.print_inline(&body[p + 1..], true);
            }
            _ => self.print_inline(body, true),
        }
    }

    fn print_exec(&mut self, body: &[Node], ind: usize) {
        let is_name = |n: &Node| {
            n.tok()
                .is_some_and(|t| matches!(t.kind, Kind::Ident | Kind::JinjaExpr))
        };
        if body.is_empty() || !is_name(&body[0]) {
            self.print_inline(body, true);
            return;
        }
        let mut j = 1;
        while j + 1 < body.len() && body[j].is_kind(Kind::Dot) && is_name(&body[j + 1]) {
            j += 2;
        }
        let rest = &body[j..];
        let simple = rest.first().is_some_and(|n| {
            matches!(n, Node::Paren { .. }) || n.tok().is_some_and(|t| t.kind == Kind::Op)
        });
        if rest.is_empty() || simple {
            self.print_inline(body, true);
            return;
        }
        self.print_inline(&body[..j], true);
        self.print_list(rest, ind + 1);
    }
}

/// Index of the END matching the CASE at `start`, at the same nesting level.
fn find_case_end(nodes: &[Node], start: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (i, n) in nodes.iter().enumerate().skip(start) {
        if n.is_kw("CASE") {
            depth += 1;
        } else if n.is_kw("END") {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
    }
    None
}

/// `*` or `alias.*` (ignoring comments).
fn is_star_item(item: &[Node]) -> bool {
    let toks: Vec<&Node> = item.iter().filter(|n| !n.is_comment()).collect();
    match toks.split_last() {
        Some((last, prefix)) if last.is_kind(Kind::Star) => prefix.iter().all(|n| {
            n.tok()
                .is_some_and(|t| matches!(t.kind, Kind::Ident | Kind::Dot | Kind::JinjaExpr))
        }),
        _ => false,
    }
}
