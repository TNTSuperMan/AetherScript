use crate::{
    ast::{
        AstError,
        expr::{AssignKind, AssignTarget, AssignableOp, BinaryExprKind, Expr, UnaryExprKind},
        parser::Parser,
    },
    err,
    lexer::{Symbol, TokenKind},
    next,
};

fn expr_to_target(expr: Expr, at: usize) -> Result<AssignTarget, AstError> {
    match expr {
        Expr::Identifier(id) => Ok(AssignTarget::Identifier(id)),
        Expr::Member { object, name } => Ok(AssignTarget::Member { object, name }),
        Expr::Index { array, key } => Ok(AssignTarget::Index { array, key }),
        _ => err!(at, "cannot assign to {expr:?}"),
    }
}

// op token must already taken
fn try_binary_symbol_op(
    expr: Expr,
    op: Symbol,
    at: usize,
    iter: &mut super::helper::LexHelper<impl super::helper::LexIter>,
) -> Result<Expr, AstError> {
    let assignable = match op {
        Symbol::Plus => Some(AssignableOp::Add),
        Symbol::Minus => Some(AssignableOp::Sub),
        Symbol::Star => Some(AssignableOp::Mul),
        Symbol::Slash => Some(AssignableOp::Div),
        Symbol::Percent => Some(AssignableOp::Mul),

        Symbol::Or => {
            if *iter.peek()?.1 == TokenKind::Symbol(Symbol::Or) {
                iter.take_one();
                Some(AssignableOp::BoolOr)
            } else {
                Some(AssignableOp::BitOr)
            }
        }
        Symbol::And => {
            if *iter.peek()?.1 == TokenKind::Symbol(Symbol::And) {
                iter.take_one();
                Some(AssignableOp::BoolAnd)
            } else {
                Some(AssignableOp::BitAnd)
            }
        }
        Symbol::Caret => {
            if *iter.peek()?.1 == TokenKind::Symbol(Symbol::Caret) {
                iter.take_one();
                Some(AssignableOp::BoolXor)
            } else {
                Some(AssignableOp::BitXor)
            }
        }
        _ => None,
    };
    let expr = if *iter.peek()?.1 == TokenKind::Symbol(Symbol::Eq) {
        iter.take_one();
        let Some(assignable) = assignable else {
            err!(at, "{op:?} is not assignable op")
        };
        Expr::Assign {
            target: expr_to_target(expr, at)?,
            value: Box::new(Expr::parse(iter)?),
            kind: AssignKind::Assignable(assignable),
        }
    } else {
        Expr::Binary {
            kind: if let Some(assignable) = assignable {
                BinaryExprKind::Assignable(assignable)
            } else {
                match op {
                    Symbol::Lt => BinaryExprKind::Lt,
                    Symbol::Gt => BinaryExprKind::Gt,
                    _ => err!(at, "unknown symbol: {op:?}"),
                }
            },
            lhs: Box::new(expr),
            rhs: Box::new(Expr::parse(iter)?),
        }
    };
    Ok(expr)
}

impl Parser for Expr {
    fn parse<I: super::helper::LexIter>(
        iter: &mut super::helper::LexHelper<I>,
    ) -> Result<Self, AstError> {
        let mut expr = match iter.next()? {
            (_, TokenKind::Literal(literal)) => Expr::Literal(literal),
            (_, TokenKind::Identifier(id)) => Expr::Identifier(id),
            (_, TokenKind::Symbol(Symbol::Bang)) => {
                return Ok(Expr::Unary {
                    kind: UnaryExprKind::BoolNot,
                    expr: Box::new(Expr::parse(iter)?),
                });
            }
            (_, TokenKind::Symbol(Symbol::Tilde)) => {
                return Ok(Expr::Unary {
                    kind: UnaryExprKind::BitNot,
                    expr: Box::new(Expr::parse(iter)?),
                });
            }
            (at, t) => err!(at, "unknown or unimplemented token: {t:?} (while expr)"),
        };
        loop {
            match iter.peek()? {
                (at, TokenKind::Symbol(sym)) => match sym {
                    Symbol::OpenParen => {
                        iter.take_one();
                        let args = Expr::parse_multi(iter, Symbol::Comma, Symbol::CloseParen)?;
                        expr = Expr::Call {
                            callee: Box::new(expr),
                            args,
                        };
                    }
                    Symbol::Dot => {
                        iter.take_one();
                        let (_, name) = next!(iter, TokenKind::Identifier(id) => id)?;
                        expr = Expr::Member {
                            object: Box::new(expr),
                            name,
                        };
                    }
                    Symbol::OpenBracket => {
                        iter.take_one();
                        let key = Expr::parse(iter)?;
                        next!(iter, TokenKind::Symbol(Symbol::CloseBracket) => {})?;
                        expr = Expr::Index {
                            array: Box::new(expr),
                            key: Box::new(key),
                        };
                    }
                    Symbol::Eq => {
                        iter.take_one();
                        if *iter.peek()?.1 == TokenKind::Symbol(Symbol::Eq) {
                            iter.take_one();
                            return Ok(Expr::Binary {
                                kind: BinaryExprKind::Eq,
                                lhs: Box::new(expr),
                                rhs: Box::new(Expr::parse(iter)?),
                            });
                        } else {
                            return Ok(Expr::Assign {
                                target: expr_to_target(expr, at)?,
                                value: Box::new(Expr::parse(iter)?),
                                kind: AssignKind::Normal,
                            });
                        }
                    }
                    Symbol::Plus
                    | Symbol::Minus
                    | Symbol::Star
                    | Symbol::Slash
                    | Symbol::Percent
                    | Symbol::Or
                    | Symbol::And
                    | Symbol::Caret
                    | Symbol::Lt
                    | Symbol::Gt => {
                        let sym = *sym;
                        iter.take_one();
                        return try_binary_symbol_op(expr, sym, at, iter);
                    }
                    _ => return Ok(expr),
                },
                _ => return Ok(expr),
            }
        }
    }
}
