//! Recursive-descent / Pratt parser for qel.

use super::ast::*;
use super::error::QelError;
use super::lexer::{tokenize, Token, TokenKind};

pub(crate) fn parse(source: &str, awk_mode: bool) -> Result<Program, QelError> {
    let tokens = tokenize(source)?;
    Parser::new(tokens, awk_mode).program()
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    awk_mode: bool,
    paren_depth: usize,
    depth: usize,
    print_context: bool,
}

impl Parser {
    fn new(tokens: Vec<Token>, awk_mode: bool) -> Self {
        Self {
            tokens,
            pos: 0,
            awk_mode,
            paren_depth: 0,
            depth: 0,
            print_context: false,
        }
    }

    fn program(mut self) -> Result<Program, QelError> {
        let mut program = Program {
            begin: Vec::new(),
            rules: Vec::new(),
            end: Vec::new(),
            functions: Vec::new(),
        };
        loop {
            self.skip_separators();
            if self.at(&TokenKind::Eof) {
                break;
            }
            if self.word("function") || self.word("func") {
                let span = self.peek().span;
                let function = self.function()?;
                if program
                    .functions
                    .iter()
                    .any(|existing| existing.name == function.name)
                {
                    return Err(QelError::parse(
                        span,
                        format!("duplicate function '{}'", function.name),
                    ));
                }
                program.functions.push(function);
                continue;
            }
            if self.word("BEGIN") {
                let span = self.bump().span;
                self.skip_newlines();
                let body = self.block()?;
                if !program.begin.is_empty() {
                    return Err(QelError::parse(span, "duplicate BEGIN block"));
                }
                program.begin = body;
                continue;
            }
            if self.word("END") {
                let span = self.bump().span;
                self.skip_newlines();
                let body = self.block()?;
                if !program.end.is_empty() {
                    return Err(QelError::parse(span, "duplicate END block"));
                }
                program.end = body;
                continue;
            }
            program.rules.push(self.rule()?);
        }
        Ok(program)
    }

    fn rule(&mut self) -> Result<Rule, QelError> {
        if self.at(&TokenKind::LBrace) {
            let span = self.peek().span;
            let action = self.block()?;
            return Ok(Rule {
                pattern: None,
                action: Some(action),
                span,
            });
        }
        let first = self.expr(0)?;
        let pattern = if self.eat(&TokenKind::Comma) {
            self.skip_newlines();
            let second = self.expr(0)?;
            Pattern::Range(first, second)
        } else {
            Pattern::Expr(first)
        };
        self.skip_newlines();
        let action = if self.at(&TokenKind::LBrace) {
            Some(self.block()?)
        } else {
            None
        };
        let span = self.peek().span;
        Ok(Rule {
            pattern: Some(pattern),
            action,
            span,
        })
    }

    fn function(&mut self) -> Result<Function, QelError> {
        self.bump();
        let name = self.ident_name("function name")?;
        self.expect(&TokenKind::LParen, "expected '(' after function name")?;
        self.paren_depth += 1;
        self.skip_newlines();
        let mut params = Vec::new();
        if !self.at(&TokenKind::RParen) {
            loop {
                params.push(self.ident_name("parameter name")?);
                self.skip_newlines();
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
                self.skip_newlines();
            }
        }
        self.expect(&TokenKind::RParen, "expected ')' after parameters")?;
        self.paren_depth = self.paren_depth.saturating_sub(1);
        self.skip_newlines();
        let body = self.block()?;
        Ok(Function { name, params, body })
    }

    fn block(&mut self) -> Result<Vec<Stmt>, QelError> {
        self.depth += 1;
        if self.depth > 512 {
            self.depth -= 1;
            return Err(QelError::parse(
                self.peek().span,
                "program nesting is too deep (limit 512)",
            ));
        }
        let result = self.block_inner();
        self.depth -= 1;
        result
    }

    fn block_inner(&mut self) -> Result<Vec<Stmt>, QelError> {
        self.expect(&TokenKind::LBrace, "expected '{'")?;
        let mut body = Vec::new();
        loop {
            self.skip_separators();
            if self.eat(&TokenKind::RBrace) {
                break;
            }
            if self.at(&TokenKind::Eof) {
                return Err(QelError::parse(
                    self.peek().span,
                    "unterminated block (missing '}')",
                ));
            }
            body.push(self.statement()?);
        }
        Ok(body)
    }

