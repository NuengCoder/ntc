//! Tree-walking evaluator for qel programs.

use std::collections::{HashMap, HashSet};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;

use regex::Regex;

use super::ast::*;
use super::error::{QelError, Span};
use super::fields::{self, InputFormat, ReaderOptions};
use super::value::{parse_number, Value};
use crate::shell::commands::builtin::nprintf::format_output;
use crate::utils::paths::expand_path_buf;

#[derive(Debug, Clone)]
pub(crate) struct Source {
    pub name: String,
    pub text: String,
}

#[derive(Debug, Clone)]
pub(crate) struct RunOptions {
    pub awk: bool,
    pub hash_order: bool,
    pub allow_system: bool,
    pub header: bool,
    pub format: InputFormat,
    pub initial: Vec<(String, Value)>,
}

impl Default for RunOptions {
    fn default() -> Self {
        Self {
            awk: false,
            hash_order: false,
            allow_system: false,
            header: false,
            format: InputFormat::Text,
            initial: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
enum Flow {
    Normal,
    Break,
    Continue,
    Next,
    NextFile,
    Return(Value),
    Exit(i32),
}

pub(crate) fn execute<W: Write>(
    program: Program,
    sources: &[Source],
    options: RunOptions,
    out: &mut W,
) -> Result<i32, QelError> {
    let mut engine = Engine::new(program, options, out);
    engine.run(sources)
}

struct Engine<'w> {
    out: &'w mut dyn Write,
    options: RunOptions,
    vars: HashMap<String, Value>,
    functions: HashMap<String, Function>,
    begin: Vec<Stmt>,
    rules: Vec<Rule>,
    end: Vec<Stmt>,
    record: String,
    fields: Vec<String>,
    names: Option<Vec<String>>,
    range_active: Vec<bool>,
    regex_cache: HashMap<String, Regex>,
    rng: u64,
    pending_flow: Option<Flow>,
    truncated: HashSet<PathBuf>,
    function_depth: usize,
}

impl<'w> Engine<'w> {
    fn new(program: Program, options: RunOptions, out: &'w mut dyn Write) -> Self {
        let mut functions = HashMap::new();
        for function in program.functions {
            functions.insert(function.name.clone(), function);
        }
        let begin = program.begin;
        let rules = program.rules;
        let end = program.end;
        let mut vars = HashMap::new();
        for (key, value) in [
            ("FS", " "),
            ("OFS", " "),
            ("ORS", "\n"),
            ("RS", "\n"),
            ("SUBSEP", "\u{1c}"),
            ("CONVFMT", "%.6g"),
            ("OFMT", "%.6g"),
            ("FILENAME", ""),
            ("RSTART", "0"),
            ("RLENGTH", "-1"),
            ("NF", "0"),
            ("NR", "0"),
            ("FNR", "0"),
        ] {
            vars.insert(key.to_string(), Value::Str(value.to_string()));
        }
        for (key, value) in options.initial.iter() {
            vars.insert(key.clone(), value.clone());
        }
        let range_active = vec![false; rules.len()];
        Self {
            out,
            options,
            vars,
            functions,
            begin,
            rules,
            end,
            record: String::new(),
            fields: Vec::new(),
            names: None,
            range_active,
            regex_cache: HashMap::new(),
            rng: 0x9e37_79b9_7f4a_7c15,
            pending_flow: None,
            truncated: HashSet::new(),
            function_depth: 0,
        }
    }

    fn run(&mut self, sources: &[Source]) -> Result<i32, QelError> {
        let begin_flow = self.exec_stmts(&self.program_begin())?;
        let mut exit_code = 0i32;
        let mut exited = false;
        match begin_flow {
            Flow::Normal => {}
            Flow::Exit(code) => {
                exit_code = code;
                exited = true;
            }
            Flow::Break | Flow::Continue => {
                return Err(QelError::runtime(
                    Span::new(0, 0),
                    "break/continue outside a loop",
                ))
            }
            Flow::Return(_) => {
                return Err(QelError::runtime(
                    Span::new(0, 0),
                    "return outside a function",
                ))
            }
            Flow::Next | Flow::NextFile => {
                return Err(QelError::runtime(
                    Span::new(0, 0),
                    "next/nextfile outside a record action",
                ))
            }
        }

        if !exited {
            'sources: for source in sources {
                self.vars
                    .insert("FILENAME".into(), Value::Str(source.name.clone()));
                self.vars.insert("FNR".into(), Value::Num(0.0));
                let reader_options = ReaderOptions {
                    format: self.options.format,
                    fs: self.var_string("FS"),
                    rs: self.var_string("RS"),
                    header: self.options.header,
                };
                let records = fields::read_records(&source.text, &reader_options)
                    .map_err(|e| QelError::input(format!("{}: {}", source.name, e.message)))?;
                let mut fnr = 0.0;
                for record in records {
                    fnr += 1.0;
                    let nr = self.var_number("NR") + 1.0;
                    self.vars.insert("NR".into(), Value::Num(nr));
                    self.vars.insert("FNR".into(), Value::Num(fnr));
                    self.set_record(record);
                    match self.exec_rules()? {
                        Flow::Normal | Flow::Next => {}
                        Flow::NextFile => continue 'sources,
                        Flow::Exit(code) => {
                            exit_code = code;
                            break 'sources;
                        }
                        Flow::Break | Flow::Continue => {
                            return Err(QelError::runtime(
                                Span::new(0, 0),
                                "break/continue outside a loop",
                            ))
                        }
                        Flow::Return(_) => {
                            return Err(QelError::runtime(
                                Span::new(0, 0),
                                "return outside a function",
                            ))
                        }
                    }
                }
            }
        }

        let end_flow = self.exec_stmts(&self.program_end())?;
        match end_flow {
            Flow::Normal => {}
            Flow::Exit(code) => exit_code = code,
            Flow::Break | Flow::Continue => {
                return Err(QelError::runtime(
                    Span::new(0, 0),
                    "break/continue outside a loop",
                ))
            }
            Flow::Return(_) => {
                return Err(QelError::runtime(
                    Span::new(0, 0),
                    "return outside a function",
                ))
            }
            Flow::Next | Flow::NextFile => {
                return Err(QelError::runtime(
                    Span::new(0, 0),
                    "next/nextfile outside a record action",
                ))
            }
        }
        Ok(exit_code)
    }

    // The program is stored by value in the engine so these helpers can hand
    // out copies without borrowing the whole engine mutably.
    fn program_begin(&self) -> Vec<Stmt> {
        self.begin.clone()
    }

    fn program_end(&self) -> Vec<Stmt> {
        self.end.clone()
    }

    fn program_rules(&self) -> Vec<Rule> {
        self.rules.clone()
    }

    // ── record / variable helpers ────────────────────────────────────────

    fn set_record(&mut self, record: fields::Record) {
        self.fields = record.fields;
        self.names = record.names;
        self.record = record.raw;
        self.sync_nf();
    }

    fn sync_nf(&mut self) {
        self.vars
            .insert("NF".into(), Value::Num(self.fields.len() as f64));
    }

    fn var_string(&self, name: &str) -> String {
        self.vars.get(name).map(|v| v.string()).unwrap_or_default()
    }

    fn var_number(&self, name: &str) -> f64 {
        self.vars
            .get(name)
            .map(|v| v.number(self.options.awk))
            .unwrap_or(0.0)
    }

    fn eval_string(&mut self, expr: &Expr) -> Result<String, QelError> {
        let value = self.eval(expr)?;
        Ok(self.value_string(&value))
    }

    /// awk string conversion (`CONVFMT`) for concatenation, keys and
    /// comparisons. Default qel mode keeps full-precision number output.
    fn value_string(&self, value: &Value) -> String {
        if self.options.awk {
            value.string_with(&self.var_string("CONVFMT"))
        } else {
            value.string()
        }
    }

    /// `print` conversion uses OFMT rather than CONVFMT.
    fn print_string(&self, value: &Value) -> String {
        if self.options.awk {
            value.string_with(&self.var_string("OFMT"))
        } else {
            value.string()
        }
    }

    fn set_var(&mut self, name: &str, value: Value) {
        if name == "NF" {
            let n = value.number(self.options.awk).max(0.0) as usize;
            self.fields.resize(n, String::new());
            self.record = self.fields.join(&self.var_string("OFS"));
        }
        self.vars.insert(name.to_string(), value);
    }

    fn field_by_name(&self, name: &str) -> Option<usize> {
        self.names
            .as_ref()
            .and_then(|names| names.iter().position(|n| n == name))
            .map(|i| i + 1)
    }

    fn read_field(&mut self, index: usize, _span: Span) -> Result<Value, QelError> {
        if index == 0 {
            return Ok(Value::input_string(self.record.clone()));
        }
        Ok(Value::input_string(
            self.fields.get(index - 1).cloned().unwrap_or_default(),
        ))
    }

    fn write_field(&mut self, index: usize, value: Value, span: Span) -> Result<Value, QelError> {
        let text = self.value_string(&value);
        if index == 0 {
            self.record = text;
            self.fields = self.split_record(&self.record.clone(), span)?;
            self.sync_nf();
            return Ok(value);
        }
        if index > 1_000_000 {
            return Err(QelError::runtime(
                span,
                format!("field index {index} exceeds the limit of 1000000"),
            ));
        }
        while self.fields.len() < index {
            self.fields.push(String::new());
        }
        self.fields[index - 1] = text;
        self.record = self.fields.join(&self.var_string("OFS"));
        self.sync_nf();
        Ok(value)
    }

    fn split_record(&self, record: &str, span: Span) -> Result<Vec<String>, QelError> {
        fields::split_fields(record, &self.var_string("FS"))
            .map_err(|e| QelError::runtime(span, e.message))
    }

    fn field_index(&mut self, expr: &Expr) -> Result<usize, QelError> {
        if let ExprKind::Var(name) = &expr.kind {
            if self.vars.contains_key(name) {
                let n = self.var_number(name);
                return self.numeric_field_index(n, expr.span);
            }
            if let Some(index) = self.field_by_name(name) {
                return Ok(index);
            }
        }
        let value = self.eval(expr)?;
        // A numeric field index is always positional. Header names may be
        // numeric ("1", "2"), but `$1` must still mean the first field.
        if !matches!(value, Value::Str(_) | Value::StrNum(_)) {
            return self.numeric_field_index(value.number(self.options.awk), expr.span);
        }
        let text = self.value_string(&value);
        if let Some(n) = parse_number(&text, self.options.awk) {
            return self.numeric_field_index(n, expr.span);
        }
        if let Some(index) = self.field_by_name(&text) {
            return Ok(index);
        }
        Ok(0)
    }

    fn numeric_field_index(&self, n: f64, span: Span) -> Result<usize, QelError> {
        if n < 0.0 || n.fract() != 0.0 {
            return Err(QelError::runtime(
                span,
                format!("field index must be a non-negative integer, got {n}"),
            ));
        }
        Ok(n as usize)
    }

    // ── rules and statements ─────────────────────────────────────────────

    fn exec_rules(&mut self) -> Result<Flow, QelError> {
        let rules = self.program_rules();
        for (index, rule) in rules.iter().enumerate() {
            let matched = match &rule.pattern {
                None => true,
                Some(Pattern::Expr(expr)) => self.pattern_truth(expr)?,
                Some(Pattern::Range(start, end)) => {
                    if !self.range_active[index] && self.pattern_truth(start)? {
                        self.range_active[index] = true;
                    }
                    if self.range_active[index] {
                        if self.pattern_truth(end)? {
                            self.range_active[index] = false;
                        }
                        true
                    } else {
                        false
                    }
                }
            };
            if !matched {
                continue;
            }
            let flow = match &rule.action {
                Some(body) => self.exec_stmts(body)?,
                None => {
                    self.emit_line(&self.record.clone(), None, rule.span)?;
                    Flow::Normal
                }
            };
            match flow {
                Flow::Normal => {}
                Flow::Next => return Ok(Flow::Next),
                Flow::NextFile => return Ok(Flow::NextFile),
                other => return Ok(other),
            }
        }
        Ok(Flow::Normal)
    }

    fn pattern_truth(&mut self, expr: &Expr) -> Result<bool, QelError> {
        if let ExprKind::Regex(pattern) = &expr.kind {
            let re = self.regex(pattern, expr.span)?;
            return Ok(re.is_match(&self.record));
        }
        Ok(self.eval(expr)?.truthy())
    }

    fn exec_stmts(&mut self, stmts: &[Stmt]) -> Result<Flow, QelError> {
        for stmt in stmts {
            if let Some(flow) = self.pending_flow.take() {
                return Ok(flow);
            }
            match self.exec_stmt(stmt)? {
                Flow::Normal => {}
                other => return Ok(other),
            }
        }
        Ok(Flow::Normal)
    }

    fn exec_stmt(&mut self, stmt: &Stmt) -> Result<Flow, QelError> {
        match &stmt.kind {
            StmtKind::Expr(expr) => {
                self.eval(expr)?;
                Ok(self.pending_flow.take().unwrap_or(Flow::Normal))
            }
            StmtKind::Print {
                args,
                printf,
                redirect,
            } => self.exec_print(args, *printf, redirect, stmt.span),
            StmtKind::If {
                cond,
                then_branch,
                else_branch,
            } => {
                let truth = self.eval(cond)?.truthy();
                if let Some(flow) = self.pending_flow.take() {
                    return Ok(flow);
                }
                if truth {
                    self.exec_stmt(then_branch)
                } else if let Some(otherwise) = else_branch {
                    self.exec_stmt(otherwise)
                } else {
                    Ok(Flow::Normal)
                }
            }
            StmtKind::While { cond, body } => {
                let mut iterations = 0u64;
                loop {
                    let truth = self.eval(cond)?.truthy();
                    if let Some(flow) = self.pending_flow.take() {
                        return Ok(flow);
                    }
                    if !truth {
                        break;
                    }
                    iterations += 1;
                    if iterations > 10_000_000 {
                        return Err(QelError::runtime(
                            stmt.span,
                            "loop exceeded 10000000 iterations",
                        ));
                    }
                    match self.exec_stmt(body)? {
                        Flow::Normal | Flow::Continue => {}
                        Flow::Break => break,
                        other => return Ok(other),
                    }
                }
                Ok(Flow::Normal)
            }
            StmtKind::DoWhile { body, cond } => {
                let mut iterations = 0u64;
                loop {
                    iterations += 1;
                    if iterations > 10_000_000 {
                        return Err(QelError::runtime(
                            stmt.span,
                            "loop exceeded 10000000 iterations",
                        ));
                    }
                    match self.exec_stmt(body)? {
                        Flow::Normal | Flow::Continue => {}
                        Flow::Break => break,
                        other => return Ok(other),
                    }
                    let truth = self.eval(cond)?.truthy();
                    if let Some(flow) = self.pending_flow.take() {
                        return Ok(flow);
                    }
                    if !truth {
                        break;
                    }
                }
                Ok(Flow::Normal)
            }
            StmtKind::For {
                init,
                cond,
                step,
                body,
            } => {
                if let Some(init) = init {
                    self.eval(init)?;
                    if let Some(flow) = self.pending_flow.take() {
                        return Ok(flow);
                    }
                }
                let mut iterations = 0u64;
                loop {
                    if let Some(cond) = cond {
                        let truth = self.eval(cond)?.truthy();
                        if let Some(flow) = self.pending_flow.take() {
                            return Ok(flow);
                        }
                        if !truth {
                            break;
                        }
                    }
                    iterations += 1;
                    if iterations > 10_000_000 {
                        return Err(QelError::runtime(
                            stmt.span,
                            "loop exceeded 10000000 iterations",
                        ));
                    }
                    match self.exec_stmt(body)? {
                        Flow::Normal | Flow::Continue => {}
                        Flow::Break => break,
                        other => return Ok(other),
                    }
                    if let Some(step) = step {
                        self.eval(step)?;
                        if let Some(flow) = self.pending_flow.take() {
                            return Ok(flow);
                        }
                    }
                }
                Ok(Flow::Normal)
            }
            StmtKind::ForIn { var, array, body } => {
                let array = match self.array_ref(array, false, stmt.span)? {
                    Some(array) => array,
                    None => return Ok(Flow::Normal),
                };
                let keys = array.borrow().keys();
                for key in keys {
                    self.vars.insert(var.clone(), Value::Str(key));
                    match self.exec_stmt(body)? {
                        Flow::Normal | Flow::Continue => {}
                        Flow::Break => break,
                        other => return Ok(other),
                    }
                }
                Ok(Flow::Normal)
            }
            StmtKind::Break => Ok(Flow::Break),
            StmtKind::Continue => Ok(Flow::Continue),
            StmtKind::Next => Ok(Flow::Next),
            StmtKind::NextFile => Ok(Flow::NextFile),
            StmtKind::Exit(code) => {
                let code = match code {
                    Some(expr) => self.eval(expr)?.number(self.options.awk) as i32,
                    None => 0,
                };
                Ok(Flow::Exit(code))
            }
            StmtKind::Return(value) => {
                let value = match value {
                    Some(expr) => self.eval(expr)?,
                    None => Value::Null,
                };
                Ok(Flow::Return(value))
            }
            StmtKind::Delete { array, keys } => {
                if let Some(target) = self.array_ref(array, false, stmt.span)? {
                    if keys.is_empty() {
                        target.borrow_mut().clear();
                    } else {
                        let key = self.array_key(keys)?;
                        target.borrow_mut().remove(&key);
                    }
                }
                Ok(Flow::Normal)
            }
            StmtKind::Block(body) => self.exec_stmts(body),
        }
    }

    fn exec_print(
        &mut self,
        args: &[Expr],
        printf: bool,
        redirect: &Option<(Redirect, Expr)>,
        span: Span,
    ) -> Result<Flow, QelError> {
        let mut values = Vec::with_capacity(args.len());
        for arg in args {
            values.push(self.eval(arg)?);
        }
        if let Some(flow) = self.pending_flow.take() {
            return Ok(flow);
        }
        let redirect = match redirect {
            Some((kind, target)) => {
                let path = self.eval_string(target)?;
                Some((*kind, path))
            }
            None => None,
        };
        if printf {
            if values.is_empty() {
                return Err(QelError::runtime(span, "printf needs a format string"));
            }
            let format = self.print_string(&values[0]);
            let rest: Vec<String> = values[1..].iter().map(Value::string).collect();
            let (text, errors) = format_output(&format, &rest);
            if !errors.is_empty() {
                return Err(QelError::runtime(span, errors.join("; ")));
            }
            self.write_text(&text, redirect, span)?;
        } else {
            let text = if values.is_empty() {
                self.record.clone()
            } else {
                let ofs = self.var_string("OFS");
                values
                    .iter()
                    .map(|value| self.print_string(value))
                    .collect::<Vec<_>>()
                    .join(&ofs)
            };
            self.emit_line(&text, redirect, span)?;
        }
        Ok(Flow::Normal)
    }

    fn emit_line(
        &mut self,
        text: &str,
        redirect: Option<(Redirect, String)>,
        span: Span,
    ) -> Result<(), QelError> {
        let ors = self.var_string("ORS");
        self.write_text(&format!("{text}{ors}"), redirect, span)
    }

    fn write_text(
        &mut self,
        text: &str,
        redirect: Option<(Redirect, String)>,
        span: Span,
    ) -> Result<(), QelError> {
        match redirect {
            None => self
                .out
                .write_all(text.as_bytes())
                .map_err(|e| QelError::runtime(span, format!("cannot write output: {e}"))),
            Some((kind, path)) => {
                let expanded = expand_path_buf(Path::new(&path));
                let mut options = OpenOptions::new();
                options.create(true).write(true);
                if kind == Redirect::Append || self.truncated.contains(&expanded) {
                    options.append(true);
                } else {
                    options.truncate(true);
                    self.truncated.insert(expanded.clone());
                }
                let mut file = options
                    .open(&expanded)
                    .map_err(|e| QelError::runtime(span, format!("cannot open '{path}': {e}")))?;
                file.write_all(text.as_bytes())
                    .map_err(|e| QelError::runtime(span, format!("cannot write to '{path}': {e}")))
            }
        }
    }

    // ── expressions ──────────────────────────────────────────────────────

    fn eval(&mut self, expr: &Expr) -> Result<Value, QelError> {
        match &expr.kind {
            ExprKind::Number(n) => Ok(Value::Num(*n)),
            ExprKind::String(s) => Ok(Value::Str(s.clone())),
            ExprKind::Regex(pattern) => Ok(Value::Str(pattern.clone())),
            ExprKind::Var(name) => Ok(self
                .vars
                .get(name)
                .cloned()
                .unwrap_or_else(|| Value::Str(String::new()))),
            ExprKind::Field(inner) => {
                let index = self.field_index(inner)?;
                self.read_field(index, expr.span)
            }
            ExprKind::ArrayGet(base, keys) => {
                let key = self.array_key(keys)?;
                let Some(array) = self.array_ref(base, false, expr.span)? else {
                    return Ok(Value::Null);
                };
                let value = array.borrow().get(&key).unwrap_or(Value::Null);
                Ok(value)
            }
            ExprKind::Call(name, args) => self.call(name, args, expr.span),
            ExprKind::Unary(op, rhs) => {
                let value = self.eval(rhs)?;
                Ok(match op {
                    UnOp::Neg => Value::Num(-value.number(self.options.awk)),
                    UnOp::Pos => Value::Num(value.number(self.options.awk)),
                    UnOp::Not => Value::Bool(!value.truthy()),
                })
            }
            ExprKind::Binary(op, lhs, rhs) => self.eval_binary(*op, lhs, rhs, expr.span),
            ExprKind::Assign(op, target, value) => {
                let rhs = self.eval(value)?;
                let rhs = if *op == AssignOp::Set {
                    rhs
                } else {
                    let current = self.eval(target)?;
                    let a = current.number(self.options.awk);
                    let b = rhs.number(self.options.awk);
                    Value::Num(match op {
                        AssignOp::Add => a + b,
                        AssignOp::Sub => a - b,
                        AssignOp::Mul => a * b,
                        AssignOp::Div => {
                            if b == 0.0 {
                                return Err(QelError::runtime(expr.span, "division by zero"));
                            }
                            a / b
                        }
                        AssignOp::Mod => {
                            if b == 0.0 {
                                return Err(QelError::runtime(expr.span, "division by zero"));
                            }
                            a % b
                        }
                        AssignOp::Pow => a.powf(b),
                        AssignOp::Set => unreachable!(),
                    })
                };
                self.assign(target, rhs, expr.span)
            }
            ExprKind::IncDec {
                target,
                delta,
                post,
            } => {
                let old = self.eval(target)?;
                let new = Value::Num(old.number(self.options.awk) + delta);
                self.assign(target, new.clone(), expr.span)?;
                Ok(if *post { old } else { new })
            }
            ExprKind::Ternary(cond, yes, no) => {
                if self.eval(cond)?.truthy() {
                    self.eval(yes)
                } else {
                    self.eval(no)
                }
            }
            ExprKind::In(lhs, rhs) => {
                let key = self.eval(lhs)?.array_key();
                let array = self.array_ref(rhs, false, expr.span)?;
                Ok(Value::Bool(
                    array.is_some_and(|a| a.borrow().contains(&key)),
                ))
            }
        }
    }

    fn eval_binary(
        &mut self,
        op: BinOp,
        lhs: &Expr,
        rhs: &Expr,
        span: Span,
    ) -> Result<Value, QelError> {
        match op {
            BinOp::And => {
                if !self.eval(lhs)?.truthy() {
                    return Ok(Value::Bool(false));
                }
                return Ok(Value::Bool(self.eval(rhs)?.truthy()));
            }
            BinOp::Or => {
                if self.eval(lhs)?.truthy() {
                    return Ok(Value::Bool(true));
                }
                return Ok(Value::Bool(self.eval(rhs)?.truthy()));
            }
            BinOp::Match | BinOp::NotMatch => {
                let text = self.eval_string(lhs)?;
                let pattern = self.eval_string(rhs)?;
                let re = self.regex(&pattern, rhs.span)?;
                let matched = re.is_match(&text);
                return Ok(Value::Bool(if op == BinOp::Match {
                    matched
                } else {
                    !matched
                }));
            }
            _ => {}
        }
        let a = self.eval(lhs)?;
        let b = self.eval(rhs)?;
        let awk = self.options.awk;
        let convfmt = self.var_string("CONVFMT");
        let result = match op {
            BinOp::Add => Value::Num(a.number(awk) + b.number(awk)),
            BinOp::Sub => Value::Num(a.number(awk) - b.number(awk)),
            BinOp::Mul => Value::Num(a.number(awk) * b.number(awk)),
            BinOp::Div => {
                let divisor = b.number(awk);
                if divisor == 0.0 {
                    return Err(QelError::runtime(span, "division by zero"));
                }
                Value::Num(a.number(awk) / divisor)
            }
            BinOp::Mod => {
                let divisor = b.number(awk);
                if divisor == 0.0 {
                    return Err(QelError::runtime(span, "division by zero"));
                }
                Value::Num(a.number(awk) % divisor)
            }
            BinOp::Pow => Value::Num(a.number(awk).powf(b.number(awk))),
            BinOp::Concat => Value::Str(format!(
                "{}{}",
                self.value_string(&a),
                self.value_string(&b)
            )),
            BinOp::Eq if awk => Value::Bool(a.equals_awk(&b, &convfmt)),
            BinOp::Ne if awk => Value::Bool(!a.equals_awk(&b, &convfmt)),
            BinOp::Lt if awk => Value::Bool(a.compare_awk(&b, &convfmt).is_lt()),
            BinOp::Le if awk => Value::Bool(!a.compare_awk(&b, &convfmt).is_gt()),
            BinOp::Gt if awk => Value::Bool(a.compare_awk(&b, &convfmt).is_gt()),
            BinOp::Ge if awk => Value::Bool(!a.compare_awk(&b, &convfmt).is_lt()),
            BinOp::Eq => Value::Bool(a.equals(&b, false)),
            BinOp::Ne => Value::Bool(!a.equals(&b, false)),
            BinOp::Lt => Value::Bool(a.compare(&b, false).is_lt()),
            BinOp::Le => Value::Bool(!a.compare(&b, false).is_gt()),
            BinOp::Gt => Value::Bool(a.compare(&b, false).is_gt()),
            BinOp::Ge => Value::Bool(!a.compare(&b, false).is_lt()),
            BinOp::And | BinOp::Or | BinOp::Match | BinOp::NotMatch => unreachable!(),
        };
        Ok(result)
    }

    fn assign(&mut self, target: &Expr, value: Value, span: Span) -> Result<Value, QelError> {
        match &target.kind {
            ExprKind::Var(name) => {
                let name = name.clone();
                self.set_var(&name, value.clone());
                Ok(value)
            }
            ExprKind::Field(inner) => {
                let index = self.field_index(inner)?;
                self.write_field(index, value, span)
            }
            ExprKind::ArrayGet(base, keys) => {
                let key = self.array_key(keys)?;
                let array = self
                    .array_ref(base, true, span)?
                    .ok_or_else(|| QelError::runtime(span, "cannot create array"))?;
                if !array.borrow().contains(&key) && array.borrow().len() >= 10_000_000 {
                    return Err(QelError::runtime(
                        span,
                        "array exceeds the limit of 10000000 elements",
                    ));
                }
                array.borrow_mut().set(key, value.clone());
                Ok(value)
            }
            _ => Err(QelError::runtime(span, "expression is not assignable")),
        }
    }

    fn array_key(&mut self, keys: &[Expr]) -> Result<String, QelError> {
        let subsep = self.var_string("SUBSEP");
        let mut parts = Vec::with_capacity(keys.len());
        for key in keys {
            let value = self.eval(key)?;
            parts.push(self.value_string(&value));
        }
        Ok(parts.join(&subsep))
    }

    fn array_ref(
        &mut self,
        expr: &Expr,
        create: bool,
        span: Span,
    ) -> Result<Option<Rc<std::cell::RefCell<super::value::ArrayMap>>>, QelError> {
        match &expr.kind {
            ExprKind::Var(name) => {
                if let Some(Value::Array(array)) = self.vars.get(name) {
                    return Ok(Some(Rc::clone(array)));
                }
                if create {
                    let value = Value::array(self.options.hash_order);
                    let array = value.as_array().unwrap();
                    self.vars.insert(name.clone(), value);
                    return Ok(Some(array));
                }
                Ok(None)
            }
            ExprKind::ArrayGet(base, keys) => {
                let key = self.array_key(keys)?;
                let Some(parent) = self.array_ref(base, create, span)? else {
                    return Ok(None);
                };
                let existing = parent.borrow().get(&key);
                if let Some(Value::Array(array)) = existing {
                    return Ok(Some(array));
                }
                if !create {
                    return Ok(None);
                }
                let value = Value::array(self.options.hash_order);
                let array = value.as_array().unwrap();
                parent.borrow_mut().set(key, value);
                Ok(Some(array))
            }
            _ => Err(QelError::runtime(
                span,
                "expected an array or array element",
            )),
        }
    }

    // ── functions ────────────────────────────────────────────────────────

    fn call(&mut self, name: &str, args: &[Expr], span: Span) -> Result<Value, QelError> {
        if let Some(value) = self.call_builtin(name, args, span)? {
            return Ok(value);
        }
        let Some(function) = self.functions.get(name).cloned() else {
            return Err(QelError::runtime(
                span,
                format!("unknown function '{name}'"),
            ));
        };
        self.call_user(&function, args, span)
    }

    fn call_user(
        &mut self,
        function: &Function,
        args: &[Expr],
        span: Span,
    ) -> Result<Value, QelError> {
        if self.function_depth >= 200 {
            return Err(QelError::runtime(span, "function recursion limit exceeded"));
        }
        let mut values = Vec::with_capacity(args.len());
        for arg in args {
            values.push(self.eval(arg)?);
        }
        let mut saved = Vec::with_capacity(function.params.len());
        for (index, param) in function.params.iter().enumerate() {
            saved.push((param.clone(), self.vars.get(param).cloned()));
            let value = values.get(index).cloned().unwrap_or(Value::Null);
            self.vars.insert(param.clone(), value);
        }
        self.function_depth += 1;
        let result = self.exec_stmts(&function.body);
        self.function_depth -= 1;
        for (param, old) in saved {
            match old {
                Some(value) => {
                    self.vars.insert(param, value);
                }
                None => {
                    self.vars.remove(&param);
                }
            }
        }
        match result? {
            Flow::Normal => Ok(Value::Null),
            Flow::Return(value) => Ok(value),
            other => {
                self.pending_flow = Some(other);
                Ok(Value::Null)
            }
        }
    }

    fn call_builtin(
        &mut self,
        name: &str,
        args: &[Expr],
        span: Span,
    ) -> Result<Option<Value>, QelError> {
        let value = match name {
            "length" => {
                if args.is_empty() {
                    Value::Num(self.record.chars().count() as f64)
                } else {
                    let value = self.eval(&args[0])?;
                    if let Some(array) = value.as_array() {
                        Value::Num(array.borrow().len() as f64)
                    } else {
                        Value::Num(self.value_string(&value).chars().count() as f64)
                    }
                }
            }
            "substr" => {
                self.require_args(name, args, 2, span)?;
                let text = self.eval_string(&args[0])?;
                let start = self.eval(&args[1])?.number(self.options.awk);
                let length = if args.len() > 2 {
                    Some(self.eval(&args[2])?.number(self.options.awk))
                } else {
                    None
                };
                let chars: Vec<char> = text.chars().collect();
                let start = start.max(1.0) as usize - 1;
                let end = match length {
                    Some(len) if len > 0.0 => (start + len as usize).min(chars.len()),
                    Some(_) => start.min(chars.len()),
                    None => chars.len(),
                };
                let start = start.min(chars.len());
                Value::Str(chars[start..end].iter().collect())
            }
            "index" => {
                self.require_args(name, args, 2, span)?;
                let text = self.eval_string(&args[0])?;
                let needle = self.eval_string(&args[1])?;
                let index = if needle.is_empty() {
                    Some(0)
                } else {
                    text.find(&needle).map(|i| text[..i].chars().count())
                };
                Value::Num(index.map(|i| i + 1).unwrap_or(0) as f64)
            }
            "tolower" | "lower" => {
                self.require_args(name, args, 1, span)?;
                Value::Str(self.eval_string(&args[0])?.to_lowercase())
            }
            "toupper" | "upper" => {
                self.require_args(name, args, 1, span)?;
                Value::Str(self.eval_string(&args[0])?.to_uppercase())
            }
            "trim" => {
                self.require_args(name, args, 1, span)?;
                Value::Str(self.eval_string(&args[0])?.trim().to_string())
            }
            "ltrim" => {
                self.require_args(name, args, 1, span)?;
                Value::Str(self.eval_string(&args[0])?.trim_start().to_string())
            }
            "rtrim" => {
                self.require_args(name, args, 1, span)?;
                Value::Str(self.eval_string(&args[0])?.trim_end().to_string())
            }
            "starts" => {
                self.require_args(name, args, 2, span)?;
                let text = self.eval_string(&args[0])?;
                let prefix = self.eval_string(&args[1])?;
                Value::Bool(text.starts_with(&prefix))
            }
            "ends" => {
                self.require_args(name, args, 2, span)?;
                let text = self.eval_string(&args[0])?;
                let suffix = self.eval_string(&args[1])?;
                Value::Bool(text.ends_with(&suffix))
            }
            "contains" => {
                self.require_args(name, args, 2, span)?;
                let text = self.eval_string(&args[0])?;
                let needle = self.eval_string(&args[1])?;
                Value::Bool(text.contains(&needle))
            }
            "replace" => {
                self.require_args(name, args, 3, span)?;
                let text = self.eval_string(&args[0])?;
                let from = self.eval_string(&args[1])?;
                let to = self.eval_string(&args[2])?;
                Value::Str(text.replace(&from, &to))
            }
            "int" => {
                self.require_args(name, args, 1, span)?;
                Value::Num(self.eval(&args[0])?.number(self.options.awk).trunc())
            }
            "sqrt" => self.numeric_builtin(name, args, span, f64::sqrt)?,
            "exp" => self.numeric_builtin(name, args, span, f64::exp)?,
            "log" => self.numeric_builtin(name, args, span, f64::ln)?,
            "sin" => self.numeric_builtin(name, args, span, f64::sin)?,
            "cos" => self.numeric_builtin(name, args, span, f64::cos)?,
            "tan" => self.numeric_builtin(name, args, span, f64::tan)?,
            "atan2" => {
                self.require_args(name, args, 2, span)?;
                let y = self.eval(&args[0])?.number(self.options.awk);
                let x = self.eval(&args[1])?.number(self.options.awk);
                Value::Num(y.atan2(x))
            }
            "rand" => {
                self.require_args(name, args, 0, span)?;
                let value = self.next_rand();
                Value::Num(value)
            }
            "srand" => {
                let seed = if args.is_empty() {
                    None
                } else {
                    Some(self.eval(&args[0])?.number(self.options.awk))
                };
                let old = self.rng;
                let seed = seed.unwrap_or_else(|| {
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_secs_f64())
                        .unwrap_or(1.0)
                });
                self.rng = (seed as u64) | 1;
                Value::Num(old as f64)
            }
            "sprintf" => {
                self.require_args(name, args, 1, span)?;
                let format = self.eval_string(&args[0])?;
                let mut rest = Vec::new();
                for arg in &args[1..] {
                    rest.push(self.eval(arg)?.string());
                }
                let (text, errors) = format_output(&format, &rest);
                if !errors.is_empty() {
                    return Err(QelError::runtime(span, errors.join("; ")));
                }
                Value::Str(text)
            }
            "match" => {
                self.require_args(name, args, 2, span)?;
                let text = self.eval_string(&args[0])?;
                let pattern = self.eval_string(&args[1])?;
                let re = self.regex(&pattern, args[1].span)?;
                match re.find(&text) {
                    Some(found) => {
                        let start = text[..found.start()].chars().count() + 1;
                        let length = text[found.start()..found.end()].chars().count();
                        self.vars.insert("RSTART".into(), Value::Num(start as f64));
                        self.vars
                            .insert("RLENGTH".into(), Value::Num(length as f64));
                        Value::Num(start as f64)
                    }
                    None => {
                        self.vars.insert("RSTART".into(), Value::Num(0.0));
                        self.vars.insert("RLENGTH".into(), Value::Num(-1.0));
                        Value::Num(0.0)
                    }
                }
            }
            "sub" | "gsub" => {
                self.require_args(name, args, 2, span)?;
                let pattern = self.eval_string(&args[0])?;
                let replacement = self.eval_string(&args[1])?;
                let target = args.get(2);
                let text = match target {
                    Some(target) => self.eval_string(target)?,
                    None => self.record.clone(),
                };
                let re = self.regex(&pattern, args[0].span)?;
                let global = name == "gsub";
                let count = if global {
                    re.find_iter(&text).count()
                } else if re.is_match(&text) {
                    1
                } else {
                    0
                };
                if count > 0 {
                    let replaced = if global {
                        re.replace_all(&text, |caps: &regex::Captures| {
                            expand_replacement(&replacement, &caps[0])
                        })
                        .into_owned()
                    } else {
                        re.replace(&text, |caps: &regex::Captures| {
                            expand_replacement(&replacement, &caps[0])
                        })
                        .into_owned()
                    };
                    match target {
                        Some(target) => {
                            self.assign(target, Value::Str(replaced), span)?;
                        }
                        None => {
                            self.write_field(0, Value::Str(replaced), span)?;
                        }
                    }
                }
                Value::Num(count as f64)
            }
            "split" => {
                self.require_args(name, args, 2, span)?;
                let text = self.eval_string(&args[0])?;
                let sep = if args.len() > 2 {
                    self.eval_string(&args[2])?
                } else {
                    self.var_string("FS")
                };
                let pieces = fields::split_fields(&text, &sep)
                    .map_err(|e| QelError::runtime(span, e.message))?;
                let array = Value::array(self.options.hash_order);
                if let Some(map) = array.as_array() {
                    for (index, piece) in pieces.iter().enumerate() {
                        map.borrow_mut()
                            .set((index + 1).to_string(), Value::input_string(piece.clone()));
                    }
                }
                let count = pieces.len();
                self.assign(&args[1], array, span)?;
                Value::Num(count as f64)
            }
            "keys" => {
                self.require_args(name, args, 1, span)?;
                let array = self.array_ref(&args[0], false, span)?;
                let result = Value::array(self.options.hash_order);
                if let (Some(source), Some(target)) = (array, result.as_array()) {
                    for key in source.borrow().keys() {
                        target.borrow_mut().set(key.clone(), Value::Str(key));
                    }
                }
                result
            }
            "values" => {
                self.require_args(name, args, 1, span)?;
                let array = self.array_ref(&args[0], false, span)?;
                let result = Value::array(self.options.hash_order);
                if let (Some(source), Some(target)) = (array, result.as_array()) {
                    for (index, value) in source.borrow().values().iter().enumerate() {
                        target
                            .borrow_mut()
                            .set((index + 1).to_string(), value.clone());
                    }
                }
                result
            }
            "join" => {
                self.require_args(name, args, 1, span)?;
                let array = self.array_ref(&args[0], false, span)?;
                let sep = if args.len() > 1 {
                    self.eval_string(&args[1])?
                } else {
                    self.var_string("OFS")
                };
                let convfmt = self.var_string("CONVFMT");
                let awk = self.options.awk;
                let values = array
                    .map(|a| a.borrow().values())
                    .unwrap_or_default()
                    .iter()
                    .map(|value| {
                        if awk {
                            value.string_with(&convfmt)
                        } else {
                            value.string()
                        }
                    })
                    .collect::<Vec<_>>();
                Value::Str(values.join(&sep))
            }
            "sum" | "min" | "max" => {
                self.require_args(name, args, 1, span)?;
                let array = self.array_ref(&args[0], false, span)?;
                let values = array
                    .map(|a| a.borrow().values())
                    .unwrap_or_default()
                    .iter()
                    .map(|v| v.number(self.options.awk))
                    .collect::<Vec<_>>();
                let value = match name {
                    "sum" => values.iter().sum(),
                    "min" => values.iter().copied().fold(f64::INFINITY, f64::min),
                    _ => values.iter().copied().fold(f64::NEG_INFINITY, f64::max),
                };
                Value::Num(if values.is_empty() { 0.0 } else { value })
            }
            "basename" => {
                self.require_args(name, args, 1, span)?;
                let path = self.eval_string(&args[0])?;
                Value::Str(
                    Path::new(&path)
                        .file_name()
                        .map(|s| s.to_string_lossy().into_owned())
                        .unwrap_or_default(),
                )
            }
            "dirname" => {
                self.require_args(name, args, 1, span)?;
                let path = self.eval_string(&args[0])?;
                Value::Str(
                    Path::new(&path)
                        .parent()
                        .map(|s| s.to_string_lossy().into_owned())
                        .unwrap_or_else(|| ".".to_string()),
                )
            }
            "ext" => {
                self.require_args(name, args, 1, span)?;
                let path = self.eval_string(&args[0])?;
                Value::Str(
                    Path::new(&path)
                        .extension()
                        .map(|s| s.to_string_lossy().into_owned())
                        .unwrap_or_default(),
                )
            }
            "col" => {
                self.require_args(name, args, 1, span)?;
                let name = self.eval_string(&args[0])?;
                match self.field_by_name(&name) {
                    Some(index) => self.read_field(index, span)?,
                    None => Value::Str(String::new()),
                }
            }
            "system" => {
                self.require_args(name, args, 1, span)?;
                if !self.options.allow_system {
                    return Err(QelError::runtime(
                        span,
                        "system() is disabled; pass --allow-system to enable it",
                    ));
                }
                let command = self.eval_string(&args[0])?;
                let status = if cfg!(windows) {
                    Command::new("cmd").args(["/C", &command]).status()
                } else {
                    Command::new("sh").args(["-c", &command]).status()
                };
                match status {
                    Ok(status) => Value::Num(status.code().unwrap_or(1) as f64),
                    Err(e) => {
                        return Err(QelError::runtime(span, format!("cannot run command: {e}")))
                    }
                }
            }
            "close" => {
                self.require_args(name, args, 1, span)?;
                let _ = self.eval(&args[0])?;
                Value::Num(0.0)
            }
            "fflush" => {
                self.out
                    .flush()
                    .map_err(|e| QelError::runtime(span, format!("cannot flush output: {e}")))?;
                Value::Num(0.0)
            }
            "getline" => {
                return Err(QelError::runtime(
                    span,
                    "getline is not supported by this qel build",
                ))
            }
            _ => return Ok(None),
        };
        Ok(Some(value))
    }

