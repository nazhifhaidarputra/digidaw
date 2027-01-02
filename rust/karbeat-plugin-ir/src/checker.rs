use std::collections::HashMap;

use crate::{
    ast::{self, Literal, Name, OperandKind},
    error::{IrError, IrErrorKind, Span},
    function_checker::{CallSite, FunctionChecker},
    module::{Constant, FuncId, Function, Global, GlobalId, Import, Module, Signature},
    types::ValueType,
};

/// Resolves names and checks types.
pub fn check(module: &ast::Module) -> Result<Module, IrError> {
    let mut symbols = Symbols::default();

    let mut imports = Vec::with_capacity(module.imports.len());
    for import in &module.imports {
        let signature = signature(&import.parameters, import.result);
        symbols.add_import(&import.name, signature.clone())?;
        imports.push(Import {
            name: import.name.value.clone(),
            signature,
        });
    }

    for constant in &module.constants {
        reject_vector(constant.ty, constant.name.span)?;
        let value = literal(&constant.value.value, constant.ty, constant.value.span)?;
        symbols.add(
            &constant.name,
            Symbol::Constant {
                ty: constant.ty,
                value,
            },
        )?;
    }

    let mut globals = Vec::with_capacity(module.globals.len());
    for global in &module.globals {
        let id = GlobalId(index(globals.len(), global.name.span)?);
        reject_vector(global.ty, global.name.span)?;
        globals.push(Global {
            name: global.name.value.clone(),
            exported: global.exported,
            ty: global.ty,
            initial: symbols.initial_value(global)?,
        });
        symbols.add(&global.name, Symbol::Global { id, ty: global.ty })?;
    }

    // All names come first, because a function may call one that is defined further down.
    for function in &module.functions {
        symbols.add_function(
            &function.name,
            signature(&function.parameters, function.result),
        )?;
    }

    let mut functions = Vec::with_capacity(module.functions.len());
    let mut calls = Vec::with_capacity(module.functions.len());
    for function in &module.functions {
        let checked = FunctionChecker::new(&symbols, function.result).check(function)?;
        functions.push(Function {
            name: function.name.value.clone(),
            exported: function.exported,
            signature: signature(&function.parameters, function.result),
            locals: checked.locals,
            body: checked.body,
        });
        calls.push(checked.calls);
    }
    reject_recursion(&functions, &calls)?;

    Ok(Module {
        imports,
        globals,
        functions,
    })
}

// =====================================
// Symbols
// =====================================

#[derive(Clone, Copy, Debug)]
pub(crate) enum Symbol {
    Constant { ty: ValueType, value: Constant },
    Global { id: GlobalId, ty: ValueType },
    Function,
}

#[derive(Clone, Debug)]
pub(crate) struct Callable {
    pub id: FuncId,
    pub signature: Signature,
}

/// Everything that is defined outside functions.
#[derive(Debug, Default)]
pub(crate) struct Symbols {
    names: HashMap<String, Symbol>,
    imports: HashMap<String, Callable>,
    functions: HashMap<String, Callable>,
}

impl Symbols {
    pub fn get(&self, name: &str) -> Option<Symbol> {
        self.names.get(name).copied()
    }

    pub fn import(&self, name: &str) -> Option<&Callable> {
        self.imports.get(name)
    }

    pub fn function(&self, name: &str) -> Option<&Callable> {
        self.functions.get(name)
    }

    /// The position of a function among those the module defines, without the imports.
    pub fn function_position(&self, id: FuncId) -> usize {
        usize::try_from(id.0).map_or(usize::MAX, |id| id.saturating_sub(self.imports.len()))
    }

    fn add(&mut self, name: &Name, symbol: Symbol) -> Result<(), IrError> {
        match self.names.insert(name.value.clone(), symbol) {
            None => Ok(()),
            Some(_) => Err(already_defined(name)),
        }
    }

    fn add_import(&mut self, name: &Name, signature: Signature) -> Result<(), IrError> {
        let id = FuncId(index(self.imports.len(), name.span)?);

        match self
            .imports
            .insert(name.value.clone(), Callable { id, signature })
        {
            None => Ok(()),
            Some(_) => Err(already_defined(name)),
        }
    }

    fn add_function(&mut self, name: &Name, signature: Signature) -> Result<(), IrError> {
        self.add(name, Symbol::Function)?;

        let position = self.imports.len().saturating_add(self.functions.len());
        let id = FuncId(index(position, name.span)?);
        self.functions
            .insert(name.value.clone(), Callable { id, signature });
        Ok(())
    }

    fn initial_value(&self, global: &ast::Global) -> Result<Constant, IrError> {
        let span = global.value.span;
        let name = match &global.value.value {
            OperandKind::Literal(value) => return literal(value, global.ty, span),
            OperandKind::Name(name) => name,
        };

        match self.get(name) {
            Some(Symbol::Constant { ty, value }) => {
                expect_type(global.ty, ty, span)?;
                Ok(value)
            }
            _ => Err(IrError::new(span, IrErrorKind::Undefined(name.clone()))),
        }
    }
}