    fn statement(&mut self) -> Result<Stmt, QelError> {
        self.skip_separators();
        let start = self.peek().span;
        if self.at(&TokenKind::LBrace) {
            let body = self.block()?;
            return Ok(Stmt {
                kind: StmtKind::Block(body),
                span: start,
            });
        }
        if self.word("if") {
            return self.if_stmt();
        }
        if self.word("while") {
            return self.while_stmt();
        }
        if self.word("do") {
            return self.do_stmt();
        }
        if self.word("for") {
            return self.for_stmt();
        }
        if self.word("print") || self.word("printf") {
            return self.print_stmt();
        }
        if self.word("break") {
            let end = self.bump().span;
            self.expect_end()?;
            return Ok(Stmt {
                kind: StmtKind::Break,
                span: start.join(end),
            });
        }
        if self.word("continue") {
            let end = self.bump().span;
            self.expect_end()?;
            return Ok(Stmt {
                kind: StmtKind::Continue,
                span: start.join(end),
            });
        }
        if self.word("next") {
            let end = self.bump().span;
            self.expect_end()?;
            return Ok(Stmt {
                kind: StmtKind::Next,
                span: start.join(end),
            });
        }
        if self.word("nextfile") {
            let end = self.bump().span;
            self.expect_end()?;
            return Ok(Stmt {
                kind: StmtKind::NextFile,
                span: start.join(end),
            });
        }
        if self.word("exit") {
            let end = self.bump().span;
            let code = if self.at_statement_end() {
                None
            } else {
                Some(self.expr(0)?)
            };
            self.expect_end()?;
            return Ok(Stmt {
                kind: StmtKind::Exit(code),
                span: start.join(end),
            });
        }
        if self.word("return") {
            let end = self.bump().span;
            let value = if self.at_statement_end() {
                None
            } else {
                Some(self.expr(0)?)
            };
            self.expect_end()?;
            return Ok(Stmt {
                kind: StmtKind::Return(value),
                span: start.join(end),
            });
        }
        if self.word("delete") {
            return self.delete_stmt();
        }
        if self.word("else") {
            return Err(QelError::parse(start, "'else' without matching 'if'"));
        }
        let expr = self.expr(0)?;
        self.expect_end()?;
        let span = expr.span;
        Ok(Stmt {
            kind: StmtKind::Expr(expr),
            span,
        })
    }

    fn if_stmt(&mut self) -> Result<Stmt, QelError> {
        let start = self.bump().span;
        self.expect(&TokenKind::LParen, "expected '(' after if")?;
        self.paren_depth += 1;
        self.skip_newlines();
        let cond = self.expr(0)?;
        self.skip_newlines();
        self.expect(&TokenKind::RParen, "expected ')' after condition")?;
        self.paren_depth = self.paren_depth.saturating_sub(1);
        let then_branch = Box::new(self.body_stmt()?);
        self.skip_newlines();
        let else_branch = if self.word("else") {
            self.bump();
            Some(Box::new(self.body_stmt()?))
        } else {
            None
        };
        let end = else_branch
            .as_ref()
            .map(|s| s.span)
            .unwrap_or(then_branch.span);
        Ok(Stmt {
            kind: StmtKind::If {
                cond,
                then_branch,
                else_branch,
            },
            span: start.join(end),
        })
    }

    fn while_stmt(&mut self) -> Result<Stmt, QelError> {
        let start = self.bump().span;
        self.expect(&TokenKind::LParen, "expected '(' after while")?;
        self.paren_depth += 1;
        self.skip_newlines();
        let cond = self.expr(0)?;
        self.skip_newlines();
        self.expect(&TokenKind::RParen, "expected ')' after condition")?;
        self.paren_depth = self.paren_depth.saturating_sub(1);
        let body = Box::new(self.body_stmt()?);
        let span = start.join(body.span);
        Ok(Stmt {
            kind: StmtKind::While { cond, body },
            span,
        })
    }

