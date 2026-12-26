//@ edition: 2021
//@ check-pass

#![deny(if_let_rescope)]

use std::ops::Deref;
use std::rc::Rc;

struct Drop;
impl std::ops::Drop for Drop {
    fn drop(&mut self) {
        println!("drop")
    }
}

impl Drop {
    fn as_ref(&self) -> Option<i32> {
        Some(1)
    }

    fn get(&self) -> Option<i32> {
        Some(1)
    }

    fn into_option(self) -> Option<i32> {
        Some(1)
    }
}

struct Guard<T>(T);
impl<T> std::ops::Drop for Guard<T> {
    fn drop(&mut self) {
        println!("drop")
    }
}
impl<T> Deref for Guard<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

fn consume(_: impl Sized) -> Option<i32> { Some(1) }

fn main() {
    let drop = Drop;

    // Make sure we don't drop if we don't actually make a temporary.
    if let None = drop.as_ref() {} else {}

    // Make sure we don't lint if we consume the droppy value.
    if let None = consume(Drop) {} else {}

    // Make sure we don't lint on field exprs of place exprs.
    let tup_place = (Drop, ());
    if let None = consume(tup_place.1) {} else {}

    // Make sure we don't lint on derefs of place exprs.
    let guard = Guard(Some(1));
    if let None = guard.as_ref() {} else {}
    let boxed = Box::new(Drop);
    if let None = boxed.get() {} else {}
    if let None = (*boxed).get() {} else {}

    // Make sure we don't lint on derefs of temporaries without a significant drop.
    if let true = Rc::new(Some(1)).is_some() {} else {}
    if let true = Box::new(Some(1)).is_some() {} else {}

    // Make sure we don't lint if the droppy value is moved out of a `Box`.
    if let None = Box::new(Drop).into_option() {} else {}
    if let None = (*Box::new(Drop)).into_option() {} else {}
}
