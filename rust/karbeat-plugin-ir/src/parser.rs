use crate::{
    ast::{
        Address, Call, Callee, Condition, Constant, Expr, ExprKind, Function, Global, Import,
        Literal, Loop, Module, Name, Operand, OperandKind, Operation, Parameter, Spanned,
        Statement, StatementKind,
    },
    error::{IrError, IrErrorKind, Span},
    keyword::Keyword,
    lexer::{Token, tokenize},
    ops::MathOp,
    types::ValueType,
};

/// Packages come from strangers, so nesting is limited before it can exhaust the stack.
const MAX_NESTING: usize = 64;

/// Parses Digidaw IR without resolving names or checking types.
pub fn parse(source: &str) -> Result<Module, IrError> {
    Parser {
        tokens: tokenize(source)?,
        position: 0,
        nesting: 0,
    }
    .module()
}

struct Parser {
    /// Never empty: the last token is [`Token::End`].
    tokens: Vec<(Token, Span)>,
    position: usize,
    nesting: usize,
}

impl Parser {
    // =====================================
    // Tokens
    // =====================================

    fn token_at(&self, position: usize) -> (&Token, Span) {
        self.tokens
            .get(position)
            .or_else(|| self.tokens.last())
            .map_or(
                (&Token::End, Span { line: 1, column: 1 }),
                |(token, span)| (token, *span),
            )
    }

    fn peek(&self) -> &Token {
        self.token_at(self.position).0
    }

    fn peek_second(&self) -> &Token {
        self.token_at(self.position.saturating_add(1)).0
    }

    fn span(&self) -> Span {
        self.token_at(self.position).1
    }

    fn skip(&mut self) {
        self.position = self.position.saturating_add(1);
    }

    fn accept(&mut self, token: &Token) -> bool {
        let found = self.peek() == token;
        if found {
            self.skip();
        }
        found
    }

    fn accept_keyword(&mut self, keyword: Keyword) -> bool {
        self.accept(&Token::Keyword(keyword))
    }

    fn expect(&mut self, token: &Token) -> Result<(), IrError> {
        if self.accept(token) {
            Ok(())
        } else {
            Err(self.unexpected(&token.to_string()))
        }
    }

    fn expect_keyword(&mut self, keyword: Keyword) -> Result<(), IrError> {
        self.expect(&Token::Keyword(keyword))
    }

    /// The error for the current token. A keyword that is only missing from the compiler says so.
    fn unexpected(&self, expected: &str) -> IrError {
        let kind = match self.peek() {
            Token::Keyword(keyword) if is_unsupported(*keyword) => {
                IrErrorKind::NotSupportedYet(keyword.as_str())
            }
            found => IrErrorKind::Expected {
                expected: expected.to_owned(),
                found: found.to_string(),
            },
        };
        IrError::new(self.span(), kind)
    }

    fn name(&mut self, expected: &str) -> Result<Name, IrError> {
        let span = self.span();
        let Token::Name(text) = self.peek() else {
            return Err(self.unexpected(expected));
        };

        let value = text.clone();
        self.skip();
        Ok(Name { value, span })
    }

    fn integer(&mut self, expected: &str) -> Result<Spanned<String>, IrError> {
        let span = self.span();
        let Token::Integer(text) = self.peek() else {
            return Err(self.unexpected(expected));
        };

        let value = text.clone();
        self.skip();
        Ok(Spanned { value, span })
    }

    fn value_type(&mut self) -> Result<ValueType, IrError> {
        let ty = match self.peek() {
            Token::Keyword(keyword) => ValueType::from_keyword(*keyword),
            _ => None,
        };

        let ty = ty.ok_or_else(|| self.unexpected("a type"))?;
        self.skip();
        Ok(ty)
    }

    // =====================================
    // Module
    // =====================================