    fn do_stmt(&mut self) -> Result<Stmt, QelError> {
        let start = self.bump().span;
        let body = Box::new(self.body_stmt()?);
        self.skip_newlines();
        if !self.word("while") {
            return Err(QelError::parse(
                self.peek().span,
                "expected 'while' after do body",
            ));
        }
        self.bump();
        self.expect(&TokenKind::LParen, "expected '(' after while")?;
        self.paren_depth += 1;
        self.skip_newlines();
        let cond = self.expr(0)?;
        self.skip_newlines();
        let close = self.expect(&TokenKind::RParen, "expected ')' after condition")?;
        self.paren_depth = self.paren_depth.saturating_sub(1);
        self.eat(&TokenKind::Semicolon);
        Ok(Stmt {
            kind: StmtKind::DoWhile { body, cond },
            span: start.join(close.span),
        })
    }

    fn for_stmt(&mut self) -> Result<Stmt, QelError> {
        let start = self.bump().span;
        self.expect(&TokenKind::LParen, "expected '(' after for")?;
        self.paren_depth += 1;
        self.skip_newlines();
        // `for (k in array)`.
        if let TokenKind::Ident(name) = self.peek().kind.clone() {
            if self
                .tokens
                .get(self.pos + 1)
                .is_some_and(|t| matches!(&t.kind, TokenKind::Ident(w) if w == "in"))
            {
                self.bump();
                self.bump();
                let array = self.expr(0)?;
                self.skip_newlines();
                self.expect(&TokenKind::RParen, "expected ')' after for-in")?;
                self.paren_depth = self.paren_depth.saturating_sub(1);
                let body = Box::new(self.body_stmt()?);
                let span = start.join(body.span);
                return Ok(Stmt {
                    kind: StmtKind::ForIn {
                        var: name,
                        array,
                        body,
                    },
                    span,
                });
            }
        }
        let init = if self.at(&TokenKind::Semicolon) {
            None
        } else {
            Some(self.expr(0)?)
        };
        self.expect(&TokenKind::Semicolon, "expected ';' in for header")?;
        let cond = if self.at(&TokenKind::Semicolon) {
            None
        } else {
            Some(self.expr(0)?)
        };
        self.expect(&TokenKind::Semicolon, "expected ';' in for header")?;
        let step = if self.at(&TokenKind::RParen) {
            None
        } else {
            Some(self.expr(0)?)
        };
        self.expect(&TokenKind::RParen, "expected ')' after for header")?;
        self.paren_depth = self.paren_depth.saturating_sub(1);
        let body = Box::new(self.body_stmt()?);
        let span = start.join(body.span);
        Ok(Stmt {
            kind: StmtKind::For {
                init,
                cond,
                step,
                body,
            },
            span,
        })
    }

    fn print_stmt(&mut self) -> Result<Stmt, QelError> {
        let keyword = self.bump();
        let printf = matches!(&keyword.kind, TokenKind::Ident(w) if w == "printf");
        let mut args = Vec::new();
        if !self.at_statement_end() && !self.at_redirect() {
            let previous = self.print_context;
            self.print_context = true;
            loop {
                args.push(self.expr(0)?);
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
                self.skip_newlines();
            }
            self.print_context = previous;
        }
        let redirect = if self.eat(&TokenKind::Gt) {
            Some((Redirect::Truncate, self.expr(0)?))
        } else if self.eat(&TokenKind::RedirectAppend) {
            Some((Redirect::Append, self.expr(0)?))
        } else if self.at(&TokenKind::Pipe) {
            return Err(QelError::parse(
                self.peek().span,
                "output pipes are not supported inside qel; pipe the command itself instead",
            ));
        } else {
            None
        };
        self.expect_end()?;
        let end = redirect
            .as_ref()
            .map(|(_, e)| e.span)
            .unwrap_or(keyword.span);
        Ok(Stmt {
            kind: StmtKind::Print {
                args,
                printf,
                redirect,
            },
            span: keyword.span.join(end),
        })
    }

    fn delete_stmt(&mut self) -> Result<Stmt, QelError> {
        let start = self.bump().span;
        let target = self.expr(0)?;
        let target_span = target.span;
        let (array, keys) = match target.kind {
            ExprKind::ArrayGet(base, keys) => (*base, keys),
            kind @ ExprKind::Var(_) => (
                Expr {
                    kind,
                    span: target_span,
                },
                Vec::new(),
            ),
            _ => {
                return Err(QelError::parse(
                    target_span,
                    "delete needs an array or array element",
                ))
            }
        };
        self.expect_end()?;
        Ok(Stmt {
            kind: StmtKind::Delete { array, keys },
            span: start.join(target_span),
        })
    }

