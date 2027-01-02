use std::collections::HashMap;

use crate::{
    ast::{self, Callee, Name, Operand, OperandKind, Spanned, StatementKind},
    checker::{Symbol, Symbols, already_defined, expect_type, index, literal},
    error::{IrError, IrErrorKind, Span},
    module::{
        Assign, Comparison, Condition, Constant, Expr, FuncId, LocalId, Loop, LoopId, MemoryAccess,
        Place, Statement, Value,
    },
    ops::{BinaryOp, CompareOp, MathOp, TernaryOp, UnaryOp},
    types::ValueType,
};

/// A call to another function of the same module, by its position in the module.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CallSite {
    pub function: usize,
    pub span: Span,
}

pub(crate) struct CheckedBody {
    pub locals: Vec<ValueType>,
    pub body: Vec<Statement>,
    pub calls: Vec<CallSite>,
}

#[derive(Clone, Copy, Debug)]
struct Variable {
    local: LocalId,
    ty: ValueType,
    is_counter: bool,
}

/// A checked list of statements, and whether its end can never be reached.
struct Block {
    statements: Vec<Statement>,
    ends_early: bool,
}

struct CheckedCall {
    function: FuncId,
    arguments: Vec<Value>,
    result: Option<ValueType>,
}

pub(crate) struct FunctionChecker<'a> {
    symbols: &'a Symbols,
    result: Option<ValueType>,
    locals: Vec<ValueType>,

    /// One map per open block. A variable exists until the block that defined it ends, so it
    /// can never be read before it has a value.
    scopes: Vec<HashMap<String, Variable>>,

    /// The loops around the current statement, innermost last.
    loops: Vec<(String, LoopId)>,
    loop_count: usize,
    calls: Vec<CallSite>,
}

impl<'a> FunctionChecker<'a> {
    pub fn new(symbols: &'a Symbols, result: Option<ValueType>) -> Self {
        Self {
            symbols,
            result,
            locals: Vec::new(),
            scopes: Vec::new(),
            loops: Vec::new(),
            loop_count: 0,
            calls: Vec::new(),
        }
    }

    pub fn check(mut self, function: &ast::Function) -> Result<CheckedBody, IrError> {
        self.scopes.push(HashMap::new());
        for parameter in &function.parameters {
            self.define(&parameter.name, parameter.ty, false)?;
        }

        let body = self.block(&function.body)?;
        if self.result.is_some() && !body.ends_early {
            return Err(IrError::new(
                function.name.span,
                IrErrorKind::MissingReturn(function.name.value.clone()),
            ));
        }

        Ok(CheckedBody {
            locals: self.locals,
            body: body.statements,
            calls: self.calls,
        })
    }

    // =====================================
    // Variables
    // =====================================

    fn add_local(&mut self, ty: ValueType, span: Span) -> Result<LocalId, IrError> {
        let local = LocalId(index(self.locals.len(), span)?);
        self.locals.push(ty);
        Ok(local)
    }

    fn define(&mut self, name: &Name, ty: ValueType, is_counter: bool) -> Result<LocalId, IrError> {
        if self.variable(&name.value).is_some() || self.symbols.get(&name.value).is_some() {
            return Err(already_defined(name));
        }

        let local = self.add_local(ty, name.span)?;
        if let Some(scope) = self.scopes.last_mut() {
            let variable = Variable {
                local,
                ty,
                is_counter,
            };
            scope.insert(name.value.clone(), variable);
        }
        Ok(local)
    }

    fn variable(&self, name: &str) -> Option<Variable> {
        self.scopes
            .iter()
            .rev()
            .find_map(|scope| scope.get(name))
            .copied()
    }

