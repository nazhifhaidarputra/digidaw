//! Formulas for drawing waves, such as `sin(2*pi*x) + 0.3*sin(6*pi*x + n)`.
//!
//! `x` runs from 0 to 1 through a frame, `w` from -1 to 1, and `n` from 0 to 1 through the
//! table.

use std::f64::consts::{E, PI};

/// Longest formula, in characters.
const MAX_LENGTH: usize = 512;

/// Deepest nesting of brackets, signs, and powers.
const MAX_DEPTH: usize = 32;

/// Why a formula could not be read, for showing next to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FormulaError {
    Empty,
    TooLong,
    TooDeep,
    /// The formula ends too early.
    Incomplete,
    /// Something at this character, counted from 1, does not belong there.
    Unexpected(usize),
    UnknownName(String),
}

#[derive(Clone, Copy, Debug)]
enum Function {
    Sin,
    Cos,
    Tan,
    Abs,
    Sqrt,
    Exp,
    Ln,
    Floor,
    Sign,
    Fract,
    Tanh,
    Min,
    Max,
    Pow,
    Mod,
}

impl Function {
    fn by_name(name: &str) -> Option<Self> {
        Some(match name {
            "sin" => Self::Sin,
            "cos" => Self::Cos,
            "tan" => Self::Tan,
            "abs" => Self::Abs,
            "sqrt" => Self::Sqrt,
            "exp" => Self::Exp,
            "ln" | "log" => Self::Ln,
            "floor" => Self::Floor,
            "sign" => Self::Sign,
            "fract" => Self::Fract,
            "tanh" => Self::Tanh,
            "min" => Self::Min,
            "max" => Self::Max,
            "pow" => Self::Pow,
            "mod" => Self::Mod,
            _ => return None,
        })
    }

    fn takes_two(self) -> bool {
        matches!(self, Self::Min | Self::Max | Self::Pow | Self::Mod)
    }
}

#[derive(Clone, Debug)]
enum Node {
    Number(f64),
    Phase,
    Frame,
    Negate(Box<Node>),
    Add(Box<Node>, Box<Node>),
    Subtract(Box<Node>, Box<Node>),
    Multiply(Box<Node>, Box<Node>),
    Divide(Box<Node>, Box<Node>),
    One(Function, Box<Node>),
    Two(Function, Box<Node>, Box<Node>),
}

impl Node {
    fn value(&self, x: f64, n: f64) -> f64 {
        match self {
            Self::Number(number) => *number,
            Self::Phase => x,
            Self::Frame => n,
            Self::Negate(node) => -node.value(x, n),
            Self::Add(a, b) => a.value(x, n) + b.value(x, n),
            Self::Subtract(a, b) => a.value(x, n) - b.value(x, n),
            Self::Multiply(a, b) => a.value(x, n) * b.value(x, n),
            Self::Divide(a, b) => a.value(x, n) / b.value(x, n),
            Self::One(function, node) => {
                let value = node.value(x, n);
                match function {
                    Function::Sin => value.sin(),
                    Function::Cos => value.cos(),
                    Function::Tan => value.tan(),
                    Function::Abs => value.abs(),
                    Function::Sqrt => value.sqrt(),
                    Function::Exp => value.exp(),
                    Function::Ln => value.ln(),
                    Function::Floor => value.floor(),
                    Function::Sign if value == 0.0 => 0.0,
                    Function::Sign => value.signum(),
                    Function::Fract => value - value.floor(),
                    Function::Tanh => value.tanh(),
                    _ => f64::NAN,
                }
            }
            Self::Two(function, a, b) => {
                let (a, b) = (a.value(x, n), b.value(x, n));
                match function {
                    Function::Min => a.min(b),
                    Function::Max => a.max(b),
                    Function::Pow => a.powf(b),
                    Function::Mod => a.rem_euclid(b),
                    _ => f64::NAN,
                }
            }
        }
    }
}