    fn module(mut self) -> Result<Module, IrError> {
        let mut module = Module::default();

        loop {
            match self.peek() {
                Token::End => return Ok(module),
                Token::Keyword(Keyword::Import) => module.imports.push(self.import()?),
                Token::Keyword(Keyword::Const) => module.constants.push(self.constant()?),
                _ => {
                    let exported = self.accept_keyword(Keyword::Export);

                    match self.peek() {
                        Token::Keyword(Keyword::Global) => {
                            module.globals.push(self.global(exported)?);
                        }
                        Token::Keyword(Keyword::Fn) => {
                            module.functions.push(self.function(exported)?);
                        }
                        _ if exported => return Err(self.unexpected("`fn` or `global`")),
                        _ => {
                            return Err(
                                self.unexpected("`import`, `export`, `fn`, `global`, or `const`")
                            );
                        }
                    }
                }
            }
        }
    }

    fn import(&mut self) -> Result<Import, IrError> {
        self.expect_keyword(Keyword::Import)?;
        if matches!(self.peek(), Token::Name(_)) {
            return Err(IrError::new(self.span(), IrErrorKind::ImportOutsideDaw));
        }

        self.expect_keyword(Keyword::Daw)?;
        self.expect(&Token::Dot)?;
        let name = self.name("a function name")?;
        let (parameters, result) = self.signature()?;
        self.expect(&Token::NewLine)?;

        Ok(Import {
            name,
            parameters,
            result,
        })
    }

    fn constant(&mut self) -> Result<Constant, IrError> {
        self.expect_keyword(Keyword::Const)?;
        let name = self.name("a constant name")?;
        self.expect(&Token::Colon)?;
        let ty = self.value_type()?;
        self.expect(&Token::Equals)?;

        let span = self.span();
        let Some(value) = self.literal() else {
            return Err(self.unexpected("a number, `true`, `false`, `nan`, or `inf`"));
        };
        self.expect(&Token::NewLine)?;

        Ok(Constant {
            name,
            ty,
            value: Spanned { value, span },
        })
    }

    fn global(&mut self, exported: bool) -> Result<Global, IrError> {
        self.expect_keyword(Keyword::Global)?;
        let name = self.name("a variable name")?;
        self.expect(&Token::Colon)?;
        let ty = self.value_type()?;
        self.expect(&Token::Equals)?;
        let value = self.operand()?;
        self.expect(&Token::NewLine)?;

        Ok(Global {
            name,
            exported,
            ty,
            value,
        })
    }

    fn function(&mut self, exported: bool) -> Result<Function, IrError> {
        self.expect_keyword(Keyword::Fn)?;
        let name = self.name("a function name")?;
        let (parameters, result) = self.signature()?;
        self.expect(&Token::Colon)?;
        self.expect(&Token::NewLine)?;

        let body = self.block()?;
        self.expect_keyword(Keyword::EndFn)?;
        self.expect(&Token::NewLine)?;

        Ok(Function {
            name,
            exported,
            parameters,
            result,
            body,
        })
    }

    /// `(a: f32, b: ptr) -> f32`
    fn signature(&mut self) -> Result<(Vec<Parameter>, Option<ValueType>), IrError> {
        let parameters = self.list(|parser| {
            let name = parser.name("a parameter name")?;
            parser.expect(&Token::Colon)?;
            let ty = parser.value_type()?;
            Ok(Parameter { name, ty })
        })?;

        self.expect(&Token::Arrow)?;
        let result = if self.accept_keyword(Keyword::Void) {
            None
        } else {
            Some(self.value_type()?)
        };

        Ok((parameters, result))
    }

    /// Items in parentheses, separated by commas.
    fn list<T>(
        &mut self,
        mut item: impl FnMut(&mut Self) -> Result<T, IrError>,
    ) -> Result<Vec<T>, IrError> {
        self.expect(&Token::OpenParen)?;
        let mut items = Vec::new();

        if !self.accept(&Token::CloseParen) {
            loop {
                items.push(item(self)?);

                if !self.accept(&Token::Comma) {
                    self.expect(&Token::CloseParen)?;
                    break;
                }
            }
        }

        Ok(items)
    }

    // =====================================
    // Statements
    // =====================================