    fn named_value(&self, name: &str, span: Span) -> Result<(Value, ValueType), IrError> {
        if let Some(variable) = self.variable(name) {
            return Ok((Value::Local(variable.local), variable.ty));
        }

        match self.symbols.get(name) {
            Some(Symbol::Constant { ty, value }) => Ok((Value::Constant(value), ty)),
            Some(Symbol::Global { id, ty }) => Ok((Value::Global(id), ty)),
            Some(Symbol::Function) => Err(IrError::new(
                span,
                IrErrorKind::NotAVariable(name.to_owned()),
            )),
            None => Err(IrError::new(span, IrErrorKind::Undefined(name.to_owned()))),
        }
    }

    // =====================================
    // Operands
    // =====================================

    /// The operand's type, or `None` for a literal, whose type depends on where it is used.
    fn type_of(&self, operand: &Operand) -> Result<Option<ValueType>, IrError> {
        match &operand.value {
            OperandKind::Name(name) => self.named_value(name, operand.span).map(|(_, ty)| Some(ty)),
            OperandKind::Literal(_) => Ok(None),
        }
    }

    /// The type of the first operand that has one of its own.
    fn common_type(&self, operands: &[Operand]) -> Result<Option<ValueType>, IrError> {
        for operand in operands {
            if let Some(ty) = self.type_of(operand)? {
                return Ok(Some(ty));
            }
        }
        Ok(None)
    }

    fn operand(&self, operand: &Operand, expected: ValueType) -> Result<Value, IrError> {
        match &operand.value {
            OperandKind::Literal(value) => {
                literal(value, expected, operand.span).map(Value::Constant)
            }
            OperandKind::Name(name) => {
                let (value, found) = self.named_value(name, operand.span)?;
                expect_type(expected, found, operand.span)?;
                Ok(value)
            }
        }
    }

    /// An operand that must be a name, because a literal would have no type here.
    fn typed_operand(&self, operand: &Operand) -> Result<(Value, ValueType), IrError> {
        let ty = self
            .type_of(operand)?
            .ok_or_else(|| IrError::new(operand.span, IrErrorKind::OperandTypeNeeded))?;
        Ok((self.operand(operand, ty)?, ty))
    }

    /// An index or a number of bytes: `i32` or `u32`.
    fn count(&self, operand: &Operand) -> Result<Value, IrError> {
        let ty = match self.type_of(operand)? {
            Some(ValueType::U32) => ValueType::U32,
            _ => ValueType::I32,
        };
        self.operand(operand, ty)
    }

    fn memory_access(
        &self,
        op: &'static str,
        vector: bool,
        ty: ValueType,
        address: &ast::Address,
        align: Option<&Spanned<String>>,
        span: Span,
    ) -> Result<MemoryAccess, IrError> {
        let invalid = || IrError::new(span, IrErrorKind::InvalidOperand { op, ty });
        if ty.is_vector() != vector {
            return Err(invalid());
        }
        let size_log2 = ty.size_log2().ok_or_else(invalid)?;
        let element_log2 = ty
            .lane_type()
            .unwrap_or(ty)
            .size_log2()
            .ok_or_else(invalid)?;

        Ok(MemoryAccess {
            ty,
            element_log2,
            align_log2: match align {
                Some(align) => alignment_log2(align, size_log2)?,
                None => element_log2,
            },
            base: self.operand(&address.base, ValueType::Ptr)?,
            index: self.count(&address.index)?,
        })
    }

    // =====================================
    // Statements
    // =====================================

    fn block(&mut self, statements: &[ast::Statement]) -> Result<Block, IrError> {
        self.scopes.push(HashMap::new());
        let mut block = Block {
            statements: Vec::with_capacity(statements.len()),
            ends_early: false,
        };

        for statement in statements {
            if block.ends_early {
                return Err(IrError::new(statement.span, IrErrorKind::Unreachable));
            }
            self.statement(statement, &mut block)?;
        }

        self.scopes.pop();
        Ok(block)
    }