// =====================================
// Helpers
// =====================================

pub(crate) fn already_defined(name: &Name) -> IrError {
    IrError::new(name.span, IrErrorKind::AlreadyDefined(name.value.clone()))
}

pub(crate) fn expect_type(
    expected: ValueType,
    found: ValueType,
    span: Span,
) -> Result<(), IrError> {
    if expected == found {
        Ok(())
    } else {
        Err(IrError::new(
            span,
            IrErrorKind::TypeMismatch { expected, found },
        ))
    }
}

/// WebAssembly numbers everything with 32 bits.
pub(crate) fn index(position: usize, span: Span) -> Result<u32, IrError> {
    u32::try_from(position).map_err(|_| IrError::new(span, IrErrorKind::TooManyItems))
}

pub(crate) fn literal(
    literal: &Literal,
    expected: ValueType,
    span: Span,
) -> Result<Constant, IrError> {
    let constant = match (literal, expected) {
        (Literal::Integer(text), ValueType::I32) => text.parse().ok().map(Constant::I32),
        (Literal::Integer(text), ValueType::I64) => text.parse().ok().map(Constant::I64),
        (Literal::Integer(text), ValueType::U32 | ValueType::Ptr) => text
            .parse::<u32>()
            .ok()
            .map(|value| Constant::I32(value.cast_signed())),
        (Literal::Integer(text), ValueType::U64) => text
            .parse::<u64>()
            .ok()
            .map(|value| Constant::I64(value.cast_signed())),

        // Parsing a number that is too large gives infinity, which has its own literal.
        (Literal::Float(text), ValueType::F32) => text
            .parse()
            .ok()
            .filter(|value: &f32| value.is_finite())
            .map(Constant::F32),
        (Literal::Float(text), ValueType::F64) => text
            .parse()
            .ok()
            .filter(|value: &f64| value.is_finite())
            .map(Constant::F64),

        (Literal::Nan, ValueType::F32) => Some(Constant::F32(f32::NAN)),
        (Literal::Nan, ValueType::F64) => Some(Constant::F64(f64::NAN)),
        (Literal::Infinity { negative }, ValueType::F32) => Some(Constant::F32(if *negative {
            f32::NEG_INFINITY
        } else {
            f32::INFINITY
        })),
        (Literal::Infinity { negative }, ValueType::F64) => Some(Constant::F64(if *negative {
            f64::NEG_INFINITY
        } else {
            f64::INFINITY
        })),
        (Literal::Bool(value), ValueType::Bool) => Some(Constant::I32(i32::from(*value))),
        _ => None,
    };

    constant.ok_or_else(|| {
        let kind = IrErrorKind::InvalidLiteral {
            literal: literal_text(literal),
            expected,
        };
        IrError::new(span, kind)
    })
}

fn literal_text(literal: &Literal) -> String {
    match literal {
        Literal::Integer(text) | Literal::Float(text) => text.clone(),
        Literal::Bool(value) => value.to_string(),
        Literal::Nan => "nan".to_owned(),
        Literal::Infinity { negative: false } => "inf".to_owned(),
        Literal::Infinity { negative: true } => "neg inf".to_owned(),
    }
}

fn signature(parameters: &[ast::Parameter], result: Option<ValueType>) -> Signature {
    Signature {
        parameters: parameters.iter().map(|parameter| parameter.ty).collect(),
        result,
    }
}

fn reject_vector(ty: ValueType, span: Span) -> Result<(), IrError> {
    if ty.is_vector() {
        Err(IrError::new(span, IrErrorKind::InvalidGlobalType(ty)))
    } else {
        Ok(())
    }
}

/// Every loop ends, so without recursion every function does too.
fn reject_recursion(functions: &[Function], calls: &[Vec<CallSite>]) -> Result<(), IrError> {
    #[derive(Clone, Copy, PartialEq)]
    enum Visit {
        New,
        Open,
        Done,
    }

    let mut visits = vec![Visit::New; functions.len()];

    for root in 0..functions.len() {
        // The functions being followed, each with its calls that are still to be visited.
        let mut path = vec![(root, calls.get(root).into_iter().flatten())];

        while let Some((function, remaining)) = path.last_mut() {
            let Some(visit) = visits.get_mut(*function) else {
                break;
            };
            if *visit == Visit::Done {
                path.pop();
                continue;
            }
            *visit = Visit::Open;

            let Some(call) = remaining.next() else {
                *visit = Visit::Done;
                path.pop();
                continue;
            };
            if visits.get(call.function) == Some(&Visit::Open) {
                let name = functions
                    .get(call.function)
                    .map(|function| function.name.clone())
                    .unwrap_or_default();
                return Err(IrError::new(call.span, IrErrorKind::Recursion(name)));
            }
            path.push((
                call.function,
                calls.get(call.function).into_iter().flatten(),
            ));
        }
    }

    Ok(())
}