    /// Reads statements up to the keyword that ends the block, without taking that keyword.
    fn block(&mut self) -> Result<Vec<Statement>, IrError> {
        if self.nesting >= MAX_NESTING {
            return Err(IrError::new(
                self.span(),
                IrErrorKind::NestedTooDeep(MAX_NESTING),
            ));
        }
        self.nesting = self.nesting.saturating_add(1);

        let mut statements = Vec::new();
        while !matches!(
            self.peek(),
            Token::End
                | Token::Keyword(
                    Keyword::EndFn | Keyword::EndIf | Keyword::EndLoop | Keyword::Else
                )
        ) {
            let span = self.span();
            let value = self.statement()?;
            self.expect(&Token::NewLine)?;
            statements.push(Statement { value, span });
        }

        self.nesting = self.nesting.saturating_sub(1);
        Ok(statements)
    }

    fn statement(&mut self) -> Result<StatementKind, IrError> {
        let keyword = match self.peek() {
            Token::Name(_) => return self.assignment(),
            Token::Keyword(keyword) => *keyword,
            _ => return Err(self.unexpected("a statement")),
        };

        match keyword {
            Keyword::Store | Keyword::Vstore => {
                self.skip();
                let address = self.address()?;
                self.expect(&Token::Comma)?;
                let value = self.operand()?;
                let align = self.alignment()?;

                Ok(StatementKind::Store {
                    vector: keyword == Keyword::Vstore,
                    address,
                    value,
                    align,
                })
            }
            Keyword::Copy => {
                self.skip();
                let [destination, source, count] = self.operands()?;
                Ok(StatementKind::Copy {
                    destination,
                    source,
                    count,
                })
            }
            Keyword::Zero => {
                self.skip();
                let [destination, count] = self.operands()?;
                Ok(StatementKind::Zero { destination, count })
            }
            Keyword::Call => Ok(StatementKind::Call(self.call()?)),
            Keyword::Ret => {
                self.skip();
                let value = if *self.peek() == Token::NewLine {
                    None
                } else {
                    Some(self.operand()?)
                };
                Ok(StatementKind::Return(value))
            }
            Keyword::If => self.if_block(),
            Keyword::Loop => self.loop_block(),
            Keyword::Br => {
                self.skip();
                let label = self.name("a loop label")?;
                Ok(StatementKind::Break {
                    condition: None,
                    label,
                })
            }
            Keyword::BrIf => {
                self.skip();
                let condition = self.condition()?;
                self.expect(&Token::Comma)?;
                let label = self.name("a loop label")?;
                Ok(StatementKind::Break {
                    condition: Some(condition),
                    label,
                })
            }
            Keyword::Nop => {
                self.skip();
                Ok(StatementKind::Nop)
            }
            Keyword::Trap => {
                self.skip();
                Ok(StatementKind::Trap)
            }
            _ => Err(self.unexpected("a statement")),
        }
    }

    fn assignment(&mut self) -> Result<StatementKind, IrError> {
        let name = self.name("a variable name")?;
        let ty = if self.accept(&Token::Colon) {
            Some(self.value_type()?)
        } else {
            None
        };

        self.expect(&Token::Equals)?;
        let value = self.expression()?;
        Ok(StatementKind::Assign { name, ty, value })
    }

    fn if_block(&mut self) -> Result<StatementKind, IrError> {
        self.expect_keyword(Keyword::If)?;
        let condition = self.condition()?;
        self.expect(&Token::Colon)?;
        self.expect(&Token::NewLine)?;
        let then = self.block()?;

        let otherwise = if self.accept_keyword(Keyword::Else) {
            self.expect(&Token::Colon)?;
            self.expect(&Token::NewLine)?;
            self.block()?
        } else {
            Vec::new()
        };
        self.expect_keyword(Keyword::EndIf)?;

        Ok(StatementKind::If {
            condition,
            then,
            otherwise,
        })
    }