    fn statement(&mut self, statement: &ast::Statement, block: &mut Block) -> Result<(), IrError> {
        let span = statement.span;
        let checked = match &statement.value {
            StatementKind::Nop => return Ok(()),
            StatementKind::Assign { name, ty, value } => {
                Statement::Assign(self.assignment(name, *ty, value)?)
            }
            StatementKind::Store {
                vector,
                address,
                value,
                align,
            } => {
                let op = if *vector { "vstore" } else { "store" };
                let (stored, ty) = self.typed_operand(value)?;
                let access = self.memory_access(op, *vector, ty, address, align.as_ref(), span)?;
                Statement::Store {
                    access,
                    value: stored,
                }
            }
            StatementKind::Copy {
                destination,
                source,
                count,
            } => Statement::Copy {
                destination: self.operand(destination, ValueType::Ptr)?,
                source: self.operand(source, ValueType::Ptr)?,
                count: self.count(count)?,
            },
            StatementKind::Zero { destination, count } => Statement::Zero {
                destination: self.operand(destination, ValueType::Ptr)?,
                count: self.count(count)?,
            },
            StatementKind::Call(call) => {
                let call = self.call(call)?;
                Statement::Call {
                    function: call.function,
                    arguments: call.arguments,
                    discards_result: call.result.is_some(),
                }
            }
            StatementKind::Return(value) => {
                block.ends_early = true;
                Statement::Return(self.returned_value(value.as_ref(), span)?)
            }
            StatementKind::If {
                condition,
                then,
                otherwise,
            } => {
                let condition = self.condition(condition)?;
                let then = self.block(then)?;
                let otherwise = self.block(otherwise)?;
                block.ends_early = then.ends_early && otherwise.ends_early;
                Statement::If {
                    condition,
                    then: then.statements,
                    otherwise: otherwise.statements,
                }
            }
            StatementKind::Loop(source) => Statement::Loop(self.counted_loop(source)?),
            StatementKind::Break { condition, label } => {
                block.ends_early = condition.is_none();
                Statement::Break {
                    condition: condition
                        .as_ref()
                        .map(|condition| self.condition(condition))
                        .transpose()?,
                    target: self.enclosing_loop(label)?,
                }
            }
            StatementKind::Trap => {
                block.ends_early = true;
                Statement::Trap
            }
        };

        block.statements.push(checked);
        Ok(())
    }

    fn assignment(
        &mut self,
        name: &Name,
        ty: Option<ValueType>,
        value: &ast::Expr,
    ) -> Result<Assign, IrError> {
        let fail = |kind: fn(String) -> IrErrorKind| {
            Err(IrError::new(name.span, kind(name.value.clone())))
        };

        let existing = match (self.variable(&name.value), self.symbols.get(&name.value)) {
            (Some(variable), _) if variable.is_counter => {
                return fail(IrErrorKind::AssignToCounter);
            }
            (Some(variable), _) => Some((Place::Local(variable.local), variable.ty)),
            (None, Some(Symbol::Global { id, ty })) => Some((Place::Global(id), ty)),
            (None, Some(Symbol::Constant { .. })) => return fail(IrErrorKind::AssignToConstant),
            (None, Some(Symbol::Function)) => return fail(IrErrorKind::NotAVariable),
            (None, None) => None,
        };
        if existing.is_some() && ty.is_some() {
            return Err(already_defined(name));
        }

        let expected = existing.map(|(_, ty)| ty).or(ty);
        let (checked, found) = self.expression(value, expected, name)?;
        expect_type(expected.unwrap_or(found), found, value.span)?;

        let place = match existing {
            Some((place, _)) => place,
            None => Place::Local(self.define(name, found, false)?),
        };
        Ok(Assign {
            place,
            value: checked,
        })
    }

    fn returned_value(
        &self,
        value: Option<&Operand>,
        span: Span,
    ) -> Result<Option<Value>, IrError> {
        match (self.result, value) {
            (None, None) => Ok(None),
            (Some(ty), Some(value)) => self.operand(value, ty).map(Some),
            (Some(ty), None) => Err(IrError::new(span, IrErrorKind::MissingReturnValue(ty))),
            (None, Some(value)) => {
                Err(IrError::new(value.span, IrErrorKind::UnexpectedReturnValue))
            }
        }
    }

