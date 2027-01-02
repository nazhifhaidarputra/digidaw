use karbeat_plugin_ir::{
    Assign, BinaryOp, CompareOp, Comparison, Condition, Constant, Expr, FuncId, Function, LocalId,
    Loop, LoopId, MemoryAccess, Place, Statement, TernaryOp, UnaryOp, Value, ValueType,
};
use wasm_encoder::{BlockType, Function as WasmFunction, InstructionSink, MemArg, MemArgTarget};

use crate::{CodegenError, scalar, vector, wasm_type};

pub(crate) fn compile_function(function: &Function) -> Result<WasmFunction, CodegenError> {
    let parameters = function.signature.parameters.len();
    let locals = function.locals.iter().skip(parameters).copied();
    let mut wasm = WasmFunction::new_with_locals_types(locals.map(wasm_type));

    let mut generator = FunctionGenerator {
        sink: wasm.instructions(),
        open_blocks: 0,
        loop_exits: Vec::new(),
    };
    generator.statements(&function.body)?;

    // Every path has already returned, but the validator needs to be told.
    if function.signature.result.is_some() {
        generator.sink.unreachable();
    }
    generator.sink.end();
    Ok(wasm)
}

pub(crate) struct FunctionGenerator<'a> {
    pub sink: InstructionSink<'a>,

    /// How many WebAssembly blocks are open. Branches count outward from the innermost one.
    open_blocks: u32,

    /// The loops being generated, each with the value of `open_blocks` inside its outer block.
    loop_exits: Vec<(LoopId, u32)>,
}

