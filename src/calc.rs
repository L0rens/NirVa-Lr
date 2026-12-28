// Recursive descent on a bounded launcher query. Only numbers and arithmetic operators.
struct Parser<'a>(&'a [u8]);
impl Parser<'_> {
    fn eat(&mut self, c: u8) -> bool {
        if self.0.first() == Some(&c) {
            self.0 = &self.0[1..];
            true
        } else {
            false
        }
    }
    fn atom(&mut self) -> Option<f64> {
        if self.eat(b'-') {
            return Some(-self.atom()?);
        }
        if self.eat(b'+') {
            return self.atom();
        }
        if self.eat(b'(') {
            let x = self.expr()?;
            return self.eat(b')').then_some(x);
        }
        let n = self
            .0
            .iter()
            .take_while(|c| c.is_ascii_digit() || **c == b'.')
            .count();
        let val = std::str::from_utf8(&self.0[..n]).ok()?.parse().ok()?;
        self.0 = &self.0[n..];
        Some(val)
    }
    fn product(&mut self) -> Option<f64> {
        let mut x = self.atom()?;
        loop {
            if self.eat(b'*') {
                x *= self.atom()?
            } else if self.eat(b'/') {
                x /= self.atom()?
            } else {
                return Some(x);
            }
        }
    }
    fn expr(&mut self) -> Option<f64> {
        let mut x = self.product()?;
        loop {
            if self.eat(b'+') {
                x += self.product()?
            } else if self.eat(b'-') {
                x -= self.product()?
            } else {
                return Some(x);
            }
        }
    }
}
pub fn eval(q: &str) -> Option<String> {
    if q.len() > 180 {
        return None;
    }
    let s = q.strip_prefix('=')?.replace(' ', "").replace(',', ".");
    let mut parser = Parser(s.as_bytes());
    let v = parser.expr()?;
    if !parser.0.is_empty() || !v.is_finite() {
        return None;
    }
    Some(if v.abs() < 1e-8 && v != 0. || v.abs() > 1e14 {
        v.to_string()
    } else {
        format!("{v:.9}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .into()
    })
}
#[test]
fn arithmetic() {
    assert_eq!(eval("= 8 / (1,5 + 2.5) * -2").as_deref(), Some("-4"));
    for s in ["=1/0", "=a", "=1+2)", "=1+", "=0/0"] {
        assert!(eval(s).is_none())
    }
}