    fn counted_loop(&mut self, source: &ast::Loop) -> Result<Loop, IrError> {
        if self
            .loops
            .iter()
            .any(|(label, _)| *label == source.label.value)
        {
            return Err(already_defined(&source.label));
        }

        // The range is read before the counter exists, so it cannot refer to the counter.
        let counter_type = self
            .common_type(&[source.start.clone(), source.end.clone()])?
            .unwrap_or(ValueType::I32);
        if !matches!(counter_type, ValueType::I32 | ValueType::U32) {
            return Err(IrError::new(
                source.start.span,
                IrErrorKind::InvalidCounterType(counter_type),
            ));
        }
        let start = self.operand(&source.start, counter_type)?;
        let end = self.operand(&source.end, counter_type)?;
        let step = self.step(source.step.as_ref(), counter_type)?;

        let id = LoopId(index(self.loop_count, source.label.span)?);
        self.loop_count = self.loop_count.saturating_add(1);

        self.scopes.push(HashMap::new());
        self.loops.push((source.label.value.clone(), id));
        let counter = self.define(&source.counter, counter_type, true)?;
        let end_local = self.add_local(counter_type, source.end.span)?;
        let body = self.block(&source.body)?;
        self.loops.pop();
        self.scopes.pop();

        Ok(Loop {
            id,
            counter_type,
            counter,
            end_local,
            start,
            end,
            step,
            body: body.statements,
        })
    }

    /// A step that is never zero or negative is what makes every loop end.
    fn step(&self, step: Option<&Operand>, counter_type: ValueType) -> Result<i32, IrError> {
        let Some(step) = step else {
            return Ok(1);
        };

        match self.operand(step, counter_type)? {
            Value::Constant(Constant::I32(step)) if step > 0 => Ok(step),
            _ => Err(IrError::new(step.span, IrErrorKind::InvalidStep)),
        }
    }

    fn enclosing_loop(&self, label: &Name) -> Result<LoopId, IrError> {
        self.loops
            .iter()
            .find(|(name, _)| *name == label.value)
            .map(|(_, id)| *id)
            .ok_or_else(|| IrError::new(label.span, IrErrorKind::UnknownLabel(label.value.clone())))
    }

    fn condition(&self, condition: &ast::Condition) -> Result<Condition, IrError> {
        match condition {
            ast::Condition::Value(value) => {
                self.operand(value, ValueType::Bool).map(Condition::Value)
            }
            ast::Condition::Compare(operation) => {
                let ty = self
                    .common_type(&operation.value.operands)?
                    .ok_or_else(|| IrError::new(operation.span, IrErrorKind::OperandTypeNeeded))?;
                let MathOp::Compare(op) = operation.value.op else {
                    return Err(IrError::new(operation.span, IrErrorKind::OperandTypeNeeded));
                };
                self.comparison(&operation.value, op, ty, operation.span)
                    .map(Condition::Compare)
            }
        }
    }

    // =====================================
    // Expressions
    // =====================================

