use crate::keyword::Keyword;

/// Operations with one operand. The result has the operand's type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnaryOp {
    Neg,
    Abs,
    Sqrt,
    Floor,
    Ceil,
    Trunc,
    Round,
    Not,
}

/// Operations with two operands of the same type. The result has that type too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Min,
    Max,
    CopySign,
    And,
    Or,
    Xor,
    Shl,
    Shr,
    RotateLeft,
    RotateRight,
}

/// Operations with three operands of the same type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TernaryOp {
    /// `a * b + c`, rounded after the multiplication and again after the addition.
    Fma,
    /// A value, its lower bound, and its upper bound.
    Clamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompareOp {
    Equal,
    NotEqual,
    Less,
    LessOrEqual,
    Greater,
    GreaterOrEqual,
}

/// An operation named by one keyword. `add` and `vadd` are the same operation on different types.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MathOp {
    Unary(UnaryOp),
    Binary(BinaryOp),
    Ternary(TernaryOp),
    Compare(CompareOp),
}

impl MathOp {
    /// The operation, and whether the keyword is the vector form.
    pub(crate) fn from_keyword(keyword: Keyword) -> Option<(Self, bool)> {
        let scalar = |op| Some((op, false));
        let vector = |op| Some((op, true));

        match keyword {
            Keyword::Neg => scalar(Self::Unary(UnaryOp::Neg)),
            Keyword::Abs => scalar(Self::Unary(UnaryOp::Abs)),
            Keyword::Sqrt => scalar(Self::Unary(UnaryOp::Sqrt)),
            Keyword::Floor => scalar(Self::Unary(UnaryOp::Floor)),
            Keyword::Ceil => scalar(Self::Unary(UnaryOp::Ceil)),
            Keyword::Ftrunc => scalar(Self::Unary(UnaryOp::Trunc)),
            Keyword::Round => scalar(Self::Unary(UnaryOp::Round)),
            Keyword::Not => scalar(Self::Unary(UnaryOp::Not)),

            Keyword::Add => scalar(Self::Binary(BinaryOp::Add)),
            Keyword::Sub => scalar(Self::Binary(BinaryOp::Sub)),
            Keyword::Mul => scalar(Self::Binary(BinaryOp::Mul)),
            Keyword::Div => scalar(Self::Binary(BinaryOp::Div)),
            Keyword::Rem => scalar(Self::Binary(BinaryOp::Rem)),
            Keyword::Min => scalar(Self::Binary(BinaryOp::Min)),
            Keyword::Max => scalar(Self::Binary(BinaryOp::Max)),
            Keyword::Copysign => scalar(Self::Binary(BinaryOp::CopySign)),
            Keyword::And => scalar(Self::Binary(BinaryOp::And)),
            Keyword::Or => scalar(Self::Binary(BinaryOp::Or)),
            Keyword::Xor => scalar(Self::Binary(BinaryOp::Xor)),
            Keyword::Shl => scalar(Self::Binary(BinaryOp::Shl)),
            Keyword::Shr => scalar(Self::Binary(BinaryOp::Shr)),
            Keyword::Rotl => scalar(Self::Binary(BinaryOp::RotateLeft)),
            Keyword::Rotr => scalar(Self::Binary(BinaryOp::RotateRight)),

            Keyword::Fma => scalar(Self::Ternary(TernaryOp::Fma)),
            Keyword::Clamp => scalar(Self::Ternary(TernaryOp::Clamp)),

            Keyword::Eq => scalar(Self::Compare(CompareOp::Equal)),
            Keyword::Ne => scalar(Self::Compare(CompareOp::NotEqual)),
            Keyword::Lt => scalar(Self::Compare(CompareOp::Less)),
            Keyword::Le => scalar(Self::Compare(CompareOp::LessOrEqual)),
            Keyword::Gt => scalar(Self::Compare(CompareOp::Greater)),
            Keyword::Ge => scalar(Self::Compare(CompareOp::GreaterOrEqual)),

            Keyword::Vneg => vector(Self::Unary(UnaryOp::Neg)),
            Keyword::Vabs => vector(Self::Unary(UnaryOp::Abs)),
            Keyword::Vsqrt => vector(Self::Unary(UnaryOp::Sqrt)),
            Keyword::Vfloor => vector(Self::Unary(UnaryOp::Floor)),
            Keyword::Vceil => vector(Self::Unary(UnaryOp::Ceil)),
            Keyword::Vtrunc => vector(Self::Unary(UnaryOp::Trunc)),
            Keyword::Vround => vector(Self::Unary(UnaryOp::Round)),
            Keyword::Vnot => vector(Self::Unary(UnaryOp::Not)),

            Keyword::Vadd => vector(Self::Binary(BinaryOp::Add)),
            Keyword::Vsub => vector(Self::Binary(BinaryOp::Sub)),
            Keyword::Vmul => vector(Self::Binary(BinaryOp::Mul)),
            Keyword::Vdiv => vector(Self::Binary(BinaryOp::Div)),
            Keyword::Vmin => vector(Self::Binary(BinaryOp::Min)),
            Keyword::Vmax => vector(Self::Binary(BinaryOp::Max)),
            Keyword::Vcopysign => vector(Self::Binary(BinaryOp::CopySign)),
            Keyword::Vand => vector(Self::Binary(BinaryOp::And)),
            Keyword::Vor => vector(Self::Binary(BinaryOp::Or)),
            Keyword::Vxor => vector(Self::Binary(BinaryOp::Xor)),

            Keyword::Vfma => vector(Self::Ternary(TernaryOp::Fma)),
            Keyword::Vclamp => vector(Self::Ternary(TernaryOp::Clamp)),

            Keyword::Veq => vector(Self::Compare(CompareOp::Equal)),
            Keyword::Vne => vector(Self::Compare(CompareOp::NotEqual)),
            Keyword::Vlt => vector(Self::Compare(CompareOp::Less)),
            Keyword::Vle => vector(Self::Compare(CompareOp::LessOrEqual)),
            Keyword::Vgt => vector(Self::Compare(CompareOp::Greater)),
            Keyword::Vge => vector(Self::Compare(CompareOp::GreaterOrEqual)),

            _ => None,
        }
    }
}
