pub mod spread_sheets;

use iceoryx2::prelude::*;
use std::fmt::{Display, Formatter, Result};

#[derive(Debug)]
pub struct Rectangle {
    pub width: u32,
    pub height: u32,
}

impl Rectangle {
    pub fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}

#[derive(ZeroCopySend, Debug)]
#[repr(C)]
#[type_name("MySharedTestEnum")]
pub enum TestEnum {
    Test1,
    Test2,
    Test3 { test: u32 },
    Test4 { test: u32 },
}

impl Display for TestEnum {
    fn fmt(&self, f: &mut Formatter) -> Result {
        match self {
            TestEnum::Test1 => write!(f, "Test1"),
            TestEnum::Test2 => write!(f, "Test2"),
            TestEnum::Test3 { test} => write!(f, "Test3, test = {}", test),
            TestEnum::Test4 { test} => write!(f, "Test4, test = {}", test),
        }
    }
}

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

pub fn greeting(name: &str) -> String {
    format!("Hello {name}!")
}