    fn body_stmt(&mut self) -> Result<Stmt, QelError> {
        self.skip_separators();
        self.statement()
    }

    // ── expressions ──────────────────────────────────────────────────────

    fn expr(&mut self, min_bp: u8) -> Result<Expr, QelError> {
        self.depth += 1;
        if self.depth > 512 {
            self.depth -= 1;
            return Err(QelError::parse(
                self.peek().span,
                "expression nesting is too deep (limit 512)",
            ));
        }
        let result = self.expr_inner(min_bp);
        self.depth -= 1;
        result
    }

    fn expr_inner(&mut self, min_bp: u8) -> Result<Expr, QelError> {
        let mut lhs = self.prefix()?;
        loop {
            if self.paren_depth > 0 {
                self.skip_newlines();
            }
            if min_bp <= 1 {
                if let Some(op) = self.assignment_op() {
                    let op_span = self.bump().span;
                    let rhs = self.expr(1)?;
                    let span = lhs.span.join(rhs.span);
                    lhs = Expr {
                        kind: ExprKind::Assign(op, Box::new(lhs), Box::new(rhs)),
                        span: span.join(op_span),
                    };
                    continue;
                }
            }
            if min_bp <= 2 && self.eat(&TokenKind::Question) {
                let yes = self.expr(0)?;
                self.expect(&TokenKind::Colon, "expected ':' in conditional")?;
                let no = self.expr(2)?;
                let span = lhs.span.join(no.span);
                lhs = Expr {
                    kind: ExprKind::Ternary(Box::new(lhs), Box::new(yes), Box::new(no)),
                    span,
                };
                continue;
            }
            if min_bp <= 3 && self.word("in") {
                self.bump();
                let rhs = self.expr(4)?;
                let span = lhs.span.join(rhs.span);
                lhs = Expr {
                    kind: ExprKind::In(Box::new(lhs), Box::new(rhs)),
                    span,
                };
                continue;
            }
            if let Some((lbp, rbp, op)) = self.binary_op() {
                if lbp < min_bp {
                    break;
                }
                // In `print`, a top-level `>` is output redirection, not a
                // comparison. Parenthesise the comparison when redirecting.
                if self.print_context && self.paren_depth == 0 && op == BinOp::Gt {
                    break;
                }
                self.bump();
                let rhs = self.expr(rbp)?;
                let span = lhs.span.join(rhs.span);
                lhs = Expr {
                    kind: ExprKind::Binary(op, Box::new(lhs), Box::new(rhs)),
                    span,
                };
                continue;
            }
            // awk's invisible concatenation. `qel` without --awk requires
            // the explicit `..` operator.
            if self.awk_mode && min_bp <= 8 && self.starts_expression() {
                let rhs = self.expr(9)?;
                let span = lhs.span.join(rhs.span);
                lhs = Expr {
                    kind: ExprKind::Binary(BinOp::Concat, Box::new(lhs), Box::new(rhs)),
                    span,
                };
                continue;
            }
            break;
        }
        Ok(lhs)
    }