    fn require_args(
        &self,
        name: &str,
        args: &[Expr],
        count: usize,
        span: Span,
    ) -> Result<(), QelError> {
        if args.len() < count {
            return Err(QelError::runtime(
                span,
                format!("{name}() needs at least {count} argument(s)"),
            ));
        }
        Ok(())
    }

    fn numeric_builtin(
        &mut self,
        name: &str,
        args: &[Expr],
        span: Span,
        function: fn(f64) -> f64,
    ) -> Result<Value, QelError> {
        self.require_args(name, args, 1, span)?;
        let n = self.eval(&args[0])?.number(self.options.awk);
        Ok(Value::Num(function(n)))
    }

    fn regex(&mut self, pattern: &str, span: Span) -> Result<Regex, QelError> {
        if let Some(re) = self.regex_cache.get(pattern) {
            return Ok(re.clone());
        }
        let re = Regex::new(pattern).map_err(|e| {
            QelError::runtime(span, format!("invalid regular expression '{pattern}': {e}"))
        })?;
        self.regex_cache.insert(pattern.to_string(), re.clone());
        Ok(re)
    }

    fn next_rand(&mut self) -> f64 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x;
        // 53-bit mantissa in [0, 1).
        (x >> 11) as f64 / 9_007_199_254_740_992.0
    }
}