    /// Checks the value assigned to `name`. `expected` is known when the variable has a type.
    fn expression(
        &mut self,
        expr: &ast::Expr,
        expected: Option<ValueType>,
        name: &Name,
    ) -> Result<(Expr, ValueType), IrError> {
        let span = expr.span;
        let type_needed = || IrError::new(name.span, IrErrorKind::TypeNeeded(name.value.clone()));

        match &expr.value {
            ast::ExprKind::Operand(operand) => {
                let ty = self
                    .type_of(operand)?
                    .or(expected)
                    .ok_or_else(type_needed)?;
                Ok((Expr::Value(self.operand(operand, ty)?), ty))
            }
            ast::ExprKind::Operation(operation) => {
                self.operation(operation, expected, span, type_needed)
            }
            ast::ExprKind::Select {
                vector,
                condition,
                when_true,
                when_false,
            } => {
                let ty = self
                    .common_type(&[when_true.clone(), when_false.clone()])?
                    .or(expected)
                    .ok_or_else(type_needed)?;
                let op = if *vector { "vselect" } else { "select" };
                let condition_type = match (vector, ty.mask_type()) {
                    (true, Some(mask)) => mask,
                    (false, None) if !ty.is_vector() => ValueType::Bool,
                    _ => {
                        return Err(IrError::new(span, IrErrorKind::InvalidOperand { op, ty }));
                    }
                };

                let select = Expr::Select {
                    ty,
                    condition: self.operand(condition, condition_type)?,
                    when_true: self.operand(when_true, ty)?,
                    when_false: self.operand(when_false, ty)?,
                };
                Ok((select, ty))
            }
            ast::ExprKind::Cast(operand) => {
                let to = expected.ok_or_else(type_needed)?;
                let (value, from) = self.typed_operand(operand)?;
                if !can_cast(from, to) {
                    let op = "cast";
                    let kind = IrErrorKind::InvalidConversion { op, from, to };
                    return Err(IrError::new(span, kind));
                }
                Ok((Expr::Cast { from, to, value }, to))
            }
            ast::ExprKind::Bitcast(operand) => {
                let to = expected.ok_or_else(type_needed)?;
                let (value, from) = self.typed_operand(operand)?;
                if from.size_log2().is_none() || from.size_log2() != to.size_log2() {
                    let op = "bitcast";
                    let kind = IrErrorKind::InvalidConversion { op, from, to };
                    return Err(IrError::new(span, kind));
                }
                Ok((Expr::Bitcast { from, to, value }, to))
            }
            ast::ExprKind::Load {
                vector,
                address,
                align,
            } => {
                let ty = expected.ok_or_else(type_needed)?;
                let op = if *vector { "vload" } else { "load" };
                let access = self.memory_access(op, *vector, ty, address, align.as_ref(), span)?;
                Ok((Expr::Load(access), ty))
            }
            ast::ExprKind::Addr { address, element } => {
                let (op, ty) = ("addr", *element);
                let element_log2 = ty
                    .size_log2()
                    .ok_or_else(|| IrError::new(span, IrErrorKind::InvalidOperand { op, ty }))?;
                let addr = Expr::Addr {
                    element_log2,
                    base: self.operand(&address.base, ValueType::Ptr)?,
                    index: self.count(&address.index)?,
                };
                Ok((addr, ValueType::Ptr))
            }
            ast::ExprKind::Zero => {
                let ty = expected.ok_or_else(type_needed)?;
                if !ty.is_vector() {
                    let op = "vzero";
                    return Err(IrError::new(span, IrErrorKind::InvalidOperand { op, ty }));
                }
                Ok((Expr::ZeroVector, ty))
            }
            ast::ExprKind::Splat(_)
            | ast::ExprKind::Extract { .. }
            | ast::ExprKind::Replace { .. } => self.lane_expression(expr, expected, type_needed),
            ast::ExprKind::Call(call) => {
                let checked = self.call(call)?;
                let ty = checked.result.ok_or_else(|| {
                    let callee = callee_name(&call.function);
                    IrError::new(callee.span, IrErrorKind::NoValue(callee.value.clone()))
                })?;
                let call = Expr::Call {
                    function: checked.function,
                    arguments: checked.arguments,
                };
                Ok((call, ty))
            }
        }
    }

