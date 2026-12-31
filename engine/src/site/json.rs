use serde_json::Value;

pub trait Say: Sized {
    fn say(self, out: &mut Vec<u8>);
    fn is_left_out(&self) -> bool {
        false
    }
    fn json(self) -> Json {
        self.json_in(0)
    }
    // With room for as many bytes from the start: text that outgrows its room is moved, and there twice until it is.
    fn json_in(self, room: usize) -> Json {
        let mut out = Vec::with_capacity(room);
        self.say(&mut out);
        Json(out)
    }
}
pub struct Json(Vec<u8>);
impl Json {
    pub fn text(self) -> String {
        String::from_utf8(self.0).expect("JSON")
    }
}
impl Say for Json {
    fn say(self, out: &mut Vec<u8>) {
        out.extend(self.0);
    }
}
pub struct Writes<F>(pub F);
impl<F: FnOnce(&mut Vec<u8>)> Say for Writes<F> {
    fn say(self, out: &mut Vec<u8>) {
        self.0(out);
    }
}

macro_rules! json {
    ({ $($key:literal: $of:expr),* $(,)? }) => {
        json!(@ "{", "}" $(, concat!("\"", $key, "\":"), $of)*)
    };
    ([$($of:expr),* $(,)?]) => { json!(@ "[", "]" $(, "", $of)*) };
    (@ $open:literal, $close:literal $(, $key:expr, $of:expr)*) => {
        json::Writes(move |out: &mut Vec<u8>| {
            out.extend_from_slice($open.as_bytes());
            let mut between = "";
            $(
                let one = $of;
                if !json::Say::is_left_out(&one) {
                    out.extend_from_slice(between.as_bytes());
                    out.extend_from_slice($key.as_bytes());
                    json::Say::say(one, out);
                    between = ",";
                }
            )*
            let _ = between;
            out.extend_from_slice($close.as_bytes());
        })
    };
}
pub(crate) use json;

macro_rules! plain {
    ($($of:ty)*) => {
        $(impl Say for $of {
            fn say(self, out: &mut Vec<u8>) {
                serde_json::to_writer(out, &self).expect("a plain value");
            }
        })*
    };
}
plain! { bool u8 i32 u32 i64 usize f64 &usize &str &&str &String String Value }

pub struct Number(pub f64);
impl Say for Number {
    fn say(self, out: &mut Vec<u8>) {
        if self.0.fract() == 0.0 && self.0.abs() < 1e15 { (self.0 as i64).say(out) } else { self.0.say(out) }
    }
}
pub struct Each<I>(pub I);
impl<I: IntoIterator<Item: Say>> Say for Each<I> {
    fn say(self, out: &mut Vec<u8>) {
        out.push(b'[');
        for (at, one) in self.0.into_iter().enumerate() {
            if at > 0 {
                out.push(b',');
            }
            one.say(out);
        }
        out.push(b']');
    }
}
impl<T: Say> Say for Vec<T> {
    fn say(self, out: &mut Vec<u8>) {
        Each(self).say(out);
    }
}
impl<T: Say, const N: usize> Say for [T; N] {
    fn say(self, out: &mut Vec<u8>) {
        Each(self).say(out);
    }
}
impl<'a, T> Say for &'a Vec<T>
where
    &'a T: Say,
{
    fn say(self, out: &mut Vec<u8>) {
        Each(self).say(out);
    }
}
impl<T: Say> Say for Option<T> {
    fn say(self, out: &mut Vec<u8>) {
        match self {
            Some(one) => one.say(out),
            None => Value::Null.say(out),
        }
    }
}
pub struct IfAny<T>(pub Option<T>);
impl<T: Say> Say for IfAny<T> {
    fn say(self, out: &mut Vec<u8>) {
        self.0.say(out);
    }
    fn is_left_out(&self) -> bool {
        self.0.is_none()
    }
}