    fn prefix(&mut self) -> Result<Expr, QelError> {
        if self.paren_depth > 0 {
            self.skip_newlines();
        }
        let tok = self.bump();
        let mut expr = match tok.kind {
            TokenKind::Number(n) => Expr {
                kind: ExprKind::Number(n),
                span: tok.span,
            },
            TokenKind::String(s) => Expr {
                kind: ExprKind::String(s),
                span: tok.span,
            },
            TokenKind::Regex(r) => Expr {
                kind: ExprKind::Regex(r),
                span: tok.span,
            },
            TokenKind::Ident(name) => {
                if self.eat(&TokenKind::LParen) {
                    self.paren_depth += 1;
                    self.skip_newlines();
                    let mut args = Vec::new();
                    if !self.at(&TokenKind::RParen) {
                        loop {
                            args.push(self.expr(0)?);
                            self.skip_newlines();
                            if !self.eat(&TokenKind::Comma) {
                                break;
                            }
                            self.skip_newlines();
                        }
                    }
                    let close = self.expect(&TokenKind::RParen, "expected ')' after arguments")?;
                    self.paren_depth = self.paren_depth.saturating_sub(1);
                    Expr {
                        kind: ExprKind::Call(name, args),
                        span: tok.span.join(close.span),
                    }
                } else if name == "length" {
                    Expr {
                        kind: ExprKind::Call(name, Vec::new()),
                        span: tok.span,
                    }
                } else {
                    Expr {
                        kind: ExprKind::Var(name),
                        span: tok.span,
                    }
                }
            }
            TokenKind::Dollar => {
                let inner = self.expr(12)?;
                let span = tok.span.join(inner.span);
                Expr {
                    kind: ExprKind::Field(Box::new(inner)),
                    span,
                }
            }
            TokenKind::Minus => {
                let rhs = self.expr(12)?;
                let span = tok.span.join(rhs.span);
                Expr {
                    kind: ExprKind::Unary(UnOp::Neg, Box::new(rhs)),
                    span,
                }
            }
            TokenKind::Plus => {
                let rhs = self.expr(12)?;
                let span = tok.span.join(rhs.span);
                Expr {
                    kind: ExprKind::Unary(UnOp::Pos, Box::new(rhs)),
                    span,
                }
            }
            TokenKind::Not => {
                let rhs = self.expr(12)?;
                let span = tok.span.join(rhs.span);
                Expr {
                    kind: ExprKind::Unary(UnOp::Not, Box::new(rhs)),
                    span,
                }
            }
            TokenKind::PlusPlus | TokenKind::MinusMinus => {
                let delta = if matches!(tok.kind, TokenKind::PlusPlus) {
                    1.0
                } else {
                    -1.0
                };
                let target = self.expr(12)?;
                let span = tok.span.join(target.span);
                Expr {
                    kind: ExprKind::IncDec {
                        target: Box::new(target),
                        delta,
                        post: false,
                    },
                    span,
                }
            }
            TokenKind::LParen => {
                self.paren_depth += 1;
                self.skip_newlines();
                let inner = self.expr(0)?;
                self.skip_newlines();
                let close = self.expect(&TokenKind::RParen, "expected ')'")?;
                self.paren_depth = self.paren_depth.saturating_sub(1);
                Expr {
                    span: tok.span.join(close.span),
                    ..inner
                }
            }
            TokenKind::Eof => {
                return Err(QelError::parse(tok.span, "unexpected end of program"));
            }
            other => {
                return Err(QelError::parse(
                    tok.span,
                    format!("expected an expression, found {}", describe(&other)),
                ));
            }
        };

        // Postfix array access and increment/decrement.
        loop {
            if self.eat(&TokenKind::LBracket) {
                self.paren_depth += 1;
                self.skip_newlines();
                let mut keys = Vec::new();
                if !self.at(&TokenKind::RBracket) {
                    loop {
                        keys.push(self.expr(0)?);
                        self.skip_newlines();
                        if !self.eat(&TokenKind::Comma) {
                            break;
                        }
                        self.skip_newlines();
                    }
                }
                let close = self.expect(&TokenKind::RBracket, "expected ']'")?;
                self.paren_depth = self.paren_depth.saturating_sub(1);
                let span = expr.span.join(close.span);
                expr = Expr {
                    kind: ExprKind::ArrayGet(Box::new(expr), keys),
                    span,
                };
                continue;
            }
            if self.at(&TokenKind::PlusPlus) || self.at(&TokenKind::MinusMinus) {
                let op = self.bump();
                let delta = if matches!(op.kind, TokenKind::PlusPlus) {
                    1.0
                } else {
                    -1.0
                };
                let span = expr.span.join(op.span);
                expr = Expr {
                    kind: ExprKind::IncDec {
                        target: Box::new(expr),
                        delta,
                        post: true,
                    },
                    span,
                };
                continue;
            }
            break;
        }
        Ok(expr)
    }

    fn assignment_op(&self) -> Option<AssignOp> {
        match self.peek().kind {
            TokenKind::Eq => Some(AssignOp::Set),
            TokenKind::PlusEq => Some(AssignOp::Add),
            TokenKind::MinusEq => Some(AssignOp::Sub),
            TokenKind::StarEq => Some(AssignOp::Mul),
            TokenKind::SlashEq => Some(AssignOp::Div),
            TokenKind::PercentEq => Some(AssignOp::Mod),
            TokenKind::CaretEq => Some(AssignOp::Pow),
            _ => None,
        }
    }