/// A formula that was read without errors.
#[derive(Clone, Debug)]
pub struct Formula {
    root: Node,
}

impl Formula {
    pub fn parse(text: &str) -> Result<Self, FormulaError> {
        let characters: Vec<char> = text.chars().collect();
        if characters.len() > MAX_LENGTH {
            return Err(FormulaError::TooLong);
        }
        if characters.iter().all(|character| character.is_whitespace()) {
            return Err(FormulaError::Empty);
        }
        let mut parser = Parser {
            characters,
            place: 0,
            depth: 0,
        };
        let root = parser.sum()?;
        match parser.peek() {
            None => Ok(Self { root }),
            Some(_) => Err(parser.unexpected()),
        }
    }

    /// Value at `x` through the frame, in the frame at `n` through the table. Undefined
    /// results, such as a division by zero, are silent.
    pub fn value(&self, x: f64, n: f64) -> f64 {
        let value = self.root.value(x, n);
        if value.is_finite() {
            value.clamp(-1.0e6, 1.0e6)
        } else {
            0.0
        }
    }
}

struct Parser {
    characters: Vec<char>,
    place: usize,
    depth: usize,
}

impl Parser {
    fn peek(&mut self) -> Option<char> {
        while self
            .characters
            .get(self.place)
            .is_some_and(|character| character.is_whitespace())
        {
            self.place = self.place.saturating_add(1);
        }
        self.characters.get(self.place).copied()
    }

    fn take(&mut self, wanted: char) -> bool {
        let found = self.peek() == Some(wanted);
        if found {
            self.place = self.place.saturating_add(1);
        }
        found
    }

    fn expect(&mut self, wanted: char) -> Result<(), FormulaError> {
        if self.take(wanted) {
            Ok(())
        } else {
            Err(self.unexpected())
        }
    }

    fn unexpected(&mut self) -> FormulaError {
        match self.peek() {
            None => FormulaError::Incomplete,
            Some(_) => FormulaError::Unexpected(self.place.saturating_add(1)),
        }
    }

    fn sum(&mut self) -> Result<Node, FormulaError> {
        let mut node = self.product()?;
        loop {
            if self.take('+') {
                node = Node::Add(Box::new(node), Box::new(self.product()?));
            } else if self.take('-') {
                node = Node::Subtract(Box::new(node), Box::new(self.product()?));
            } else {
                return Ok(node);
            }
        }
    }

    fn product(&mut self) -> Result<Node, FormulaError> {
        let mut node = self.signed()?;
        loop {
            if self.take('*') {
                node = Node::Multiply(Box::new(node), Box::new(self.signed()?));
            } else if self.take('/') {
                node = Node::Divide(Box::new(node), Box::new(self.signed()?));
            } else {
                return Ok(node);
            }
        }
    }

    /// Every way to nest goes through here, so this is where the depth is limited.
    fn signed(&mut self) -> Result<Node, FormulaError> {
        self.depth = self.depth.saturating_add(1);
        if self.depth > MAX_DEPTH {
            return Err(FormulaError::TooDeep);
        }
        let node = if self.take('-') {
            Node::Negate(Box::new(self.signed()?))
        } else {
            let base = self.value()?;
            if self.take('^') {
                Node::Two(Function::Pow, Box::new(base), Box::new(self.signed()?))
            } else {
                base
            }
        };
        self.depth = self.depth.saturating_sub(1);
        Ok(node)
    }

    fn value(&mut self) -> Result<Node, FormulaError> {
        match self.peek() {
            Some('(') => {
                self.expect('(')?;
                let node = self.sum()?;
                self.expect(')')?;
                Ok(node)
            }
            Some(first) if first.is_ascii_digit() || first == '.' => self.number(),
            Some(first) if first.is_ascii_alphabetic() => self.name(),
            _ => Err(self.unexpected()),
        }
    }

