use thiserror::Error;

use crate::types::ValueType;

/// A position in the source text. Both numbers start at 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub line: u32,
    pub column: u32,
}

/// The first problem found in a source text.
#[derive(Clone, Debug, Error, PartialEq, Eq)]
#[error("{}:{}: {kind}", span.line, span.column)]
pub struct IrError {
    pub span: Span,
    pub kind: IrErrorKind,
}

impl IrError {
    pub(crate) fn new(span: Span, kind: IrErrorKind) -> Self {
        Self { span, kind }
    }
}

#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum IrErrorKind {
    // =====================================
    // Lexer
    // =====================================
    #[error("unexpected character `{0}`")]
    UnexpectedCharacter(char),
    #[error("`{0}` is not a valid number")]
    InvalidNumber(String),
    #[error("`{0}` is not allowed in Digidaw IR: DigiDAW controls memory and threads")]
    ForbiddenWord(String),

    // =====================================
    // Parser
    // =====================================
    #[error("expected {expected}, found {found}")]
    Expected { expected: String, found: String },
    #[error("`{0}` is not supported yet")]
    NotSupportedYet(&'static str),
    #[error("imports must start with `daw.`")]
    ImportOutsideDaw,
    #[error("blocks are nested more than {0} levels deep")]
    NestedTooDeep(usize),

    // =====================================
    // Names
    // =====================================
    #[error("`{0}` is not defined here")]
    Undefined(String),
    #[error("`{0}` is already defined")]
    AlreadyDefined(String),
    #[error("`{0}` is not a variable")]
    NotAVariable(String),
    #[error("`{0}` is a constant and cannot be assigned")]
    AssignToConstant(String),
    #[error("`{0}` is a loop counter and cannot be assigned")]
    AssignToCounter(String),
    #[error("`{0}` is not a loop around this statement")]
    UnknownLabel(String),
    #[error("`{0}` calls itself, directly or through another function")]
    Recursion(String),

    // =====================================
    // Types
    // =====================================
    #[error("expected a value of type `{expected}`, found `{found}`")]
    TypeMismatch {
        expected: ValueType,
        found: ValueType,
    },
    #[error("`{literal}` is not a valid `{expected}` value")]
    InvalidLiteral {
        literal: String,
        expected: ValueType,
    },
    #[error("cannot tell the type here: write it after the name, as in `{0}: f32 = ...`")]
    TypeNeeded(String),
    #[error("cannot tell the type of this value: assign it to a variable with a type first")]
    OperandTypeNeeded,
    #[error("`{op}` does not work with `{ty}`")]
    InvalidOperand { op: &'static str, ty: ValueType },
    #[error("cannot convert `{from}` to `{to}` with `{op}`")]
    InvalidConversion {
        op: &'static str,
        from: ValueType,
        to: ValueType,
    },
    #[error("`{name}` takes {expected} arguments, found {found}")]
    ArgumentCount {
        name: String,
        expected: usize,
        found: usize,
    },
    #[error("`{0}` returns nothing, so it cannot be used as a value")]
    NoValue(String),
    #[error("global variables and constants cannot have the type `{0}`")]
    InvalidGlobalType(ValueType),

    // =====================================
    // Statements
    // =====================================
    #[error("this function must return a `{0}`")]
    MissingReturnValue(ValueType),
    #[error("this function returns nothing")]
    UnexpectedReturnValue,
    #[error("`{0}` can reach its end without returning a value")]
    MissingReturn(String),
    #[error("this statement can never run")]
    Unreachable,
    #[error("`step` must be a whole number from 1 to 2147483647")]
    InvalidStep,
    #[error("a loop counter must be `i32` or `u32`, found `{0}`")]
    InvalidCounterType(ValueType),
    #[error("`{ty}` has {lanes} lanes, so lane {lane} does not exist")]
    InvalidLane {
        ty: ValueType,
        lanes: u8,
        lane: String,
    },
    #[error("alignment must be a power of two and at most {0}")]
    InvalidAlignment(u32),
    #[error("the module has too many items")]
    TooManyItems,
}
