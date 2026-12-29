#![allow(dead_code)] // 未使用のAST構造体の警告を黙らせる

use crate::ast::{
    func::Func,
    structs::{Enum, Impl, Struct},
};
pub use parser::{error::AstError, parse};

pub mod expr;
pub mod func;
mod parser;
pub mod stmt;
pub mod structs;
pub mod types;

#[derive(Clone, Debug)]
pub struct Module {
    pub statements: Box<[ModuleStatement]>,
}

#[derive(Clone, Debug)]
pub enum ModuleStatement {
    Func(Func),
    Struct(Struct),
    Enum(Enum),
    Impl(Impl),
}