    fn collect(&mut self, belongs: impl Fn(char) -> bool) -> String {
        let text: String = self
            .characters
            .iter()
            .skip(self.place)
            .take_while(|character| belongs(**character))
            .collect();
        self.place = self.place.saturating_add(text.chars().count());
        text
    }

    fn number(&mut self) -> Result<Node, FormulaError> {
        let start = self.place;
        let text = self.collect(|character| character.is_ascii_digit() || character == '.');
        text.parse()
            .map(Node::Number)
            .map_err(|_| FormulaError::Unexpected(start.saturating_add(1)))
    }

    fn name(&mut self) -> Result<Node, FormulaError> {
        let name = self
            .collect(|character| character.is_ascii_alphanumeric())
            .to_ascii_lowercase();
        match name.as_str() {
            "x" => return Ok(Node::Phase),
            "n" => return Ok(Node::Frame),
            "w" => {
                let double = Node::Multiply(Box::new(Node::Number(2.0)), Box::new(Node::Phase));
                return Ok(Node::Subtract(
                    Box::new(double),
                    Box::new(Node::Number(1.0)),
                ));
            }
            "pi" => return Ok(Node::Number(PI)),
            "e" => return Ok(Node::Number(E)),
            _ => {}
        }
        let Some(function) = Function::by_name(&name) else {
            return Err(FormulaError::UnknownName(name));
        };
        self.expect('(')?;
        let first = Box::new(self.sum()?);
        let node = if function.takes_two() {
            self.expect(',')?;
            Node::Two(function, first, Box::new(self.sum()?))
        } else {
            Node::One(function, first)
        };
        self.expect(')')?;
        Ok(node)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "the formulas in these tests are valid")]
mod tests {
    use super::*;

    fn value(text: &str, x: f64, n: f64) -> f64 {
        Formula::parse(text).unwrap().value(x, n)
    }

    #[test]
    fn formulas_follow_the_usual_order() {
        for (text, expected) in [
            ("1 + 2 * 3", 7.0),
            ("(1 + 2) * 3", 9.0),
            ("2 ^ 3 ^ 2", 512.0),
            ("-2 ^ 2", -4.0),
            ("8 / 4 / 2", 1.0),
            ("5 - 3 - 1", 1.0),
            ("w", 0.0),
            ("x + n", 0.75),
            ("max(min(x, 0.2), 0.1)", 0.2),
            ("mod(-0.25, 1)", 0.75),
            ("SIN(pi * X)", 1.0),
            ("sign(0)", 0.0),
        ] {
            let result = value(text, 0.5, 0.25);
            assert!((result - expected).abs() < 1.0e-9, "{text} = {result}");
        }
    }

    #[test]
    fn undefined_results_are_silent() {
        assert_eq!(value("1 / 0", 0.0, 0.0), 0.0);
        assert_eq!(value("sqrt(-1)", 0.0, 0.0), 0.0);
        assert_eq!(value("ln(x)", 0.0, 0.0), 0.0);
    }

    #[test]
    fn mistakes_are_explained() {
        for (text, expected) in [
            ("  ", FormulaError::Empty),
            ("1 +", FormulaError::Incomplete),
            ("sin(x", FormulaError::Incomplete),
            ("1 $ 2", FormulaError::Unexpected(3)),
            ("1.2.3", FormulaError::Unexpected(1)),
            ("foo(x)", FormulaError::UnknownName("foo".into())),
        ] {
            assert_eq!(Formula::parse(text).unwrap_err(), expected, "{text}");
        }
        let nested = format!("{}x{}", "(".repeat(200), ")".repeat(200));
        assert_eq!(Formula::parse(&nested).unwrap_err(), FormulaError::TooDeep);
        let signs = format!("{}x", "-".repeat(500));
        assert_eq!(Formula::parse(&signs).unwrap_err(), FormulaError::TooDeep);
        assert_eq!(
            Formula::parse(&"1+".repeat(400)).unwrap_err(),
            FormulaError::TooLong
        );
    }
}