impl FunctionGenerator<'_> {
    // =====================================
    // Values
    // =====================================

    pub fn push(&mut self, value: Value) {
        match value {
            Value::Local(local) => self.sink.local_get(local.0),
            Value::Global(global) => self.sink.global_get(global.0),
            Value::Constant(Constant::I32(value)) => self.sink.i32_const(value),
            Value::Constant(Constant::I64(value)) => self.sink.i64_const(value),
            Value::Constant(Constant::F32(value)) => self.sink.f32_const(value.into()),
            Value::Constant(Constant::F64(value)) => self.sink.f64_const(value.into()),
        };
    }

    fn push_all(&mut self, values: &[Value]) {
        for value in values {
            self.push(*value);
        }
    }

    /// Pushes `base + index * size` and returns what is left as a constant offset.
    fn push_address(&mut self, base: Value, index: Value, element_log2: u32) -> u64 {
        self.push(base);

        // Constant indexes need no arithmetic while the program runs.
        if let Value::Constant(Constant::I32(index)) = index
            && let Ok(index) = u32::try_from(index)
            && let Some(offset) = u64::from(index).checked_shl(element_log2)
            && u32::try_from(offset).is_ok()
        {
            return offset;
        }

        self.push(index);
        if element_log2 > 0 {
            self.sink.i32_const(element_log2.cast_signed()).i32_shl();
        }
        self.sink.i32_add();
        0
    }

    fn push_access(&mut self, access: &MemoryAccess) -> MemArg {
        MemArg {
            offset: self.push_address(access.base, access.index, access.element_log2),
            align: access.align_log2,
            target: MemArgTarget::Memory(0),
            ordering: None,
        }
    }

    // =====================================
    // Statements
    // =====================================

    fn statements(&mut self, statements: &[Statement]) -> Result<(), CodegenError> {
        for statement in statements {
            self.statement(statement)?;
        }
        Ok(())
    }

    fn statement(&mut self, statement: &Statement) -> Result<(), CodegenError> {
        match statement {
            Statement::Assign(Assign { place, value }) => {
                self.expression(value);
                match place {
                    Place::Local(local) => self.sink.local_set(local.0),
                    Place::Global(global) => self.sink.global_set(global.0),
                };
            }
            Statement::Store { access, value } => {
                let argument = self.push_access(access);
                self.push(*value);
                self.store(access.ty, argument);
            }
            Statement::Copy {
                destination,
                source,
                count,
            } => {
                self.push_all(&[*destination, *source, *count]);
                self.sink.memory_copy(0, 0);
            }
            Statement::Zero { destination, count } => {
                self.push(*destination);
                self.sink.i32_const(0);
                self.push(*count);
                self.sink.memory_fill(0);
            }
            Statement::Call {
                function,
                arguments,
                discards_result,
            } => {
                self.call(*function, arguments);
                if *discards_result {
                    self.sink.drop();
                }
            }
            Statement::Return(value) => {
                if let Some(value) = value {
                    self.push(*value);
                }
                self.sink.return_();
            }
            Statement::If {
                condition,
                then,
                otherwise,
            } => {
                self.condition(condition);
                self.sink.if_(BlockType::Empty);
                self.open()?;
                self.statements(then)?;
                if !otherwise.is_empty() {
                    self.sink.else_();
                    self.statements(otherwise)?;
                }
                self.close();
            }
            Statement::Loop(counted) => self.counted_loop(counted)?,
            Statement::Break { condition, target } => {
                let depth = self
                    .loop_exits
                    .iter()
                    .find(|(id, _)| id == target)
                    .map_or(0, |(_, blocks)| self.open_blocks.saturating_sub(*blocks));

                if let Some(condition) = condition {
                    self.condition(condition);
                    self.sink.br_if(depth);
                } else {
                    self.sink.br(depth);
                }
            }
            Statement::Trap => {
                self.sink.unreachable();
            }
        }
        Ok(())
    }

    fn open(&mut self) -> Result<(), CodegenError> {
        self.open_blocks = self
            .open_blocks
            .checked_add(1)
            .ok_or(CodegenError::TooLarge)?;
        Ok(())
    }

    fn close(&mut self) {
        self.sink.end();
        self.open_blocks = self.open_blocks.saturating_sub(1);
    }

    /// The jump back is the only backward branch in the whole module. It is taken only while
    /// the distance to `end` is larger than the step, so the counter always moves closer and
    /// never wraps around.
    fn counted_loop(&mut self, counted: &Loop) -> Result<(), CodegenError> {
        let LocalId(counter) = counted.counter;
        let LocalId(end) = counted.end_local;

        self.push(counted.start);
        self.sink.local_set(counter);
        self.push(counted.end);
        self.sink.local_set(end);

        self.sink.block(BlockType::Empty);
        self.open()?;
        self.loop_exits.push((counted.id, self.open_blocks));

        self.sink.local_get(counter).local_get(end);
        scalar::compare(
            &mut self.sink,
            CompareOp::GreaterOrEqual,
            counted.counter_type,
        );
        self.sink.br_if(0);

        self.sink.loop_(BlockType::Empty);
        self.open()?;
        self.statements(&counted.body)?;

        self.sink
            .local_get(end)
            .local_get(counter)
            .i32_sub()
            .i32_const(counted.step)
            .i32_gt_u();
        self.sink
            .local_get(counter)
            .i32_const(counted.step)
            .i32_add()
            .local_set(counter);
        self.sink.br_if(0);

        self.close();
        self.loop_exits.pop();
        self.close();
        Ok(())
    }

    fn call(&mut self, function: FuncId, arguments: &[Value]) {
        self.push_all(arguments);
        self.sink.call(function.0);
    }

    fn condition(&mut self, condition: &Condition) {
        match condition {
            Condition::Value(value) => self.push(*value),
            Condition::Compare(comparison) => self.comparison(comparison),
        }
    }

    fn comparison(&mut self, comparison: &Comparison) {
        self.push(comparison.left);
        self.push(comparison.right);

        if comparison.ty.is_vector() {
            vector::compare(&mut self.sink, comparison.op, comparison.ty);
        } else {
            scalar::compare(&mut self.sink, comparison.op, comparison.ty);
        }
    }

    // =====================================
    // Expressions
    // =====================================

    /// Leaves the value of `expr` on the stack.
    fn expression(&mut self, expr: &Expr) {
        match expr {
            Expr::Value(value) => self.push(*value),
            Expr::Unary { op, ty, value } => self.unary(*op, *ty, *value),
            Expr::Binary {
                op,
                ty,
                left,
                right,
            } => self.binary(*op, *ty, *left, *right),
            Expr::Ternary { op, ty, values } => self.ternary(*op, *ty, *values),
            Expr::Compare(comparison) => self.comparison(comparison),
            Expr::Select {
                ty,
                condition,
                when_true,
                when_false,
            } => {
                self.push_all(&[*when_true, *when_false, *condition]);
                if ty.is_vector() {
                    self.sink.v128_bitselect();
                } else {
                    self.sink.select();
                }
            }
            Expr::Cast { from, to, value } => {
                self.push(*value);
                scalar::cast(&mut self.sink, *from, *to);
            }
            Expr::Bitcast { from, to, value } => {
                self.push(*value);
                scalar::bitcast(&mut self.sink, *from, *to);
            }
            Expr::Load(access) => {
                let argument = self.push_access(access);
                self.load(access.ty, argument);
            }
            Expr::Addr {
                element_log2,
                base,
                index,
            } => {
                let offset = self.push_address(*base, *index, *element_log2);
                if let Ok(offset) = u32::try_from(offset)
                    && offset > 0
                {
                    self.sink.i32_const(offset.cast_signed()).i32_add();
                }
            }
            Expr::ZeroVector => {
                self.sink.v128_const(0);
            }
            Expr::Splat { ty, value } => {
                self.push(*value);
                vector::splat(&mut self.sink, *ty);
            }
            Expr::Extract { ty, vector, lane } => {
                self.push(*vector);
                vector::extract_lane(&mut self.sink, *ty, *lane);
            }
            Expr::Replace {
                ty,
                vector,
                lane,
                value,
            } => {
                self.push_all(&[*vector, *value]);
                vector::replace_lane(&mut self.sink, *ty, *lane);
            }
            Expr::Call {
                function,
                arguments,
            } => self.call(*function, arguments),
        }
    }

    fn unary(&mut self, op: UnaryOp, ty: ValueType, value: Value) {
        if ty.is_vector() {
            self.push(value);
            vector::unary(&mut self.sink, op, ty);
        } else if ty.is_float() {
            self.push(value);
            scalar::float_unary(&mut self.sink, op, ty);
        } else {
            scalar::integer_unary(self, op, ty, value);
        }
    }

    fn binary(&mut self, op: BinaryOp, ty: ValueType, left: Value, right: Value) {
        if matches!(op, BinaryOp::Min | BinaryOp::Max) && ty.is_integer() {
            let keep_left = match op {
                BinaryOp::Min => CompareOp::Less,
                _ => CompareOp::Greater,
            };
            scalar::integer_choice(self, keep_left, ty, left, right);
            return;
        }
        if op == BinaryOp::CopySign && ty.is_vector() {
            vector::copy_sign(self, ty, left, right);
            return;
        }

        self.push(left);
        self.push(right);
        if ty.is_vector() {
            vector::binary(&mut self.sink, op, ty);
        } else {
            scalar::binary(&mut self.sink, op, ty);
        }
    }

    fn ternary(&mut self, op: TernaryOp, ty: ValueType, [a, b, c]: [Value; 3]) {
        let steps = match op {
            TernaryOp::Fma => [BinaryOp::Mul, BinaryOp::Add],
            TernaryOp::Clamp if ty.is_integer() => {
                scalar::integer_clamp(self, ty, a, b, c);
                return;
            }
            TernaryOp::Clamp => [BinaryOp::Max, BinaryOp::Min],
        };

        self.push(a);
        for (step, operand) in steps.into_iter().zip([b, c]) {
            self.push(operand);
            if ty.is_vector() {
                vector::binary(&mut self.sink, step, ty);
            } else {
                scalar::binary(&mut self.sink, step, ty);
            }
        }
    }

    // =====================================
    // Memory
    // =====================================

    fn load(&mut self, ty: ValueType, argument: MemArg) {
        match ty {
            ValueType::I64 | ValueType::U64 => self.sink.i64_load(argument),
            ValueType::F32 => self.sink.f32_load(argument),
            ValueType::F64 => self.sink.f64_load(argument),
            _ if ty.is_vector() => self.sink.v128_load(argument),
            _ => self.sink.i32_load(argument),
        };
    }

    fn store(&mut self, ty: ValueType, argument: MemArg) {
        match ty {
            ValueType::I64 | ValueType::U64 => self.sink.i64_store(argument),
            ValueType::F32 => self.sink.f32_store(argument),
            ValueType::F64 => self.sink.f64_store(argument),
            _ if ty.is_vector() => self.sink.v128_store(argument),
            _ => self.sink.i32_store(argument),
        };
    }
}
