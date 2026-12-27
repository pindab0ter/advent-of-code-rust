use crate::button::Button;
use Button::*;

#[derive(Debug)]
pub struct FancyMicrowave {
    state: Vec<u32>,
}

impl FancyMicrowave {
    pub fn new() -> Self {
        FancyMicrowave { state: vec![0] }
    }

    pub fn from(sequence: &[Button]) -> Self {
        let mut fancy_microwave = FancyMicrowave::new();

        for &button in sequence {
            fancy_microwave.press(button);
        }

        fancy_microwave
    }

    pub fn value(&self) -> u32 {
        self.state.iter().fold(0, |acc, &x| acc * 10 + x)
    }

    pub fn press(&mut self, button: Button) {
        match button {
            Append(a) => self.append(a),
            Multiply(a) => self.multiply(a),
            Divide(a) => self.divide(a),
            Replace(a, b) => self.replace(a, b),
            Octal => self.octal(),
            Backspace => self.backspace(),
        }
    }

    fn append(&mut self, a: u32) {
        if self.state == [0] {
            self.state = vec![a];
        } else {
            self.state.push(a);
        }
    }

    fn multiply(&mut self, a: u32) {
        self.state = digits(self.value() * a);
    }

    fn divide(&mut self, a: u32) {
        self.state = digits(self.value() / a);
    }

    fn replace(&mut self, from: u32, to: u32) {
        for digit in &mut self.state {
            if *digit == from {
                *digit = to;
            }
        }
    }

    fn octal(&mut self) {
        self.state = digits(to_octal(self.value()));
    }

    fn backspace(&mut self) {
        self.state.pop();

        if self.state.is_empty() {
            self.state = vec![0];
        }
    }
}

fn digits(value: u32) -> Vec<u32> {
    let mut x = value;
    let mut result = Vec::new();

    loop {
        result.push(x % 10);
        x /= 10;
        if x == 0 {
            break;
        }
    }

    result.reverse();
    result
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
