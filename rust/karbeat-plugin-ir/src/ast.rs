//! The source as written: names are not resolved and types are not checked.

use crate::{error::Span, keyword::Keyword, ops::MathOp, types::ValueType};

#[derive(Clone, Debug, PartialEq)]
pub struct Spanned<T> {
    pub value: T,
    pub span: Span,
}

pub type Name = Spanned<String>;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Module {
    pub imports: Vec<Import>,
    pub constants: Vec<Constant>,
    pub globals: Vec<Global>,
    pub functions: Vec<Function>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Parameter {
    pub name: Name,
    pub ty: ValueType,
}

/// A host function. The name does not include the `daw.` prefix.
#[derive(Clone, Debug, PartialEq)]
pub struct Import {
    pub name: Name,
    pub parameters: Vec<Parameter>,
    pub result: Option<ValueType>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Constant {
    pub name: Name,
    pub ty: ValueType,
    pub value: Spanned<Literal>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Global {
    pub name: Name,
    pub exported: bool,
    pub ty: ValueType,
    pub value: Operand,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Function {
    pub name: Name,
    pub exported: bool,
    pub parameters: Vec<Parameter>,
    pub result: Option<ValueType>,
    pub body: Vec<Statement>,
}

/// Numbers stay text until the checker knows their type, so each is rounded only once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Literal {
    Integer(String),
    Float(String),
    Bool(bool),
    Nan,
    Infinity { negative: bool },
}

#[derive(Clone, Debug, PartialEq)]
pub enum OperandKind {
    Name(String),
    Literal(Literal),
}

pub type Operand = Spanned<OperandKind>;

/// An operation together with the keyword that named it.
#[derive(Clone, Debug, PartialEq)]
pub struct Operation {
    pub keyword: Keyword,
    pub op: MathOp,
    pub vector: bool,
    pub operands: Vec<Operand>,
}

/// The position after `load`, `store`, `vload`, and `vstore`.
#[derive(Clone, Debug, PartialEq)]
pub struct Address {
    pub base: Operand,
    pub index: Operand,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Call {
    pub function: Callee,
    pub arguments: Vec<Operand>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Callee {
    Host(Name),
    Function(Name),
}

#[derive(Clone, Debug, PartialEq)]
pub enum ExprKind {
    Operand(Operand),
    Operation(Operation),
    Select {
        vector: bool,
        condition: Operand,
        when_true: Operand,
        when_false: Operand,
    },
    Cast(Operand),
    Bitcast(Operand),
    Load {
        vector: bool,
        address: Address,
        align: Option<Spanned<String>>,
    },
    Addr {
        address: Address,
        element: ValueType,
    },
    Zero,
    Splat(Operand),
    Extract {
        vector: Operand,
        lane: Spanned<String>,
    },
    Replace {
        vector: Operand,
        lane: Spanned<String>,
        value: Operand,
    },
    Call(Call),
}

pub type Expr = Spanned<ExprKind>;

/// What `if` and `br_if` test: a `bool` or a comparison written in place.
#[derive(Clone, Debug, PartialEq)]
pub enum Condition {
    Value(Operand),
    Compare(Spanned<Operation>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Loop {
    pub label: Name,
    pub counter: Name,
    pub start: Operand,
    pub end: Operand,
    pub step: Option<Operand>,
    pub body: Vec<Statement>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum StatementKind {
    Assign {
        name: Name,
        ty: Option<ValueType>,
        value: Expr,
    },
    Store {
        vector: bool,
        address: Address,
        value: Operand,
        align: Option<Spanned<String>>,
    },
    Copy {
        destination: Operand,
        source: Operand,
        count: Operand,
    },
    Zero {
        destination: Operand,
        count: Operand,
    },
    Call(Call),
    Return(Option<Operand>),
    If {
        condition: Condition,
        then: Vec<Statement>,
        otherwise: Vec<Statement>,
    },
    Loop(Loop),
    /// `br` and `br_if`: leaves the loop with this label.
    Break {
        condition: Option<Condition>,
        label: Name,
    },
    Nop,
    Trap,
}

pub type Statement = Spanned<StatementKind>;