    fn binary_op(&self) -> Option<(u8, u8, BinOp)> {
        let (lbp, rbp, op) = match self.peek().kind {
            TokenKind::OrOr => (3, 4, BinOp::Or),
            TokenKind::AndAnd => (4, 5, BinOp::And),
            TokenKind::Match => (6, 7, BinOp::Match),
            TokenKind::NotMatch => (6, 7, BinOp::NotMatch),
            TokenKind::EqEq => (7, 8, BinOp::Eq),
            TokenKind::NotEq => (7, 8, BinOp::Ne),
            TokenKind::Lt => (7, 8, BinOp::Lt),
            TokenKind::LtEq => (7, 8, BinOp::Le),
            TokenKind::Gt => (7, 8, BinOp::Gt),
            TokenKind::GtEq => (7, 8, BinOp::Ge),
            TokenKind::DotDot => (8, 9, BinOp::Concat),
            TokenKind::Plus => (9, 10, BinOp::Add),
            TokenKind::Minus => (9, 10, BinOp::Sub),
            TokenKind::Star => (10, 11, BinOp::Mul),
            TokenKind::Slash => (10, 11, BinOp::Div),
            TokenKind::Percent => (10, 11, BinOp::Mod),
            // Right-associative.
            TokenKind::Caret => (11, 11, BinOp::Pow),
            _ => return None,
        };
        Some((lbp, rbp, op))
    }

    fn starts_expression(&self) -> bool {
        matches!(
            self.peek().kind,
            TokenKind::Number(_)
                | TokenKind::String(_)
                | TokenKind::Regex(_)
                | TokenKind::Ident(_)
                | TokenKind::Dollar
                | TokenKind::LParen
                | TokenKind::Not
                | TokenKind::Plus
                | TokenKind::Minus
                | TokenKind::PlusPlus
                | TokenKind::MinusMinus
        )
    }

    // ── token helpers ────────────────────────────────────────────────────

    fn peek(&self) -> &Token {
        &self.tokens[self.pos.min(self.tokens.len() - 1)]
    }

    fn bump(&mut self) -> Token {
        let token = self.peek().clone();
        if !matches!(token.kind, TokenKind::Eof) {
            self.pos += 1;
        }
        token
    }

    fn at(&self, kind: &TokenKind) -> bool {
        same_variant(&self.peek().kind, kind)
    }

    fn eat(&mut self, kind: &TokenKind) -> bool {
        if self.at(kind) {
            self.bump();
            true
        } else {
            false
        }
    }

    fn expect(&mut self, kind: &TokenKind, message: &str) -> Result<Token, QelError> {
        if self.at(kind) {
            Ok(self.bump())
        } else {
            Err(QelError::parse(
                self.peek().span,
                format!("{message}, found {}", describe(&self.peek().kind)),
            ))
        }
    }

    fn word(&self, word: &str) -> bool {
        matches!(&self.peek().kind, TokenKind::Ident(w) if w == word)
    }

    fn ident_name(&mut self, what: &str) -> Result<String, QelError> {
        match self.peek().kind.clone() {
            TokenKind::Ident(name) => {
                self.bump();
                Ok(name)
            }
            other => Err(QelError::parse(
                self.peek().span,
                format!("expected {what}, found {}", describe(&other)),
            )),
        }
    }

    fn at_statement_end(&self) -> bool {
        matches!(
            self.peek().kind,
            TokenKind::Newline | TokenKind::Semicolon | TokenKind::RBrace | TokenKind::Eof
        )
    }

    fn at_redirect(&self) -> bool {
        matches!(
            self.peek().kind,
            TokenKind::Gt | TokenKind::RedirectAppend | TokenKind::Pipe
        )
    }

    fn expect_end(&mut self) -> Result<(), QelError> {
        if self.at(&TokenKind::Semicolon) {
            self.bump();
            return Ok(());
        }
        if self.at(&TokenKind::Newline) || self.at(&TokenKind::RBrace) || self.at(&TokenKind::Eof) {
            return Ok(());
        }
        Err(QelError::parse(
            self.peek().span,
            format!(
                "expected end of statement, found {}",
                describe(&self.peek().kind)
            ),
        ))
    }

    fn skip_newlines(&mut self) {
        while self.at(&TokenKind::Newline) {
            self.bump();
        }
    }

