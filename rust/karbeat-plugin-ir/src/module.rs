//! Checked IR: names are resolved and every operand has the right type.

use crate::{
    ops::{BinaryOp, CompareOp, TernaryOp, UnaryOp},
    types::ValueType,
};

/// Counts host imports first and then the module's own functions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FuncId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GlobalId(pub u32);

/// Counts a function's parameters first and then its other variables.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LocalId(pub u32);

/// A loop, numbered within its function.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LoopId(pub u32);

#[derive(Clone, Debug, PartialEq)]
pub struct Module {
    pub imports: Vec<Import>,
    pub globals: Vec<Global>,
    pub functions: Vec<Function>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signature {
    pub parameters: Vec<ValueType>,
    pub result: Option<ValueType>,
}

/// A function that the host provides. The name does not include the `daw.` prefix.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Import {
    pub name: String,
    pub signature: Signature,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Global {
    pub name: String,
    pub exported: bool,
    pub ty: ValueType,
    pub initial: Constant,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Function {
    pub name: String,
    pub exported: bool,
    pub signature: Signature,

    /// The types of all locals. The parameters come first.
    pub locals: Vec<ValueType>,
    pub body: Vec<Statement>,
}

/// Unsigned integers, addresses, and `bool` are kept as the signed integer with the same bits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Constant {
    I32(i32),
    I64(i64),
    F32(f32),
    F64(f64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Value {
    Local(LocalId),
    Global(GlobalId),
    Constant(Constant),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Local(LocalId),
    Global(GlobalId),
}

/// An element in memory. Its address is `base` plus `index` times the size of one element.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MemoryAccess {
    /// The type that is read or written.
    pub ty: ValueType,

    /// The size of one element as a power of two. Vectors are indexed by lane.
    pub element_log2: u32,
    pub align_log2: u32,
    pub base: Value,
    pub index: Value,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Value(Value),
    Unary {
        op: UnaryOp,
        ty: ValueType,
        value: Value,
    },
    Binary {
        op: BinaryOp,
        ty: ValueType,
        left: Value,
        right: Value,
    },
    Ternary {
        op: TernaryOp,
        ty: ValueType,
        values: [Value; 3],
    },
    Compare(Comparison),
    /// `condition` is a `bool` for scalars and a mask for vectors.
    Select {
        ty: ValueType,
        condition: Value,
        when_true: Value,
        when_false: Value,
    },
    Cast {
        from: ValueType,
        to: ValueType,
        value: Value,
    },
    Bitcast {
        from: ValueType,
        to: ValueType,
        value: Value,
    },
    Load(MemoryAccess),
    Addr {
        element_log2: u32,
        base: Value,
        index: Value,
    },
    ZeroVector,
    Splat {
        ty: ValueType,
        value: Value,
    },
    Extract {
        ty: ValueType,
        vector: Value,
        lane: u8,
    },
    Replace {
        ty: ValueType,
        vector: Value,
        lane: u8,
        value: Value,
    },
    Call {
        function: FuncId,
        arguments: Vec<Value>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Comparison {
    pub op: CompareOp,
    /// The type of the two operands. Comparing vectors gives a mask, anything else a `bool`.
    pub ty: ValueType,
    pub left: Value,
    pub right: Value,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Condition {
    Value(Value),
    Compare(Comparison),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Assign {
    pub place: Place,
    pub value: Expr,
}

/// A counted loop. The body runs with `counter` at `start`, `start + step`, and so on, for as
/// long as it is below `end`. `end` is read once, before the first round.
#[derive(Clone, Debug, PartialEq)]
pub struct Loop {
    pub id: LoopId,
    /// `i32` or `u32`.
    pub counter_type: ValueType,
    pub counter: LocalId,

    /// Keeps the value that `end` had on entry.
    pub end_local: LocalId,
    pub start: Value,
    pub end: Value,

    /// Always at least 1.
    pub step: i32,
    pub body: Vec<Statement>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Statement {
    Assign(Assign),
    Store {
        access: MemoryAccess,
        value: Value,
    },
    /// Counts are in bytes.
    Copy {
        destination: Value,
        source: Value,
        count: Value,
    },
    Zero {
        destination: Value,
        count: Value,
    },
    Call {
        function: FuncId,
        arguments: Vec<Value>,
        /// Whether the call leaves a value that nobody uses.
        discards_result: bool,
    },
    Return(Option<Value>),
    If {
        condition: Condition,
        then: Vec<Statement>,
        otherwise: Vec<Statement>,
    },
    Loop(Loop),
    /// Leaves the loop with this number, always or when the condition holds.
    Break {
        condition: Option<Condition>,
        target: LoopId,
    },
    Trap,
}
