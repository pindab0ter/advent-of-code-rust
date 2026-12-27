use crate::button::Button::*;
use std::fmt::{Display, Formatter};

const ZERO: u8 = b'0';

#[derive(Clone, Copy, PartialEq)]
pub enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace,
}

impl Button {
    pub fn is_valid_first_button(self) -> bool {
        matches!(self, Append(_) | Replace(_, _))
    }

    pub fn parse(s: &str) -> Self {
        match s.as_bytes() {
            &[a @ b'0'..=b'9'] => Append(u32::from(a - ZERO)),
            &[b'*', a @ b'0'..=b'9'] => Multiply(u32::from(a - ZERO)),
            &[b'/', a @ b'0'..=b'9'] => Divide(u32::from(a - ZERO)),
            &[a @ b'0'..=b'9', b'-', b'>', b @ b'0'..=b'9'] => {
                Replace(u32::from(a - ZERO), u32::from(b - ZERO))
            }
            b"oct" => Octal,
            b"bksp" => Backspace,
            _ => panic!("invalid button"),
        }
    }
}

impl Display for Button {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Append(a) => write!(f, "[{a}]"),
            Multiply(a) => write!(f, "[*{a}]"),
            Divide(a) => write!(f, "[/{a}]"),
            Replace(a, b) => write!(f, "[{a}->{b}]"),
            Octal => write!(f, "[oct]"),
            Backspace => write!(f, "[bksp]"),
        }?;

        Ok(())
    }
}
