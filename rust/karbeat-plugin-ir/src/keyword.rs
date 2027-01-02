/// Words that Digidaw IR rejects on purpose, so that plugins cannot manage memory or threads.
pub const FORBIDDEN_WORDS: [&str; 16] = [
    "new", "delete", "alloc", "free", "gc", "class", "async", "await", "thread", "spawn", "lock",
    "mutex", "atomic", "try", "catch", "throw",
];

macro_rules! keywords {
    ($($variant:ident => $text:literal),+ $(,)?) => {
        /// Every reserved word of Digidaw IR, including those that cannot be compiled yet.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Keyword {
            $($variant),+
        }

        impl Keyword {
            pub const ALL: &[Self] = &[$(Self::$variant),+];

            pub fn from_word(word: &str) -> Option<Self> {
                match word {
                    $($text => Some(Self::$variant),)+
                    _ => None,
                }
            }

            pub fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $text),+
                }
            }
        }
    };
}

keywords! {
    // Modules and functions
    Import => "import",
    Export => "export",
    Fn => "fn",
    EndFn => "end_fn",
    Global => "global",
    Const => "const",
    Struct => "struct",
    EndStruct => "end_struct",
    Enum => "enum",
    EndEnum => "end_enum",
    Call => "call",
    Ret => "ret",
    Daw => "daw",

    // Types
    I8 => "i8",
    I16 => "i16",
    I32 => "i32",
    I64 => "i64",
    I128 => "i128",
    U8 => "u8",
    U16 => "u16",
    U32 => "u32",
    U64 => "u64",
    U128 => "u128",
    F32 => "f32",
    F64 => "f64",
    Bool => "bool",
    Void => "void",
    Ptr => "ptr",
    V16I8 => "v16i8",
    V16U8 => "v16u8",
    V8I16 => "v8i16",
    V8U16 => "v8u16",
    V4I32 => "v4i32",
    V4U32 => "v4u32",
    V2I64 => "v2i64",
    V2U64 => "v2u64",
    V4F32 => "v4f32",
    V2F64 => "v2f64",
    V16Mask => "v16mask",
    V8Mask => "v8mask",
    V4Mask => "v4mask",
    V2Mask => "v2mask",
    V128 => "v128",

    // Memory
    Load => "load",
    Store => "store",
    Vload => "vload",
    Vstore => "vstore",
    Align => "align",
    Stack => "stack",
    Addr => "addr",
    Copy => "copy",
    Zero => "zero",
    FieldGet => "field_get",
    FieldSet => "field_set",
    TagGet => "tag_get",
    TagSet => "tag_set",

    // Conversions
    Cast => "cast",
    SatCast => "sat_cast",
    Bitcast => "bitcast",

    // Scalar math
    Add => "add",
    Sub => "sub",
    Mul => "mul",
    Div => "div",
    Rem => "rem",
    Neg => "neg",
    Fma => "fma",
    Abs => "abs",
    Min => "min",
    Max => "max",
    Clamp => "clamp",
    Sqrt => "sqrt",
    Copysign => "copysign",
    Floor => "floor",
    Ceil => "ceil",
    Ftrunc => "ftrunc",
    Round => "round",
    And => "and",
    Or => "or",
    Xor => "xor",
    Not => "not",
    Shl => "shl",
    Shr => "shr",
    Rotl => "rotl",
    Rotr => "rotr",

    // Comparison and selection
    Eq => "eq",
    Ne => "ne",
    Lt => "lt",
    Le => "le",
    Gt => "gt",
    Ge => "ge",
    Select => "select",
    Veq => "veq",
    Vne => "vne",
    Vlt => "vlt",
    Vle => "vle",
    Vgt => "vgt",
    Vge => "vge",
    Vselect => "vselect",

    // Vectors
    Vzero => "vzero",
    Vsplat => "vsplat",
    Vextract => "vextract",
    Vreplace => "vreplace",
    Vshuffle => "vshuffle",
    Vadd => "vadd",
    Vsub => "vsub",
    Vmul => "vmul",
    Vdiv => "vdiv",
    Vneg => "vneg",
    Vfma => "vfma",
    Vabs => "vabs",
    Vmin => "vmin",
    Vmax => "vmax",
    Vclamp => "vclamp",
    Vsqrt => "vsqrt",
    Vcopysign => "vcopysign",
    Vfloor => "vfloor",
    Vceil => "vceil",
    Vtrunc => "vtrunc",
    Vround => "vround",
    Vand => "vand",
    Vor => "vor",
    Vxor => "vxor",
    Vnot => "vnot",
    Vshl => "vshl",
    Vshr => "vshr",
    Vsum => "vsum",
    VminAll => "vmin_all",
    VmaxAll => "vmax_all",
    Vany => "vany",
    Vall => "vall",

    // Control flow
    If => "if",
    Else => "else",
    EndIf => "end_if",
    Loop => "loop",
    In => "in",
    Step => "step",
    EndLoop => "end_loop",
    Br => "br",
    BrIf => "br_if",
    Match => "match",
    Case => "case",
    Default => "default",
    EndMatch => "end_match",
    Nop => "nop",
    Trap => "trap",

    // Literals
    True => "true",
    False => "false",
    Nan => "nan",
    Inf => "inf",
}
