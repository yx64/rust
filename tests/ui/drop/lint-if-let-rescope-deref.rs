//! Check that `if_let_rescope` looks through derefs of temporaries, both overloaded ones and the
//! builtin deref of a `Box`.
//!
//! Regression test for <https://github.com/rust-lang/rust/issues/168241>.

//@ edition: 2021
//@ run-rustfix

#![deny(if_let_rescope)]
#![allow(unused_allocation)]

use std::ops::Deref;
use std::rc::Rc;
use std::sync::Mutex;

struct Droppy {
    field: Option<u8>,
}
impl Drop for Droppy {
    fn drop(&mut self) {
        println!("dropped");
    }
}
impl Droppy {
    fn get(&self) -> Option<u8> {
        None
    }
}

trait Trait {
    fn trait_get(&self) -> Option<u8> {
        None
    }
}
impl Trait for Droppy {}

struct Guard<T>(T);
impl<T> Drop for Guard<T> {
    fn drop(&mut self) {
        println!("dropped");
    }
}
impl<T> Deref for Guard<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

#[derive(Clone, Copy)]
struct ByValue;
impl ByValue {
    fn get(self) -> Option<u8> {
        None
    }
}

fn droppy() -> Droppy {
    Droppy { field: None }
}

fn main() {
    // Overloaded autoderef.
    if let Some(_value) = Mutex::new(Some(1)).lock().unwrap().take() {
        //~^ ERROR: `if let` assigns a shorter lifetime since Edition 2024
        //~| WARN: this changes meaning in Rust 2024
        //~| HELP: a `match` with a single arm can preserve the drop order up to Edition 2021
    } else {
        //~^ HELP: the value is now dropped here in Edition 2024
    }

    if let Some(_value) = Rc::new(droppy()).get() {
        //~^ ERROR: `if let` assigns a shorter lifetime since Edition 2024
        //~| WARN: this changes meaning in Rust 2024
        //~| HELP: a `match` with a single arm can preserve the drop order up to Edition 2021
    } else {
        //~^ HELP: the value is now dropped here in Edition 2024
    }

    // `get` takes the target by value, so the deref is not followed by a borrow.
    if let Some(_value) = Guard(ByValue).get() {
        //~^ ERROR: `if let` assigns a shorter lifetime since Edition 2024
        //~| WARN: this changes meaning in Rust 2024
        //~| HELP: a `match` with a single arm can preserve the drop order up to Edition 2021
    } else {
        //~^ HELP: the value is now dropped here in Edition 2024
    }

    // Builtin autoderef of a `Box`.
    if let Some(_value) = Box::new(droppy()).get() {
        //~^ ERROR: `if let` assigns a shorter lifetime since Edition 2024
        //~| WARN: this changes meaning in Rust 2024
        //~| HELP: a `match` with a single arm can preserve the drop order up to Edition 2021
    } else {
        //~^ HELP: the value is now dropped here in Edition 2024
    }

    if let Some(_value) = (Box::new(droppy()) as Box<dyn Trait>).trait_get() {
        //~^ ERROR: `if let` assigns a shorter lifetime since Edition 2024
        //~| WARN: this changes meaning in Rust 2024
        //~| HELP: a `match` with a single arm can preserve the drop order up to Edition 2021
    } else {
        //~^ HELP: the value is now dropped here in Edition 2024
    }

    // Explicit deref of a `Box`.
    if let Some(_value) = (**Box::new(Box::new(droppy()))).get() {
        //~^ ERROR: `if let` assigns a shorter lifetime since Edition 2024
        //~| WARN: this changes meaning in Rust 2024
        //~| HELP: a `match` with a single arm can preserve the drop order up to Edition 2021
    } else {
        //~^ HELP: the value is now dropped here in Edition 2024
    }

    if let Some(_value) = (*Box::new(droppy())).field {
        //~^ ERROR: `if let` assigns a shorter lifetime since Edition 2024
        //~| WARN: this changes meaning in Rust 2024
        //~| HELP: a `match` with a single arm can preserve the drop order up to Edition 2021
    } else {
        //~^ HELP: the value is now dropped here in Edition 2024
    }

    if let Droppy { field: Some(_value) } = &*Box::new(droppy()) {
        //~^ ERROR: `if let` assigns a shorter lifetime since Edition 2024
        //~| WARN: this changes meaning in Rust 2024
        //~| HELP: a `match` with a single arm can preserve the drop order up to Edition 2021
    } else {
        //~^ HELP: the value is now dropped here in Edition 2024
    }

    if let Droppy { field: Some(_value) } = *Box::new(droppy()) {
        //~^ ERROR: `if let` assigns a shorter lifetime since Edition 2024
        //~| WARN: this changes meaning in Rust 2024
        //~| HELP: a `match` with a single arm can preserve the drop order up to Edition 2021
    } else {
        //~^ HELP: the value is now dropped here in Edition 2024
    }
}
