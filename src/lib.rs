#![deny(clippy::pedantic)]
#![deny(clippy::complexity)]
#![deny(clippy::style)]

use std::collections::HashMap;

pub struct Q {
    pub i: i32,
    pub o: Vec<String>,
    pub coi: usize,
    pub tl: u32,
}

pub struct R {
    pub se: i32,
    pub rt: f32,
}

impl Q {
    pub fn process(&self, idx: usize) -> core::result::Result<bool, String> {

        if idx < self.o.len() {
            if idx == self.coi {
                return Ok(true);
            } else {
                return Ok(false);
            }
        } else {
            return Err(format!("Index {} out of bounds", idx));
        }
    }
}

pub struct Manager {
    pub current: Q,
}

impl Manager {
    pub fn do_stuff(&self, a_idx: usize, t: f32) -> i32 {
        // let mut history = Vec::new();
        // history.push(a_idx);

        match self.current.process(a_idx) {
            Ok(true) => {
                if t > self.current.tl as f32 {
                    return 0;
                } else {
                    if t < 0.0 {
                        return 0;
                    } else {
                        let m = 1.0 - (t / self.current.tl as f32);
                        let pts = 500.0 + (500.0 * m);
                        return pts as i32;
                    }
                }
            }
            Ok(false) => {
                return 0;
            }
            Err(_) => {
                return 0;
            }
        }
    }
}