    fn skip_separators(&mut self) {
        while self.at(&TokenKind::Newline) || self.at(&TokenKind::Semicolon) {
            self.bump();
        }
    }
}

fn same_variant(a: &TokenKind, b: &TokenKind) -> bool {
    std::mem::discriminant(a) == std::mem::discriminant(b)
}

fn describe(kind: &TokenKind) -> String {
    match kind {
        TokenKind::Number(n) => format!("number {n}"),
        TokenKind::String(_) => "string".to_string(),
        TokenKind::Regex(_) => "regex".to_string(),
        TokenKind::Ident(name) => format!("'{name}'"),
        TokenKind::Newline => "end of line".to_string(),
        TokenKind::Eof => "end of program".to_string(),
        TokenKind::LParen => "'('".to_string(),
        TokenKind::RParen => "')'".to_string(),
        TokenKind::LBrace => "'{'".to_string(),
        TokenKind::RBrace => "'}'".to_string(),
        TokenKind::LBracket => "'['".to_string(),
        TokenKind::RBracket => "']'".to_string(),
        other => format!("{other:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn program(src: &str) -> Program {
        parse(src, false).unwrap()
    }

    #[test]
    fn parses_begin_end_and_rules() {
        let p = program(
            r#"
            BEGIN { FS = ","; count = 0 }
            NR == 1 { print "head" }
            { count += NF }
            END { print count }
            "#,
        );
        assert_eq!(p.begin.len(), 2);
        assert_eq!(p.rules.len(), 2);
        assert_eq!(p.end.len(), 1);
    }

    #[test]
    fn parses_precedence_and_concat() {
        let p = program(r#"{ print 1 + 2 * 3 .. "x" }"#);
        let StmtKind::Print { args, .. } = &p.rules[0].action.as_ref().unwrap()[0].kind else {
            panic!("print");
        };
        assert!(matches!(
            args[0].kind,
            ExprKind::Binary(BinOp::Concat, _, _)
        ));
    }

    #[test]
    fn print_accepts_comparisons_and_keeps_redirects() {
        let p = program(r#"{ print $1 == "a", $2 > "out.txt" }"#);
        let StmtKind::Print { args, redirect, .. } = &p.rules[0].action.as_ref().unwrap()[0].kind
        else {
            panic!("print");
        };
        assert_eq!(args.len(), 2);
        assert!(matches!(args[0].kind, ExprKind::Binary(BinOp::Eq, _, _)));
        assert!(matches!(redirect, Some((Redirect::Truncate, _))));
    }

    #[test]
    fn bare_length_is_a_call() {
        let p = program("{ print length }");
        let StmtKind::Print { args, .. } = &p.rules[0].action.as_ref().unwrap()[0].kind else {
            panic!("print");
        };
        assert!(matches!(&args[0].kind, ExprKind::Call(name, _) if name == "length"));
    }

    #[test]
    fn parses_range_and_functions() {
        let p = program(
            r#"
            function add(a, b) { return a + b }
            /start/, /end/ { print add(NR, 1) }
            "#,
        );
        assert_eq!(p.functions.len(), 1);
        assert!(matches!(p.rules[0].pattern, Some(Pattern::Range(_, _))));
    }

    #[test]
    fn awk_mode_accepts_adjacent_strings() {
        let p = parse(r#"{ print "a" 1 }"#, true).unwrap();
        let StmtKind::Print { args, .. } = &p.rules[0].action.as_ref().unwrap()[0].kind else {
            panic!("print");
        };
        assert!(matches!(
            args[0].kind,
            ExprKind::Binary(BinOp::Concat, _, _)
        ));
        assert!(parse(r#"{ print "a" 1 }"#, false).is_err());
    }

    #[test]
    fn parses_control_flow_and_arrays() {
        let p = program(
            r#"
            { for (i = 0; i < NF; i++) if ($i ~ /x/) a[$i]++; else delete a[$i] }
            END { for (k in a) print k, a[k] }
            "#,
        );
        assert_eq!(p.rules.len(), 1);
        assert_eq!(p.end.len(), 1);
    }

    #[test]
    fn errors_point_at_tokens() {
        let err = parse("BEGIN { print + }", false).unwrap_err();
        assert_eq!(err.kind, super::super::error::ErrorKind::Parse);
        assert!(err.message.contains("expression"));
        assert!(err.span.is_some());
    }
}
