//! Digidaw IR: the text format that community plugins are compiled to.
//!
//! [`compile`] turns source text into a checked [`Module`]. Every name in it is resolved,
//! every value has a type, and every loop is counted, so a function always finishes.

pub mod ast;
mod checker;
mod error;
mod function_checker;
mod keyword;
mod lexer;
mod module;
mod ops;
mod parser;
mod types;

pub use checker::check;
pub use error::{IrError, IrErrorKind, Span};
pub use keyword::{FORBIDDEN_WORDS, Keyword};
pub use module::{
    Assign, Comparison, Condition, Constant, Expr, FuncId, Function, Global, GlobalId, Import,
    LocalId, Loop, LoopId, MemoryAccess, Module, Place, Signature, Statement, Value,
};
pub use ops::{BinaryOp, CompareOp, TernaryOp, UnaryOp};
pub use parser::parse;
pub use types::ValueType;

/// Parses and checks Digidaw IR.
pub fn compile(source: &str) -> Result<Module, IrError> {
    check(&parse(source)?)
}
