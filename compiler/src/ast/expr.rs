use crate::{interner::IdentifierId, lexer::Literal};

#[derive(Clone, Debug)]
pub enum Expr {
    Identifier(IdentifierId),
    Literal(Literal),
    Call {
        callee: Box<Expr>,
        args: Box<[Expr]>,
    },
    Unary {
        kind: UnaryExprKind,
        expr: Box<Expr>,
    },
    Binary {
        kind: BinaryExprKind,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
    },
    Member {
        object: Box<Expr>,
        name: IdentifierId,
    },
    Index {
        array: Box<Expr>,
        key: Box<Expr>,
    },
    Assign {
        target: AssignTarget,
        value: Box<Expr>,
        kind: AssignKind,
    },
}

#[derive(Clone, Debug)]
pub enum AssignTarget {
    Identifier(IdentifierId),
    Member {
        object: Box<Expr>,
        name: IdentifierId,
    },
    Index {
        array: Box<Expr>,
        key: Box<Expr>,
    },
}

#[derive(Clone, Debug)]
pub enum AssignKind {
    Normal,
    Assignable(AssignableOp),
}

#[derive(Clone, Debug)]
pub enum UnaryExprKind {
    BitNot,
    BoolNot,
}

#[derive(Clone, Debug)]
pub enum AssignableOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    BitOr,
    BitAnd,
    BitXor,
    BoolOr,
    BoolAnd,
    BoolXor,
}

#[derive(Clone, Debug)]
pub enum BinaryExprKind {
    Assignable(AssignableOp),
    Eq,
    Lt,
    Gt,
    // todo: <=, >=
}