    /// `vsplat`, `vextract`, and `vreplace`.
    fn lane_expression(
        &self,
        expr: &ast::Expr,
        expected: Option<ValueType>,
        type_needed: impl Fn() -> IrError,
    ) -> Result<(Expr, ValueType), IrError> {
        let span = expr.span;
        let invalid = |op, ty| move || IrError::new(span, IrErrorKind::InvalidOperand { op, ty });

        match &expr.value {
            ast::ExprKind::Splat(operand) => {
                let lane = match self.type_of(operand)? {
                    Some(ty) => ty,
                    None => {
                        let vector = expected.ok_or_else(type_needed)?;
                        vector.lane_type().ok_or_else(invalid("vsplat", vector))?
                    }
                };
                let ty = lane.vector_of().ok_or_else(invalid("vsplat", lane))?;
                let value = self.operand(operand, lane)?;
                Ok((Expr::Splat { ty, value }, ty))
            }
            ast::ExprKind::Extract { vector, lane } => {
                let (vector, ty) = self.typed_operand(vector)?;
                let element = ty.lane_type().ok_or_else(invalid("vextract", ty))?;
                let lane = lane_number(lane, ty)?;
                Ok((Expr::Extract { ty, vector, lane }, element))
            }
            ast::ExprKind::Replace {
                vector,
                lane,
                value,
            } => {
                let (vector, ty) = self.typed_operand(vector)?;
                let element = ty.lane_type().ok_or_else(invalid("vreplace", ty))?;
                let replace = Expr::Replace {
                    ty,
                    vector,
                    lane: lane_number(lane, ty)?,
                    value: self.operand(value, element)?,
                };
                Ok((replace, ty))
            }
            _ => Err(type_needed()),
        }
    }

    fn operation(
        &self,
        operation: &ast::Operation,
        expected: Option<ValueType>,
        span: Span,
        type_needed: impl Fn() -> IrError,
    ) -> Result<(Expr, ValueType), IrError> {
        let common = self.common_type(&operation.operands)?;

        // The result of a comparison says nothing about the type of its operands.
        if let MathOp::Compare(op) = operation.op {
            let ty = common.ok_or_else(|| IrError::new(span, IrErrorKind::OperandTypeNeeded))?;
            let comparison = self.comparison(operation, op, ty, span)?;
            return Ok((
                Expr::Compare(comparison),
                ty.mask_type().unwrap_or(ValueType::Bool),
            ));
        }

        let ty = common.or(expected).ok_or_else(type_needed)?;
        check_operation(operation, ty, span)?;

        let expr = match (operation.op, operation.operands.as_slice()) {
            (MathOp::Unary(op), [value]) => Expr::Unary {
                op,
                ty,
                value: self.operand(value, ty)?,
            },
            (MathOp::Binary(op), [left, right]) => Expr::Binary {
                op,
                ty,
                left: self.operand(left, ty)?,
                right: self.operand(right, ty)?,
            },
            (MathOp::Ternary(op), [first, second, third]) => Expr::Ternary {
                op,
                ty,
                values: [
                    self.operand(first, ty)?,
                    self.operand(second, ty)?,
                    self.operand(third, ty)?,
                ],
            },
            _ => return Err(argument_count(operation, span)),
        };
        Ok((expr, ty))
    }

    fn comparison(
        &self,
        operation: &ast::Operation,
        op: CompareOp,
        ty: ValueType,
        span: Span,
    ) -> Result<Comparison, IrError> {
        check_operation(operation, ty, span)?;

        let [left, right] = operation.operands.as_slice() else {
            return Err(argument_count(operation, span));
        };
        Ok(Comparison {
            op,
            ty,
            left: self.operand(left, ty)?,
            right: self.operand(right, ty)?,
        })
    }

    fn call(&mut self, call: &ast::Call) -> Result<CheckedCall, IrError> {
        let name = callee_name(&call.function);
        let callable = match &call.function {
            Callee::Host(name) => self.symbols.import(&name.value),
            Callee::Function(name) => self.symbols.function(&name.value),
        };
        let Some(callable) = callable else {
            return Err(IrError::new(
                name.span,
                IrErrorKind::Undefined(name.value.clone()),
            ));
        };

        let parameters = &callable.signature.parameters;
        if parameters.len() != call.arguments.len() {
            return Err(IrError::new(
                name.span,
                IrErrorKind::ArgumentCount {
                    name: name.value.clone(),
                    expected: parameters.len(),
                    found: call.arguments.len(),
                },
            ));
        }
        let arguments = call
            .arguments
            .iter()
            .zip(parameters)
            .map(|(argument, ty)| self.operand(argument, *ty))
            .collect::<Result<_, _>>()?;

        let checked = CheckedCall {
            function: callable.id,
            arguments,
            result: callable.signature.result,
        };
        if let Callee::Function(name) = &call.function {
            self.calls.push(CallSite {
                function: self.symbols.function_position(callable.id),
                span: name.span,
            });
        }
        Ok(checked)
    }
}