    /// `loop label: i in 0..n step 4:`
    fn loop_block(&mut self) -> Result<StatementKind, IrError> {
        self.expect_keyword(Keyword::Loop)?;
        let label = self.name("a loop label")?;
        self.expect(&Token::Colon)?;
        let counter = self.name("a counter and its range, as in `i in 0..n`")?;
        self.expect_keyword(Keyword::In)?;
        let start = self.operand()?;
        self.expect(&Token::Range)?;
        let end = self.operand()?;

        let step = if self.accept_keyword(Keyword::Step) {
            Some(self.operand()?)
        } else {
            None
        };
        self.expect(&Token::Colon)?;
        self.expect(&Token::NewLine)?;

        let body = self.block()?;
        self.expect_keyword(Keyword::EndLoop)?;

        Ok(StatementKind::Loop(Loop {
            label,
            counter,
            start,
            end,
            step,
            body,
        }))
    }

    // =====================================
    // Expressions
    // =====================================

    fn expression(&mut self) -> Result<Expr, IrError> {
        let span = self.span();
        let value = self.expression_kind()?;
        Ok(Expr { value, span })
    }

    fn expression_kind(&mut self) -> Result<ExprKind, IrError> {
        let keyword = match self.peek() {
            Token::Keyword(keyword) => *keyword,
            _ => return self.operand().map(ExprKind::Operand),
        };

        if MathOp::from_keyword(keyword).is_some() {
            return self
                .operation()
                .map(|operation| ExprKind::Operation(operation.value));
        }

        match keyword {
            Keyword::Select | Keyword::Vselect => {
                self.skip();
                let [condition, when_true, when_false] = self.operands()?;
                Ok(ExprKind::Select {
                    vector: keyword == Keyword::Vselect,
                    condition,
                    when_true,
                    when_false,
                })
            }
            Keyword::Cast => {
                self.skip();
                self.operand().map(ExprKind::Cast)
            }
            Keyword::Bitcast => {
                self.skip();
                self.operand().map(ExprKind::Bitcast)
            }
            Keyword::Load | Keyword::Vload => {
                self.skip();
                let address = self.address()?;
                let align = self.alignment()?;
                Ok(ExprKind::Load {
                    vector: keyword == Keyword::Vload,
                    address,
                    align,
                })
            }
            Keyword::Addr => {
                self.skip();
                let address = self.address()?;
                self.expect(&Token::Comma)?;
                let element = self.value_type()?;
                Ok(ExprKind::Addr { address, element })
            }
            Keyword::Vzero => {
                self.skip();
                Ok(ExprKind::Zero)
            }
            Keyword::Vsplat => {
                self.skip();
                self.operand().map(ExprKind::Splat)
            }
            Keyword::Vextract => {
                self.skip();
                let vector = self.operand()?;
                self.expect(&Token::Comma)?;
                let lane = self.integer("a lane number")?;
                Ok(ExprKind::Extract { vector, lane })
            }
            Keyword::Vreplace => {
                self.skip();
                let vector = self.operand()?;
                self.expect(&Token::Comma)?;
                let lane = self.integer("a lane number")?;
                self.expect(&Token::Comma)?;
                let value = self.operand()?;
                Ok(ExprKind::Replace {
                    vector,
                    lane,
                    value,
                })
            }
            Keyword::Call => self.call().map(ExprKind::Call),
            _ => self.operand().map(ExprKind::Operand),
        }
    }

    fn operation(&mut self) -> Result<Spanned<Operation>, IrError> {
        let span = self.span();
        let found = match self.peek() {
            Token::Keyword(keyword) => {
                MathOp::from_keyword(*keyword).map(|(op, vector)| (*keyword, op, vector))
            }
            _ => None,
        };
        let Some((keyword, op, vector)) = found else {
            return Err(self.unexpected("an operation"));
        };
        self.skip();

        let operands = match op {
            MathOp::Unary(_) => vec![self.operand()?],
            MathOp::Binary(_) | MathOp::Compare(_) => self.operands::<2>()?.into(),
            MathOp::Ternary(_) => self.operands::<3>()?.into(),
        };

        Ok(Spanned {
            value: Operation {
                keyword,
                op,
                vector,
                operands,
            },
            span,
        })
    }