fn expand_replacement(replacement: &str, matched: &str) -> String {
    let mut out = String::new();
    let mut chars = replacement.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('&') => out.push('&'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else if c == '&' {
            out.push_str(matched);
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell::commands::builtin::qel::engine::parser;

    fn run(source: &str, input: &str) -> String {
        let program = parser::parse(source, false).unwrap();
        let mut out = Vec::new();
        let options = RunOptions::default();
        execute(
            program,
            &[Source {
                name: "-".into(),
                text: input.into(),
            }],
            options,
            &mut out,
        )
        .unwrap();
        String::from_utf8(out).unwrap()
    }

    fn run_awk(source: &str, input: &str) -> String {
        let program = parser::parse(source, true).unwrap();
        let mut out = Vec::new();
        let options = RunOptions {
            awk: true,
            ..RunOptions::default()
        };
        execute(
            program,
            &[Source {
                name: "-".into(),
                text: input.into(),
            }],
            options,
            &mut out,
        )
        .unwrap();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn awk_mode_prints_numbers_with_awk_formatting() {
        let out = run_awk("BEGIN { print 1/3; print 1e30; print 1e-7; print 3.0 }", "");
        assert_eq!(out, "0.333333\n1000000000000000019884624838656\n1e-07\n3\n");
    }

    #[test]
    fn awk_mode_honors_convfmt_and_ofmt() {
        let out = run_awk(
            "BEGIN { OFMT=\"%.2f\"; CONVFMT=\"%.3f\"; x=1/3; print x; print \"x=\" (x \"\"); print 1/3 }",
            "",
        );
        assert_eq!(out, "0.33\nx=0.333\n0.33\n");
    }

    #[test]
    fn awk_mode_uses_convfmt_for_string_builtins_and_keys() {
        let out = run_awk(
            "BEGIN { CONVFMT=\"%.3f\"; print length(1/3); print toupper(1/3); a[1/3]=1; for (k in a) print k }",
            "",
        );
        assert_eq!(out, "5\n0.333\n0.333\n");
    }

    #[test]
    fn awk_mode_keeps_string_literal_comparisons_lexical() {
        let out = run_awk(
            "BEGIN { print (\"10\" < \"9\"); print (10 < \"9\"); print (\"10\" < 9) }",
            "",
        );
        assert_eq!(out, "1\n1\n1\n");
    }

    #[test]
    fn awk_mode_compares_input_fields_numerically() {
        let out = run_awk("{ print ($1 < \"9\"), ($1 < 9), ($1 < $2) }", "10 9\n");
        assert_eq!(out, "1 0 0\n");
    }

    #[test]
    fn awk_mode_split_values_keep_input_provenance() {
        let out = run_awk(
            "BEGIN { split(\"10 9\", a); print (a[1] < \"9\"), (a[1] < a[2]), (a[1] < 9) }",
            "",
        );
        assert_eq!(out, "1 0 0\n");
    }

    #[test]
    fn prints_fields_and_totals() {
        let out = run("{ total += $2 } END { print total }", "a 1\nb 2\n");
        assert_eq!(out, "3\n");
    }

    #[test]
    fn default_action_prints_record() {
        let out = run("$2 > 1", "a 1\nb 2\n");
        assert_eq!(out, "b 2\n");
    }

    #[test]
    fn begin_and_end_order() {
        let out = run(
            "BEGIN { print \"b\" } { print $1 } END { print \"e\" }",
            "x\ny\n",
        );
        assert_eq!(out, "b\nx\ny\ne\n");
    }

    #[test]
    fn ranges_and_next() {
        let out = run(
            "/start/,/end/ { if ($1 == \"skip\") next; print $1 }",
            "start\nskip\nend\nafter\n",
        );
        assert_eq!(out, "start\nend\n");
    }

    #[test]
    fn arrays_split_and_functions() {
        let out = run(
            r#"
            function twice(x) { return x * 2 }
            { n = split($0, parts, ","); for (i = 1; i <= n; i++) total += twice(parts[i]) }
            END { print total, n }
            "#,
            "1,2,3\n",
        );
        assert_eq!(out, "12 3\n");
    }

    #[test]
    fn numeric_header_names_do_not_shadow_field_indexes() {
        let program = parser::parse("{ print $1, $2, $a }", false).unwrap();
        let mut out = Vec::new();
        execute(
            program,
            &[Source {
                name: "-".into(),
                text: "a 1\nb 2\n".into(),
            }],
            RunOptions {
                header: true,
                ..RunOptions::default()
            },
            &mut out,
        )
        .unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), "b 2 b\n");
    }

    #[test]
    fn substitutions_and_strings() {
        let out = run(
            r##"{ gsub(/[0-9]+/, "#"); print toupper($0), length($0) }"##,
            "a1b22c\n",
        );
        assert_eq!(out, "A#B#C 5\n");
    }

    #[test]
    fn division_by_zero_is_a_runtime_error() {
        let program = parser::parse("{ print 1 / 0 }", false).unwrap();
        let mut out = Vec::new();
        let err = execute(
            program,
            &[Source {
                name: "-".into(),
                text: "x\n".into(),
            }],
            RunOptions::default(),
            &mut out,
        )
        .unwrap_err();
        assert!(err.message.contains("division by zero"));
    }

    #[test]
    fn system_requires_opt_in() {
        let program = parser::parse(r#"BEGIN { system("echo hi") }"#, false).unwrap();
        let mut out = Vec::new();
        let err = execute(program, &[], RunOptions::default(), &mut out).unwrap_err();
        assert!(err.message.contains("--allow-system"));
    }
}
