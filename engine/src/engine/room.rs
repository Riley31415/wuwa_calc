use super::stats::Row;
use std::cell::RefCell;

pub(super) trait Room {
    fn empty(&mut self);
}
pub(super) fn emptied<T: Room>(mut of: T) -> T {
    of.empty();
    of
}
impl<T> Room for Vec<T> {
    fn empty(&mut self) {
        self.clear();
    }
}
impl<T: Room> Room for RefCell<T> {
    fn empty(&mut self) {
        self.get_mut().empty();
    }
}
impl<T: Room> Room for Option<Box<T>> {
    fn empty(&mut self) {
        self.iter_mut().for_each(|own| own.empty());
    }
}
impl Room for Row {
    fn empty(&mut self) {
        *self = Row { log: self.log.take().map(emptied), ..Row::new(0) };
    }
}
macro_rules! keeps_room {
    ($of:ident: $($field:ident),+ $(; each of $($list:ident),+)?) => {
        impl $crate::engine::room::Room for $of {
            fn empty(&mut self) {
                $($(self.$list.iter_mut().for_each($crate::engine::room::Room::empty);)+)?
                *self = $of {
                    $($field: $crate::engine::room::emptied(std::mem::take(&mut self.$field)),)+
                    $($($list: std::mem::take(&mut self.$list),)+)?
                    ..$of::default()
                };
            }
        }
    };
}
pub(super) use keeps_room;