    fn condition(&mut self) -> Result<Condition, IrError> {
        let comparison = match self.peek() {
            Token::Keyword(keyword) => matches!(
                MathOp::from_keyword(*keyword),
                Some((MathOp::Compare(_), false))
            ),
            _ => false,
        };

        if comparison {
            self.operation().map(Condition::Compare)
        } else {
            self.operand().map(Condition::Value)
        }
    }

    fn call(&mut self) -> Result<Call, IrError> {
        self.expect_keyword(Keyword::Call)?;
        let function = if self.accept_keyword(Keyword::Daw) {
            self.expect(&Token::Dot)?;
            Callee::Host(self.name("a function name")?)
        } else {
            Callee::Function(self.name("a function name")?)
        };

        let arguments = self.list(Self::operand)?;
        Ok(Call {
            function,
            arguments,
        })
    }

    fn address(&mut self) -> Result<Address, IrError> {
        let [base, index] = self.operands()?;
        Ok(Address { base, index })
    }

    fn alignment(&mut self) -> Result<Option<Spanned<String>>, IrError> {
        if self.accept_keyword(Keyword::Align) {
            self.integer("a number of bytes").map(Some)
        } else {
            Ok(None)
        }
    }

    /// Exactly `N` operands, separated by commas.
    fn operands<const N: usize>(&mut self) -> Result<[Operand; N], IrError> {
        let mut operands = Vec::with_capacity(N);
        for position in 0..N {
            if position > 0 {
                self.expect(&Token::Comma)?;
            }
            operands.push(self.operand()?);
        }

        operands
            .try_into()
            .map_err(|_| self.unexpected("an operand"))
    }

    fn operand(&mut self) -> Result<Operand, IrError> {
        let span = self.span();

        if let Token::Name(name) = self.peek() {
            let value = OperandKind::Name(name.clone());
            self.skip();
            return Ok(Operand { value, span });
        }

        let Some(literal) = self.literal() else {
            return Err(self.unexpected("a variable or a literal"));
        };
        Ok(Operand {
            value: OperandKind::Literal(literal),
            span,
        })
    }

    fn literal(&mut self) -> Option<Literal> {
        let literal = match self.peek() {
            Token::Integer(text) => Literal::Integer(text.clone()),
            Token::Float(text) => Literal::Float(text.clone()),
            Token::Keyword(Keyword::True) => Literal::Bool(true),
            Token::Keyword(Keyword::False) => Literal::Bool(false),
            Token::Keyword(Keyword::Nan) => Literal::Nan,
            Token::Keyword(Keyword::Inf) => Literal::Infinity { negative: false },
            Token::Keyword(Keyword::Neg) if *self.peek_second() == Token::Keyword(Keyword::Inf) => {
                self.skip();
                Literal::Infinity { negative: true }
            }
            _ => return None,
        };

        self.skip();
        Some(literal)
    }
}

/// Reserved words that parse errors report as missing from the compiler, not as mistakes.
fn is_unsupported(keyword: Keyword) -> bool {
    matches!(
        keyword,
        Keyword::Struct
            | Keyword::EndStruct
            | Keyword::Enum
            | Keyword::EndEnum
            | Keyword::I8
            | Keyword::I16
            | Keyword::I128
            | Keyword::U8
            | Keyword::U16
            | Keyword::U128
            | Keyword::V16I8
            | Keyword::V16U8
            | Keyword::V8I16
            | Keyword::V8U16
            | Keyword::V4I32
            | Keyword::V4U32
            | Keyword::V2I64
            | Keyword::V2U64
            | Keyword::V16Mask
            | Keyword::V8Mask
            | Keyword::V128
            | Keyword::Stack
            | Keyword::FieldGet
            | Keyword::FieldSet
            | Keyword::TagGet
            | Keyword::TagSet
            | Keyword::SatCast
            | Keyword::Vshuffle
            | Keyword::Vshl
            | Keyword::Vshr
            | Keyword::Vsum
            | Keyword::VminAll
            | Keyword::VmaxAll
            | Keyword::Vany
            | Keyword::Vall
            | Keyword::Match
            | Keyword::Case
            | Keyword::Default
            | Keyword::EndMatch
    )
}
