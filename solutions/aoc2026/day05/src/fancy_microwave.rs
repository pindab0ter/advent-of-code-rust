use crate::button::Button;
use Button::*;

#[derive(Debug)]
pub struct FancyMicrowave {
    value: u32,
}

impl FancyMicrowave {
    pub fn new() -> Self {
        FancyMicrowave { value: 0 }
    }

    pub fn from_value(value: u32) -> Self {
        FancyMicrowave { value }
    }

    pub fn from_buttons(sequence: &[Button]) -> Self {
        let mut fancy_microwave = FancyMicrowave::new();

        for &button in sequence {
            let _ = fancy_microwave.press(button);
        }

        fancy_microwave
    }

    pub fn try_set(&mut self, value: u32) -> Result<u32, &'static str> {
        const MAX_VALUE: u32 = 9999;

        if value > MAX_VALUE {
            return Err("more than four digits");
        }

        self.value = value;
        Ok(value)
    }

    pub fn get(&self) -> u32 {
        self.value
    }

    pub fn press(&mut self, button: Button) -> Result<u32, &'static str> {
        match button {
            Append(digit) => self.append(digit),
            Multiply(factor) => self.multiply(factor),
            Divide(divisor) => self.divide(divisor),
            Replace(a, b) => self.replace(a, b),
            Octal => self.octal(),
            Backspace => self.backspace(),
        }
    }

    fn append(&mut self, digit: u32) -> Result<u32, &'static str> {
        if self.get() == 0 {
            self.try_set(digit)
        } else {
            self.try_set(self.value * 10 + digit)
        }
    }

    fn multiply(&mut self, factor: u32) -> Result<u32, &'static str> {
        self.try_set(self.get() * factor)
    }

    fn divide(&mut self, divisor: u32) -> Result<u32, &'static str> {
        self.try_set(self.get() / divisor)
    }

    fn replace(&mut self, from: u32, to: u32) -> Result<u32, &'static str> {
        self.try_set(map_digits(self.get(), |d| if d == from { to } else { d }))
    }

    fn octal(&mut self) -> Result<u32, &'static str> {
        self.try_set(to_octal(self.get()))
    }

    fn backspace(&mut self) -> Result<u32, &'static str> {
        self.try_set(self.get() / 10)
    }
}

fn map_digits(mut n: u32, f: impl Fn(u32) -> u32) -> u32 {
    let mut result = 0;
    let mut place = 1;

    loop {
        result += f(n % 10) * place;
        n /= 10;
        if n == 0 {
            return result;
        }
        place *= 10;
    }
}

fn to_octal(mut n: u32) -> u32 {
    let mut result = 0;
    let mut place = 1;

    while n > 0 {
        result += (n % 8) * place;
        n /= 8;
        place *= 10;
    }

    result
}