fn callee_name(callee: &Callee) -> &Name {
    match callee {
        Callee::Host(name) | Callee::Function(name) => name,
    }
}

fn argument_count(operation: &ast::Operation, span: Span) -> IrError {
    let expected = match operation.op {
        MathOp::Unary(_) => 1,
        MathOp::Binary(_) | MathOp::Compare(_) => 2,
        MathOp::Ternary(_) => 3,
    };
    IrError::new(
        span,
        IrErrorKind::ArgumentCount {
            name: operation.keyword.as_str().to_owned(),
            expected,
            found: operation.operands.len(),
        },
    )
}

fn check_operation(operation: &ast::Operation, ty: ValueType, span: Span) -> Result<(), IrError> {
    if operation.vector == ty.is_vector() && accepts(operation.op, ty) {
        return Ok(());
    }

    let op = operation.keyword.as_str();
    Err(IrError::new(span, IrErrorKind::InvalidOperand { op, ty }))
}

fn accepts(op: MathOp, ty: ValueType) -> bool {
    let float = ty.is_float() || ty.is_float_vector();
    let bits = ty.is_integer() || ty == ValueType::Bool || ty.is_mask();

    match op {
        MathOp::Unary(UnaryOp::Neg | UnaryOp::Abs) => float || ty.is_signed_integer(),
        MathOp::Unary(UnaryOp::Not) => bits,
        MathOp::Unary(_) => float,

        MathOp::Binary(BinaryOp::And | BinaryOp::Or | BinaryOp::Xor) => bits,
        MathOp::Binary(BinaryOp::CopySign) => float,
        // WebAssembly has no remainder for floating-point numbers.
        MathOp::Binary(
            BinaryOp::Rem
            | BinaryOp::Shl
            | BinaryOp::Shr
            | BinaryOp::RotateLeft
            | BinaryOp::RotateRight,
        ) => ty.is_integer(),
        MathOp::Binary(_) => float || ty.is_integer(),

        MathOp::Ternary(TernaryOp::Fma) => float,
        MathOp::Ternary(TernaryOp::Clamp) => float || ty.is_integer(),

        MathOp::Compare(CompareOp::Equal | CompareOp::NotEqual) => !ty.is_mask(),
        MathOp::Compare(_) => float || ty.is_integer() || ty == ValueType::Ptr,
    }
}

fn can_cast(from: ValueType, to: ValueType) -> bool {
    let number = |ty: ValueType| ty.is_integer() || ty.is_float();

    match (from, to) {
        (ValueType::Bool, _) => to.is_integer(),
        (ValueType::Ptr, _) => to.is_integer(),
        (_, ValueType::Ptr) => from.is_integer(),
        _ => number(from) && number(to),
    }
}

/// WebAssembly does not allow a larger alignment than the size of the value.
fn alignment_log2(align: &Spanned<String>, size_log2: u32) -> Result<u32, IrError> {
    align
        .value
        .parse::<u32>()
        .ok()
        .filter(|bytes| bytes.is_power_of_two())
        .map(u32::trailing_zeros)
        .filter(|log2| *log2 <= size_log2)
        .ok_or_else(|| {
            let largest = 1_u32.checked_shl(size_log2).unwrap_or(1);
            IrError::new(align.span, IrErrorKind::InvalidAlignment(largest))
        })
}

fn lane_number(lane: &Spanned<String>, ty: ValueType) -> Result<u8, IrError> {
    let lanes = ty.lanes();
    lane.value
        .parse()
        .ok()
        .filter(|number| *number < lanes)
        .ok_or_else(|| {
            let kind = IrErrorKind::InvalidLane {
                ty,
                lanes,
                lane: lane.value.clone(),
            };
            IrError::new(lane.span, kind)
        })
}
