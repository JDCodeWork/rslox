use std::{fmt, unreachable, write};

use crate::chunk::ChunkRef;

pub enum ArithmeticError {
    DivisionByZero,
    InvalidOperands,
}

type ArithResult<T = Value> = Result<T, ArithmeticError>;

pub enum ArithOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
}

pub enum CompareOp {
    Equal,
    Greater,
    Less,
}

#[derive(Clone, PartialEq, PartialOrd)]
pub enum Constant {
    Number(f64),
    Boolean(bool),
    String { start: usize, end: usize },
    Nil,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Value {
    Number(f64),
    Boolean(bool),
    Object(ObjRef),
    Nil,
}

pub struct ValueDisplay<'a> {
    value: &'a Value,
    heap: &'a Vec<Object>,
}

impl<'a> ValueDisplay<'a> {
    pub fn new(value: &'a Value, heap: &'a Vec<Object>) -> Self {
        Self { value, heap }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ObjRef(pub usize);

pub enum Object {
    String(StrObj),
    Function(FnObj),
}

impl Object {
    pub fn as_str(&self) -> Option<&StrObj> {
        match self {
            Object::String(s) => Some(s),
            _ => None,
        }
    }
}

pub struct StrObj {
    pub chars: Box<str>,
}

impl StrObj {
    pub fn new(s: &str) -> Self {
        Self { chars: s.into() }
    }
}

pub struct FnObj {
    pub arity: usize,
    pub name: Option<ObjRef>,
    pub chunk_ref: ChunkRef,
}

impl FnObj {
    pub fn new(arity: usize, chunk_ref: ChunkRef, name: Option<ObjRef>) -> Self {
        Self {
            arity,
            chunk_ref,
            name,
        }
    }
}

impl fmt::Display for ValueDisplay<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let &Value::Object(obj) = self.value {
            let obj_val = &self.heap[obj.0];

            return match obj_val {
                Object::String(s) => write!(f, "{}", s.chars),
                Object::Function(fun) => {
                    let Some(fn_name_ref) = fun.name else {
                        return write!(f, "<script>");
                    };

                    let fun_name_display = ValueDisplay {
                        heap: self.heap,
                        value: &Value::Object(fn_name_ref),
                    };

                    write!(f, "<fn {}>", fun_name_display)
                }
            };
        }

        match self.value {
            Value::Number(n) => write!(f, "{n}"),
            Value::Boolean(b) => write!(f, "{b}"),
            Value::Nil => write!(f, "nil"),
            _ => unreachable!(),
        }
    }
}

impl Value {
    pub fn is_falsey(&self) -> bool {
        match self {
            Value::Boolean(b) => !b,
            Value::Nil => true,
            Self::Object(_) => false,
            Value::Number(_) => false,
        }
    }

    pub fn arithmetic(self, rhs: Self, op: ArithOp) -> ArithResult {
        if let (Value::Number(a), Value::Number(b)) = (self, rhs) {
            match op {
                ArithOp::Add => Ok(Value::Number(a + b)),
                ArithOp::Sub => Ok(Value::Number(a - b)),
                ArithOp::Mul => Ok(Value::Number(a * b)),
                ArithOp::Div => {
                    if b == 0.0 {
                        Err(ArithmeticError::DivisionByZero)
                    } else {
                        Ok(Value::Number(a / b))
                    }
                }
                ArithOp::Mod => Ok(Value::Number(a % b)),
            }
        } else {
            Err(ArithmeticError::InvalidOperands)
        }
    }

    pub fn compare(self, rhs: Self, op: CompareOp) -> bool {
        match (self, rhs) {
            (Value::Number(a), Value::Number(b)) => match op {
                CompareOp::Equal => a == b,
                CompareOp::Greater => a > b,
                CompareOp::Less => a < b,
            },
            (Value::Boolean(a), Value::Boolean(b)) => match op {
                CompareOp::Equal => a == b,
                _ => false,
            },
            (Value::Nil, Value::Nil) => matches!(op, CompareOp::Equal),
            (Value::Object(id_a), Value::Object(id_b)) => id_a == id_b,
            _ => false,
        }
    }
}

impl fmt::Display for Constant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Number(n) => write!(f, "{n}"),
            Self::Boolean(b) => write!(f, "{b}"),
            Self::String { start: _s, end: _e } => write!(f, "str"),
            Self::Nil => write!(f, "nil"),
        }
    }
}
